//! Answer format `claims`: a claims::Context derived from the verified prepare bundle and the
//! edition, its query, and the mechanical check of each answer. A passed check means the answer
//! points at real lines in the requested shape; its meaning stays pending.
//! Layout inside a turn: claims/{context.json, query.json}; each send gets a check.json.
use librarian_core::catalog::{Id, Notice, Seal};
use librarian_ingest::{hash, Catalog, Result};
use crate::store::publish_immutable;
use librarian_llm_engine::claims::{self, AnswerPermissions, Context, Evidence, ReviewedFact, Symbol};
use serde_json::{json, Value};
use std::{fs, path::Path};

pub const DIR: &str = "claims";

/// Evidence blocks are the bundle's context windows, as the graph's query shows them; symbols are
/// the edition's declarations whose chunk fits inside a window.
pub fn context(catalog: &Catalog, query: &Value, answer_permissions: AnswerPermissions) -> Result<Context> {
    let evidence = &query["evidence"];
    // One selection keeps its window inline; several share numbered blocks in `contexts`.
    let (windows, selections) = match evidence["contexts"].as_array() {
        Some(blocks) => {
            let selections: Vec<&Value> =
                evidence["selections"].as_array().ok_or(invalid("query_without_selections"))?.iter().collect();
            let mut windows = vec![];
            for block in blocks {
                let source = selections
                    .iter()
                    .map(|s| &s["source"])
                    .find(|s| s["id"] == block["source_id"])
                    .ok_or(invalid("context_block_without_source"))?;
                let id = block["id"].as_str().ok_or(invalid("context_block_without_id"))?;
                windows.push((id.to_owned(), text(&source["path"])?, block));
            }
            (windows, selections)
        }
        // A single window is named after its fact (E1).
        None => {
            let (id, path) = (text(&evidence["fact_id"])?, text(&evidence["source"]["path"])?);
            (vec![(id, path, &evidence["source"]["context"])], vec![evidence])
        }
    };
    let mut items = vec![];
    for (id, path, window) in windows {
        let start = window["start_line"].as_u64().ok_or(invalid("window_without_start_line"))? as usize;
        let mut lines = vec![];
        for (offset, line) in window["lines"].as_array().ok_or(invalid("window_without_lines"))?.iter().enumerate() {
            // Numbered lines must agree with the window; plain ones are counted from start_line.
            if line.get("number").is_some_and(|n| n.as_u64() != Some((start + offset) as u64)) {
                return Err(invalid("numbering_differs_from_window").with("window", id.as_str()).into());
            }
            lines.push(text(line.get("text").unwrap_or(line))?);
        }
        // A claims excerpt cannot end in an empty line; empty lines carry no evidence.
        while lines.last().is_some_and(|l| l.is_empty()) {
            lines.pop();
        }
        if lines.is_empty() {
            continue;
        }
        let end = start + lines.len() - 1;
        let symbols = symbols(catalog, &path, start, &lines);
        // The window reaches the last line of a file that has no line break after it.
        let ends_file = catalog.source_bytes(&path).is_some_and(|b| !b.is_empty() && !b.ends_with(b"\n") && b.split(|c| *c == b'\n').count() == end);
        items.push(Evidence { id, path, start_line: start, end_line: end, excerpt: lines.join("\n"), symbols, ends_file });
    }
    // What each selection says of the whole evidence, once: the catalog's entries and seals, the
    // search's limits as it wrote them, and the client's text.
    let whole = |field: &str| selections.iter().flat_map(|s| s[field].as_array().into_iter().flatten()).cloned().collect::<Vec<Value>>();
    let mut notices: Vec<Value> = vec![];
    for notice in whole("evidence_notices") {
        if !notices.contains(&notice) {
            notices.push(notice);
        }
    }
    let texts = |field: &str| -> Result<Vec<String>> {
        let mut found: Vec<String> = vec![];
        for value in whole(field) {
            let value = text(&value)?;
            if !found.contains(&value) {
                found.push(value);
            }
        }
        Ok(found)
    };
    let (seals, search_limits, unknowns) = (texts("evidence_seals")?, texts("evidence_search_limits")?, texts("evidence_unknowns")?);
    // Chain steps carry reviewed facts as F facts (prepare allows that prefix only for them).
    let mut reviewed_facts = vec![];
    for selection in selections.iter().filter(|s| s["fact_id"].as_str().is_some_and(|id| id.starts_with('F'))) {
        let source = &selection["source"];
        let line = source["line"].as_u64().ok_or(invalid("reviewed_fact_without_line"))? as usize;
        reviewed_facts.push(ReviewedFact {
            id: text(&selection["fact_id"])?,
            statement: text(&selection["statement"])?,
            seals: selection["seals"].as_array().into_iter().flatten().map(text).collect::<Result<_>>()?,
            path: text(&source["path"])?,
            start_line: line,
            end_line: source["end_line"].as_u64().map_or(line, |e| e as usize),
        });
    }
    let context = Context {
        schema_version: 1,
        require_location: items.iter().any(|e| !e.symbols.is_empty()),
        answer_permissions,
        evidence: items,
        notices,
        seals,
        search_limits,
        unknowns,
        strict_text: true,
        precise_location: true,
        reviewed_facts,
        allow_patch: false,
        compact_items: false,
    };
    context.validate()?;
    Ok(context)
}

/// Declaration line: the first code line of the chunk naming the symbol as a whole identifier.
/// Chunks start at their attributes, doc comments or decorators, so those lines are skipped.
/// Still a heuristic over text, not a parser.
fn symbols(catalog: &Catalog, path: &str, start: usize, lines: &[String]) -> Vec<Symbol> {
    let Some(source) = catalog.source_by_path(path) else { return vec![] };
    let end = start + lines.len() - 1;
    let mut found: Vec<Symbol> = vec![];
    for symbol in catalog.symbols().values().filter(|s| s.source_id == source.id) {
        let Some(chunk) = catalog.chunk(&symbol.chunk_id) else { continue };
        if chunk.start_line < start || chunk.end_line > end {
            continue;
        }
        let Some((line, column)) = declaration_in(&symbol.name, chunk.start_line, chunk.end_line, lines, start) else { continue };
        if !found.iter().any(|s| s.name == symbol.name && s.declaration_line == line) {
            found.push(Symbol { name: symbol.name.clone(), declaration_line: line, name_column: column, end_line: chunk.end_line });
        }
    }
    found.sort_by(|a, b| (a.declaration_line, &a.name).cmp(&(b.declaration_line, &b.name)));
    found
}

/// The declaration line and name column of `symbol` in its edition, by the same rule the envelope
/// uses to give `declaration_line` (`declaration_in`), read from the edition's snapshot. None when
/// no code line of its chunk names it.
pub fn declaration_of(catalog: &Catalog, symbol: &librarian_ingest::Symbol) -> Option<(usize, usize)> {
    let path = &catalog.sources().get(&symbol.source_id)?.path;
    let chunk = catalog.chunk(&symbol.chunk_id)?;
    let text = String::from_utf8_lossy(catalog.source_bytes(path)?);
    let lines: Vec<&str> = text.lines().collect();
    if chunk.start_line == 0 || chunk.end_line > lines.len() {
        return None;
    }
    declaration_in(&symbol.name, chunk.start_line, chunk.end_line, &lines, 1)
}

/// The one rule for a declaration line: the first line of `start..=end` that is not an annotation
/// and names `name` as a whole identifier, with its column. `lines[0]` is line `first`, and the
/// range must be inside them. Multi-line annotations are not followed: a continuation line that
/// names the symbol is taken as its declaration.
fn declaration_in<S: AsRef<str>>(name: &str, start: usize, end: usize, lines: &[S], first: usize) -> Option<(usize, usize)> {
    (start..=end)
        .filter(|n| !annotation(lines[n - first].as_ref()))
        .find_map(|n| Some((n, identifier_column(lines[n - first].as_ref(), name)?)))
}

/// Lines that annotate a declaration instead of declaring: `#[attr]`, `///` and other comments,
/// Python `@decorator` and `# comment`.
fn annotation(line: &str) -> bool {
    let line = line.trim_start();
    ["#", "//", "/*", "*", "@"].iter().any(|p| line.starts_with(p))
}

/// One-based Unicode scalar column of `name` as a whole identifier in `line`.
fn identifier_column(line: &str, name: &str) -> Option<usize> {
    let chars: Vec<char> = line.chars().collect();
    let target: Vec<char> = name.chars().collect();
    let part = |c: &char| c.is_alphanumeric() || *c == '_';
    (0..chars.len().checked_sub(target.len())? + 1).find_map(|i| {
        let fits = chars[i..i + target.len()] == target[..]
            && (i == 0 || !part(&chars[i - 1]))
            && chars.get(i + target.len()).is_none_or(|c| !part(c));
        fits.then_some(i + 1)
    })
}

/// A prepared query the claims context cannot be made from.
fn invalid(check: &str) -> Notice {
    Notice::new(Id::ClaimsContextInvalid).with("check", check)
}

fn text(value: &Value) -> Result<String> {
    Ok(value.as_str().ok_or(invalid("text_expected_in_prepared_query"))?.to_owned())
}

fn pretty(value: &impl serde::Serialize) -> Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Opt-in rules of the claims contract. New questions get all of them; a recorded question
/// keeps the ones it was asked with, so its bytes still verify.
struct Rules {
    strict_text: bool,
    precise_location: bool,
    /// Recorded questions only: the unified diff of the first patch questions.
    allow_patch: bool,
    /// Recorded with each question: the query carries each excerpt once.
    compact_items: bool,
}

fn derive(catalog: &Catalog, turn: &Path, answer_permissions: AnswerPermissions, rules: Rules) -> Result<(Vec<u8>, Vec<u8>)> {
    let bundle = turn.join("prepared/bundle");
    let query: Value = serde_json::from_slice(&fs::read(bundle.join("query.json"))?)?;
    let question = fs::read_to_string(bundle.join("question.txt"))?;
    let mut context = context(catalog, &query, answer_permissions)?;
    context.strict_text = rules.strict_text;
    context.precise_location = rules.precise_location;
    context.allow_patch = rules.allow_patch;
    context.compact_items = rules.compact_items;
    let mut claims_query = claims::query(&context, &question)?.into_bytes();
    claims_query.push(b'\n');
    Ok((pretty(&context)?, claims_query))
}

/// Writes claims/context.json and claims/query.json from a bundle already prepared and verified,
/// once (RD-20): neither is ever written over. What the answer may carry (`answer_permissions`)
/// comes with the question (RD-20), and is recorded with it.
pub fn write(catalog: &Catalog, turn: &Path, answer_permissions: AnswerPermissions, compact_items: bool) -> Result<()> {
    let rules = Rules { strict_text: true, precise_location: true, allow_patch: false, compact_items };
    let (context, query) = derive(catalog, turn, answer_permissions, rules)?;
    let dir = turn.join(DIR);
    fs::create_dir(&dir)?;
    publish_immutable(&dir, "context.json", &context)?;
    publish_immutable(&dir, "query.json", &query)?;
    Ok(())
}

/// Re-derives both files with the recorded permissions and rules; any differing byte is refused.
/// Call after `prepare::verify`, which vouches for the bundle this derives from.
pub fn verify(catalog: &Catalog, turn: &Path) -> Result<Context> {
    let dir = turn.join(DIR);
    let recorded: Context = serde_json::from_slice(&fs::read(dir.join("context.json"))?)?;
    let (context, query) = derive(catalog, turn, recorded.answer_permissions, Rules { strict_text: recorded.strict_text, precise_location: recorded.precise_location, allow_patch: recorded.allow_patch, compact_items: recorded.compact_items })?;
    if fs::read(dir.join("context.json"))? != context || fs::read(dir.join("query.json"))? != query {
        return Err(Notice::new(Id::QueryMismatch).with("part", "claims_context_or_query").into());
    }
    Ok(recorded)
}

/// The answer as the check reads it: out of one Markdown fence, if it has one, and with the
/// citations the Librarian completes from the evidence (`claims::resolve`).
pub fn resolved(context: &Context, answer: &str) -> (String, Vec<claims::Resolution>, bool) {
    let fenced = claims::extract_fenced(answer);
    let (body, resolutions) = claims::resolve(context, fenced.unwrap_or(answer));
    (body, resolutions, fenced.is_some())
}

/// Checks one answer and writes check.json next to it, once. One Markdown fence around the JSON is
/// accepted and recorded as `extracted_from_fence`; each citation completed is an adjustment of the
/// catalog in `adjustments` (RD-26, RD-60); the model the answer declares is recorded, not checked;
/// the raw answer is kept by the send itself.
pub fn check(context: &Context, send: &Path, answer: &str) -> Result<Value> {
    let (body, resolutions, fenced) = resolved(context, answer);
    let report = claims::check(context, &body)?;
    let parsed: Option<claims::Response> = serde_json::from_str(&body).ok();
    // The diff each claim's edits describe, derived from the evidence when the edits pass.
    let diffs: serde_json::Map<String, Value> = parsed
        .iter()
        .flat_map(|r| &r.claims)
        .filter_map(|c| claims::edits_diff(context, c).map(|d| (c.id.clone(), json!(d))))
        .collect();
    let declared_model = parsed.as_ref().map(|r| r.model.clone());
    let mut value = json!({
        "response_sha256": hash(answer.as_bytes()),
        "extracted_from_fence": fenced,
        "report": report,
        "declared_model": declared_model,
        "claims": parsed.map(|r| r.claims),
        // A passed check says the answer points at real lines in the shape asked; its meaning stays pending.
        "seals": [Seal::MechanicalCheckOnly.as_str()],
    });
    if !resolutions.is_empty() {
        value["adjustments"] = json!(claims::adjustments(&resolutions));
    }
    // Each derived diff also as a file the person can `git apply`; nothing touches the project.
    for (id, diff) in &diffs {
        let safe: String = id.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
        publish_immutable(send, &format!("patch-{safe}.diff"), diff.as_str().unwrap_or_default().as_bytes())?;
    }
    if !diffs.is_empty() {
        value["diffs"] = Value::Object(diffs);
    }
    publish_immutable(send, "check.json", &pretty(&value)?)?;
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::{annotation, identifier_column};

    #[test]
    fn attributes_comments_and_decorators_are_not_declarations() {
        for line in ["    #[inline]", "/// ray_from_pixel builds a ray", "  // ray_from_pixel", " * ray_from_pixel",
            "@lru_cache  # dijkstra", "# dijkstra helper", "/* dijkstra */"] {
            assert!(annotation(line), "{line}");
        }
        for line in ["    pub fn ray_from_pixel(&self) {", "def dijkstra(graph):", "class Graph:", "async def run():"] {
            assert!(!annotation(line), "{line}");
        }
    }

    #[test]
    fn identifier_column_counts_unicode_scalars_and_whole_words() {
        assert_eq!(identifier_column("    pub fn ray_from_pixel(&self)", "ray_from_pixel"), Some(12));
        assert_eq!(identifier_column("def dijkstra(graph):", "dijkstra"), Some(5));
        assert_eq!(identifier_column("def dijkstra_2(g):", "dijkstra"), None);
        assert_eq!(identifier_column("# câmera\tfn câmera()", "câmera"), Some(3));
        assert_eq!(identifier_column("x", "longer"), None);
    }
}
