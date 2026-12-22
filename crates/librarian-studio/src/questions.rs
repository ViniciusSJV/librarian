//! "Eu pergunto, o Librarian separa": a question typed about performance is recognized by rules
//! over its words (after the project's lexicon), answered from the latest "Medir tudo" and split
//! into small questions: facts for the light model, changes for the ladder. No LLM decides the
//! route; every number in the text comes from the measure.
#![cfg_attr(not(test), expect(dead_code, reason = "kept compiled without a route until the agents phase (RD-23, RD-81): the performance question (ES3; spec-01, line 27). Module-wide: it warns only when no unused item is left here for it to silence, never item by item"))]
use crate::instrument::KINDS;
use crate::store::Store;
use librarian_ingest::{search::{tokens, Lexicon}, Catalog, Result};
use serde_json::{json, Value};
use std::collections::BTreeSet;

/// The kinds of question, tried in this order; the first whose rule matches wins.
const INTENTS: [&str; 3] = ["optimize", "where", "heavy"];
/// How many functions an answer lists. Only the length of the text: nothing is classified by it.
const LISTED: usize = 5;
/// How to read a measure's numbers: it goes with every answer and every change sent to a model.
const READING: &str = "How to read: calls are the count of the statement Measure all put at the function's entry; passes and observed count are of one line and may not be how many times the function was called; instrumented time is inclusive (it counts what the function calls), summed over threads and inflated by the counting itself, so it is not the function's own cost nor how many times it ran.";

const OPTIMIZE: &[&str] = &["otimize", "otimizar", "otimiza", "otimizacao", "melhore", "acelere", "acelerar", "optimize", "speed"];
const WHERE: &[&str] = &["onde", "where"];
const IMPROVE: &[&str] = &["otimizar", "melhorar", "ganhar", "acelerar", "optimize", "improve"];
const HEAVY: &[&str] = &["pesa", "pesam", "pesado", "pesada", "pesados", "lento", "lenta", "lentas", "demora", "demoram", "gargalo", "custa", "caro",
    "heavy", "slow", "slowest", "hot", "expensive", "bottleneck"];

/// Each token of the question with the members of its lexicon group (raio → ray, rays).
fn expand(question: &str, lexicon: &Lexicon) -> Vec<BTreeSet<String>> {
    tokens(question).into_iter().map(|t| {
        let mut all = BTreeSet::from([t.clone()]);
        for group in &lexicon.groups {
            let folded: Vec<String> = group.iter().flat_map(|w| tokens(w)).collect();
            if folded.contains(&t) {
                all.extend(folded);
            }
        }
        all
    }).collect()
}

/// A function a question can name, whether or not any measure has counted it.
pub struct Candidate {
    pub symbol: String,
    pub name: String,
    pub path: String,
}

/// The qualified names the question writes (`Stripe::default`, `Settings.url`). A file is not one:
/// a word with a path separator, or the path of a source of the edition (`src/app.py`, `app.py`).
fn written_qualified<'a>(question: &'a str, functions: &[Candidate]) -> Vec<&'a str> {
    let is_file = |w: &str| w.contains(['/', '\\']) || functions.iter().any(|f| f.path == w || f.path.ends_with(&format!("/{w}")));
    question.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric() && c != '_' && c != '>')).filter(|w| {
        w.starts_with(char::is_alphabetic) && (w.contains("::") || w.split_once('.').is_some_and(|(_, after)| !after.is_empty())) && !is_file(w)
    }).collect()
}

/// The functions the question asks for by qualified name, one entry each. A name written whole can
/// hold several such words (`ops::Mul<Tuple> for Matrix<4>::mul`): they are that one name.
fn asked_targets(question: &str, functions: &[Candidate]) -> Vec<String> {
    let written = tokens(question);
    let inside = |outer: &[String], inner: &[String]| !inner.is_empty() && outer.windows(inner.len()).any(|w| w == inner);
    let mut targets: Vec<String> = vec![];
    for word in written_qualified(question, functions) {
        let want = tokens(word);
        let whole = functions.iter().filter(|f| split_last(&f.name).is_some())
            .map(|f| (tokens(&f.name), f))
            .filter(|(name, _)| name.len() > want.len() && inside(name, &want) && inside(&written, name))
            .max_by_key(|(name, _)| name.len()).map(|(_, f)| f.name.clone());
        let target = whole.unwrap_or_else(|| word.to_owned());
        if !targets.contains(&target) {
            targets.push(target);
        }
    }
    targets
}

/// The functions of the edition the question names by qualified name (`World::intersect_world`),
/// each settled on exactly one declaration; a name missing or matching several adds nothing.
pub fn named_functions(question: &str, catalog: &Catalog) -> Vec<String> {
    let mut functions: Vec<Candidate> = catalog.symbols().values().filter(|s| KINDS.contains(&s.kind.as_str()))
        .map(|s| Candidate { symbol: s.id.clone(), name: short(&s.qualified_name).to_owned(), path: catalog.sources().get(&s.source_id).map_or(String::new(), |src| src.path.clone()) })
        .collect();
    functions.sort_by(|a, b| (&a.name, &a.path, &a.symbol).cmp(&(&b.name, &b.path, &b.symbol)));
    let mut found: Vec<String> = vec![];
    for name in asked_targets(question, &functions) {
        let part = resolve_text(&name, Some(&name), &functions);
        if let (Some("resolved"), Some(symbol)) = (part["status"].as_str(), part["symbol"].as_str()) {
            if !found.iter().any(|s| s == symbol) {
                found.push(symbol.to_owned());
            }
        }
    }
    found
}

/// A name's parts around its last separator (`::` in Rust, `.` in Python).
fn split_last(name: &str) -> Option<(&str, &str)> {
    name.rsplit_once("::").or_else(|| name.rsplit_once('.'))
}

/// How a function's name can be written with its owner: the type alone, with and without generics,
/// as in `Stripe::default` for `Default for Stripe::default`.
fn owner_forms(name: &str) -> Vec<String> {
    let Some((owner, last)) = split_last(name) else { return vec![] };
    let owner = owner.rsplit_once(" for ").map_or(owner, |(_, kind)| kind);
    let bare = owner.split('<').next().unwrap_or(owner);
    let tail = |o: &str| split_last(o).map_or(o.to_owned(), |(_, t)| t.to_owned());
    [owner, bare].iter().map(|o| format!("{}::{last}", tail(o))).collect()
}

/// Which function the question names, from every function of the edition and nothing else: a measure
/// plays no part, so a function with no count is a target like any other. The name written whole
/// comes first, then with its owner, then its last part alone, which a qualified name never falls
/// back to. Among equals, the longest; several left is an ambiguity, for the person to settle. Several
/// qualified names are settled one by one, and none is dropped on the way.
fn resolve(question: &str, functions: &[Candidate]) -> Value {
    let asked = asked_targets(question, functions);
    if asked.len() > 1 {
        return resolve_each(&asked, functions);
    }
    resolve_text(question, asked.first().map(String::as_str), functions)
}

/// Each name asked for, on its own. All of them settled on one function is that function; anything
/// else is left for the person, with every name accounted for, and nothing is built on only a part.
fn resolve_each(asked: &[String], functions: &[Candidate]) -> Value {
    let parts: Vec<Value> = asked.iter().map(|name| {
        let mut part = resolve_text(name, Some(name), functions);
        part["asked"] = json!(name);
        part
    }).collect();
    let with = |status: &str| parts.iter().filter(|p| p["status"] == status).collect::<Vec<_>>();
    let (missing, open, found) = (with("not_found"), with("ambiguous"), with("resolved"));
    let names = |some: &[&Value]| some.iter().filter_map(|p| p["asked"].as_str()).collect::<Vec<_>>().join(" e ");
    let candidates: Vec<Value> = parts.iter().flat_map(|p| p["candidates"].as_array().cloned().unwrap_or_default()).collect();
    if !missing.is_empty() {
        return json!({ "status": "not_found", "written": names(&missing), "candidates": candidates, "targets": parts });
    }
    if !open.is_empty() {
        return json!({ "status": "ambiguous", "written": names(&open), "candidates": candidates, "targets": parts });
    }
    let symbols: BTreeSet<&str> = found.iter().filter_map(|p| p["symbol"].as_str()).collect();
    if symbols.len() == 1 {
        return parts[0].clone();
    }
    let named: Vec<Value> = found.iter().map(|p| json!({ "symbol": p["symbol"], "name": p["name"], "path": p["path"] })).collect();
    json!({ "status": "ambiguous", "written": names(&found), "candidates": named, "targets": parts })
}

fn resolve_text(question: &str, qualified: Option<&str>, functions: &[Candidate]) -> Value {
    let written = tokens(question);
    let writes = |text: &str| -> Option<usize> { let want = tokens(text); (!want.is_empty() && written.windows(want.len()).any(|w| w == want.as_slice())).then_some(want.len()) };
    let score = |f: &Candidate| -> Option<(u8, usize)> {
        if split_last(&f.name).is_some() {
            if let Some(len) = writes(&f.name) {
                return Some((3, len));
            }
            if let Some(len) = owner_forms(&f.name).iter().filter_map(|o| writes(o)).max() {
                return Some((2, len));
            }
        }
        if qualified.is_some() {
            return None;
        }
        writes(split_last(&f.name).map_or(f.name.as_str(), |(_, last)| last)).map(|len| (1, len))
    };
    let scored: Vec<(&Candidate, (u8, usize))> = functions.iter().filter_map(|f| score(f).map(|s| (f, s))).collect();
    let best = scored.iter().map(|(_, s)| *s).max();
    let chosen: Vec<&Candidate> = scored.iter().filter(|(_, s)| Some(*s) == best).map(|(f, _)| *f).collect();
    let list = |found: &[&Candidate]| found.iter().map(|f| json!({ "symbol": f.symbol, "name": f.name, "path": f.path })).collect::<Vec<_>>();
    match (chosen.as_slice(), qualified) {
        ([only], _) => json!({ "status": "resolved", "symbol": only.symbol, "name": only.name, "path": only.path }),
        ([], Some(written)) => {
            // What shares its last part goes in the answer as a suggestion, never as the target.
            let last = split_last(written).map_or(written, |(_, l)| l);
            let want = tokens(last);
            let near: Vec<&Candidate> = functions.iter().filter(|f| tokens(split_last(&f.name).map_or(f.name.as_str(), |(_, l)| l)) == want).collect();
            json!({ "status": "not_found", "written": written, "candidates": list(&near) })
        }
        ([], None) => json!({ "status": "none" }),
        (many, written) => {
            let shown = written.map(str::to_owned).unwrap_or_else(|| split_last(&many[0].name).map_or(many[0].name.clone(), |(_, l)| l.to_owned()));
            json!({ "status": "ambiguous", "written": shown, "candidates": list(many) })
        }
    }
}

/// The answer when the question names no one function: nothing is measured or sent for it. With
/// several names, each one is answered for.
fn unresolved(target: &Value) -> Vec<String> {
    if let Some(parts) = target["targets"].as_array() {
        let found: Vec<String> = parts.iter().filter(|p| p["status"] == "resolved")
            .map(|p| format!("{} ({})", p["name"].as_str().unwrap_or("?"), p["path"].as_str().unwrap_or("?"))).collect();
        if found.len() == parts.len() {
            return vec![format!("The question names {} functions: {}. The Librarian takes one at a time: ask about each.", found.len(), found.join(", "))];
        }
        let mut out: Vec<String> = parts.iter().filter(|p| p["status"] != "resolved").flat_map(unresolved).collect();
        if !found.is_empty() {
            out.push(format!("Also asked for, and found: {}. Nothing was put together with only part of the request: ask about one function at a time.", found.join(", ")));
        }
        return out;
    }
    let found: Vec<&Value> = target["candidates"].as_array().into_iter().flatten().collect();
    let written = target["written"].as_str().unwrap_or("?");
    let names: Vec<String> = found.iter().take(LISTED).map(|f| format!("{} ({})", f["name"].as_str().unwrap_or("?"), f["path"].as_str().unwrap_or("?"))).collect();
    let more = if found.len() > LISTED { format!(", e mais {}", found.len() - LISTED) } else { String::new() };
    if target["status"] == "not_found" {
        let mut out = vec![format!("No function {written} in this edition. The Librarian does not swap the target for another function with a similar name.")];
        if !names.is_empty() {
            out.push(format!("With the same last name: {}{more}. Say which, with the whole name.", names.join(", ")));
        }
        return out;
    }
    let same = found.windows(2).all(|w| w[0]["name"] == w[1]["name"]);
    vec![format!("The name {written} matches {} functions: {}{more}. {}", found.len(), names.join(", "),
        if same { "They have the same name, and the question cannot tell them apart by file.".to_owned() }
        else { format!("The Librarian does not choose: say which, for example: optimize {}.", found[0]["name"].as_str().unwrap_or("?")) })]
}

/// The intent, the words that decided it and the function the question names, if any.
pub fn route(question: &str, lexicon: &Lexicon, functions: &[Candidate]) -> Value {
    let words = expand(question, lexicon);
    let hit = |list: &[&str]| -> Vec<String> {
        words.iter().filter_map(|w| w.iter().find(|x| list.contains(&x.as_str())).cloned()).collect()
    };
    let target = resolve(question, functions);
    let named = target["name"].as_str();
    for intent in INTENTS {
        let matched: Vec<String> = match intent {
            "optimize" => if target["status"] != "none" { hit(OPTIMIZE) } else { vec![] },
            "where" => { let (w, i) = (hit(WHERE), hit(IMPROVE)); if w.is_empty() || i.is_empty() { vec![] } else { [w, i].concat() } }
            _ => hit(HEAVY),
        };
        if !matched.is_empty() {
            return json!({ "intent": intent, "matched": matched, "function": named, "target": target });
        }
    }
    json!({ "intent": null, "matched": [], "function": named, "target": target })
}

fn int(v: f64) -> String {
    let digits = format!("{}", v.round() as i64);
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    out
}

fn short(name: &str) -> &str {
    name.strip_prefix("impl ").unwrap_or(name)
}

fn calls(row: &Value) -> f64 {
    row["calls"].as_f64().unwrap_or(0.)
}

/// A count as written in a text, by what its line can be said to be (`count_kind`, in instrument.rs):
/// only the statement the measure put at a function's entry reads as its calls.
fn counted(row: &Value, rows: &[&Value], seen: &str) -> String {
    let at = row["at"].as_str().and_then(|a| a.rsplit_once(':')).map_or("?", |(_, line)| line);
    let n = int(calls(row));
    match row["count_kind"].as_str() {
        Some("entry_calls") => format!("{n} calls{seen}"),
        Some("own_counter") => format!("{n} passes{seen} through line {at}, from the project's own counter (may not be how many times the function was called)"),
        Some("several_lines") => {
            let lines = rows.iter().filter(|r| r["symbol"] == row["symbol"]).count();
            format!("{n} passes{seen} through line {at} (one of {lines} counted lines; may not be how many times the function was called)")
        }
        _ => format!("observed count of {n}"),
    }
}

/// The instrumented time as written in a text. A line with none has none: not zero.
fn time(row: &Value) -> String {
    row["cpu_ms"].as_f64().map_or("instrumented time not recorded".to_owned(), |ms| format!("{} ms of instrumented time", int(ms)))
}

/// What the measure observed in the whole project, for a text that lists only part of it.
fn coverage_note(coverage: &Value) -> String {
    let n = |field: &str| coverage[field].as_u64().unwrap_or(0);
    let no_line = coverage["zero_evidence"]["no_line"].as_u64().unwrap_or(0);
    format!("This measure has a count or a statement in {} of {} functions: {} with a count above zero; {} with a printed zero; {no_line} that got the statement and printed no line; {} without coverage. None of these cases proves the function did not run.",
        n("counted"), n("total"), n("counted_and_ran"), n("counted_no_passes").saturating_sub(no_line), n("no_coverage"))
}

/// The two rankings a measure allows, each under its own name; no function here is called the
/// heaviest, and one with no calls observed is in neither.
fn rankings(rows: &[&Value]) -> Vec<String> {
    let ran: Vec<&Value> = rows.iter().copied().filter(|r| calls(r) > 0.).collect();
    if ran.is_empty() {
        return vec!["No function had a count above zero in this measure.".to_owned()];
    }
    let name = |r: &Value| short(r["name"].as_str().unwrap_or("?")).to_owned();
    let mut timed: Vec<&Value> = ran.iter().copied().filter(|r| r["cpu_ms"].is_number()).collect();
    timed.sort_by(|a, b| b["cpu_ms"].as_f64().unwrap_or(0.).total_cmp(&a["cpu_ms"].as_f64().unwrap_or(0.)));
    let mut out = vec![format!("Highest observed count: {}.",
        ran.iter().take(LISTED).map(|r| format!("{} ({}, {})", name(r), counted(r, rows, ""), time(r))).collect::<Vec<_>>().join(", "))];
    if !timed.is_empty() {
        out.push(format!("Highest instrumented time observed, for reference: {}.",
            timed.iter().take(LISTED).map(|r| format!("{} ({}, {})", name(r), time(r), counted(r, rows, ""))).collect::<Vec<_>>().join(", ")));
    }
    out
}

/// What the measure says of a function with no count above zero, by its evidence: never that it did
/// not run, which no measure can say.
fn without_calls(symbol: &str, name: &str, coverage: &Value) -> Vec<String> {
    let found: Vec<&Value> = coverage["functions"].as_array().into_iter().flatten().filter(|f| f["symbol"] == symbol).collect();
    let zeros: BTreeSet<&str> = found.iter().filter_map(|f| f["zero_evidence"].as_str()).collect();
    let states: BTreeSet<&str> = found.iter().filter_map(|f| f["coverage_state"].as_str()).collect();
    let mut out: Vec<String> = zeros.iter().map(|zero| match *zero {
        "entry_zero" => format!("The entry statement of {name} counted zero in this measure; that does not prove the function did not run, because the program may reset the counts while running."),
        "no_line" => format!("{name} got the statement and the measure printed no count for it; that does not prove the function did not run."),
        "own_zero" => format!("The counted line of {name} had no passes in this measure, which does not prove the function did not run."),
        "several_zero" => format!("None of the counted lines of {name} had passes in this measure, which does not prove the function did not run."),
        _ => format!("{name} has an observed count of zero in this measure, and its origin does not tell whether the function ran."),
    }).collect();
    // The median of the repetitions is zero and one of them is not.
    if states.contains("counted_and_ran") {
        out.push(format!("The median of the repetitions of {name} is zero, but at least one repetition observed passes. That proves there was a pass; the highest value is not how many times the function was called."));
    }
    if states.contains("no_coverage") || out.is_empty() {
        out.push(format!("{name} has no coverage in this measure: the measure did not observe this function, which does not mean it did not run, nor that it ran."));
    }
    out
}

impl Store {
    /// The typed question, recognized, answered from the latest "Medir tudo" and split into the
    /// small questions the light model and the ladder receive.
    /// A question the rules do not recognize comes back with no intent: it is for the model. One
    /// they recognize, before any measure, comes back asking for "Medir tudo".
    pub fn performance_question(&self, key: &str, run: &str, question: &str) -> Result<Value> {
        let lexicon = self.settings(key)?.lexicon;
        // The target comes first, from the edition: the measure is read only after it is known.
        let catalog = Catalog::load(&self.edition(key, run)?)?;
        let mut functions: Vec<Candidate> = catalog.symbols().values().filter(|s| KINDS.contains(&s.kind.as_str()))
            .map(|s| Candidate { symbol: s.id.clone(), name: short(&s.qualified_name).to_owned(), path: catalog.sources().get(&s.source_id).map_or(String::new(), |src| src.path.clone()) })
            .collect();
        functions.sort_by(|a, b| (&a.name, &a.path, &a.symbol).cmp(&(&b.name, &b.path, &b.symbol)));
        let route = route(question, &lexicon, &functions);
        if matches!(route["intent"].as_str(), Some("where" | "optimize")) && matches!(route["target"]["status"].as_str(), Some("ambiguous" | "not_found")) {
            return Ok(json!({ "route": route, "answer": unresolved(&route["target"]), "facts": [], "changes": [] }));
        }
        if self.latest_measure(key, run)?.is_none() {
            let needs_measure = route["intent"].is_string();
            let manual = self.manual_counts(key, Some(run))?;
            let manual = manual.as_array().map_or(&[][..], |m| m.as_slice());
            let lines: u64 = manual.iter().filter_map(|m| m["lines"].as_u64()).sum();
            let commands: Vec<&str> = manual.iter().filter_map(|m| m["command"].as_str()).collect();
            let answer = if manual.is_empty() {
                "To answer, the Librarian needs to know how many times each function runs, and this edition has no such measure.".to_owned()
            } else {
                format!("This edition has no Measure all, where this answer comes from. {} printed manual counts on {lines} {}, which stay out of this answer: see them in Investigate.",
                    commands.iter().map(|c| format!("«{c}»")).collect::<Vec<_>>().join(", "), if lines == 1 { "line" } else { "lines" })
            };
            return Ok(json!({ "route": route, "needs_measure": needs_measure, "facts": [], "changes": [], "answer": [answer] }));
        }
        let hot = self.hotspots(key, run)?;
        let rows: Vec<&Value> = hot["rows"].as_array().into_iter().flatten().filter(|r| r["symbol"].is_string()).collect();
        let coverage = &hot["coverage"];
        let mut facts: Vec<Value> = vec![];
        let mut changes: Vec<Value> = vec![];
        let mut answer: Vec<String> = vec![];
        let fact = |symbol: &Value, text: String| json!({ "to": "qwen", "symbol": symbol, "nodes": [symbol], "text": text });
        match route["intent"].as_str() {
            Some("heavy") => {
                answer.extend(rankings(&rows));
                answer.push(coverage_note(coverage));
            }
            // No function named: the measure gives the numbers, and the choice is the person's.
            Some("where") if route["function"].is_null() => {
                answer.extend(rankings(&rows));
                if let Some(first) = rows.iter().find(|r| calls(r) > 0.).and_then(|r| r["name"].as_str()) {
                    answer.push(format!("The Librarian does not choose the target: say which function, for example: optimize {}.", short(first)));
                }
                answer.push(coverage_note(coverage));
            }
            Some("where") | Some("optimize") => {
                let name = route["function"].as_str().unwrap_or("?");
                let symbol = &route["target"]["symbol"];
                let Some(target) = rows.iter().find(|r| &r["symbol"] == symbol).copied().filter(|r| calls(r) > 0.) else {
                    answer.extend(without_calls(symbol.as_str().unwrap_or_default(), name, coverage));
                    return Ok(json!({ "route": route, "answer": answer, "facts": [], "changes": [], "execution": hot["execution"], "limits": [READING] }));
                };
                // Callers counted at least 5% of its calls; a recursive function may have none, so
                // the most frequent one stays. The two numbers are not the calls from one to the
                // other, and the answer says what it left out.
                let all: Vec<&Value> = target["callers"].as_array().into_iter().flatten().collect();
                let mut callers: Vec<&Value> = all.iter().copied().filter(|c| calls(c) >= calls(target) * 0.05).collect();
                if callers.is_empty() {
                    callers.extend(all.first().copied());
                }
                answer.push(format!("{name}: {} in this measure, {}.", counted(target, &rows, " observed"), time(target)));
                if !callers.is_empty() {
                    let left = all.len() - callers.len();
                    answer.push(format!("Who calls it, by the written name, with the observed count of each caller (not the calls made to it): {}.{}",
                        callers.iter().map(|c| format!("{} ({})", short(c["name"].as_str().unwrap_or("?")), int(calls(c)))).collect::<Vec<_>>().join(", "),
                        if left > 0 { format!(" Another {left} callers have a count below 5% of its count and were left out.") } else { String::new() }));
                }
                for c in &callers {
                    let Some(row) = rows.iter().find(|r| r["symbol"] == c["symbol"]) else { continue };
                    let caller = short(row["name"].as_str().unwrap_or("?"));
                    for line in row["calls_out"].as_array().into_iter().flatten().filter(|l| l["targets"].as_array().into_iter().flatten().any(|t| t["symbol"] == target["symbol"])) {
                        let reaches = if c["homonyms"] == true { "may call, by the written name," } else { "calls" };
                        let of_target = if target["count_kind"] == "entry_calls" { int(calls(target)) } else { counted(target, &rows, "") };
                        facts.push(fact(&row["symbol"], format!(
                            "{caller} {reaches} {name} at line {} (`{}`). The measure counted {} of {caller} and {of_target} of {name}. What does that line compute each time, and on which values does it depend? Cite line {}.",
                            line["line"], line["text"].as_str().unwrap_or(""), counted(row, &rows, ""), line["line"])));
                    }
                }
                let mut nodes = vec![target["symbol"].clone()];
                nodes.extend(callers.iter().map(|c| c["symbol"].clone()));
                changes.push(json!({ "to": "ladder", "symbol": target["symbol"], "nodes": nodes, "text": format!(
                    "{name}: {} in this measure, {}{}. {READING} {} What can change so it works less, without changing the outputs or the test results? Propose up to three different changes, one per HYPOTHESIS.",
                    counted(target, &rows, " observed"), time(target),
                    if callers.is_empty() { String::new() } else { format!("; who calls it, by the written name: {}", callers.iter().map(|c| short(c["name"].as_str().unwrap_or("?"))).collect::<Vec<_>>().join(" and ")) },
                    coverage_note(coverage)) }));
            }
            _ => answer.push("The question was not recognized. Ask, for example: which functions weigh? where to optimize? optimize Groups::intersect.".to_owned()),
        }
        Ok(json!({ "route": route, "answer": answer, "facts": facts, "changes": changes, "execution": hot["execution"],
            "limits": ["The route comes from rules over the words of the question, after the project's lexicon; no model chooses.", READING] }))
    }
}

#[cfg(test)]
mod tests {
    use super::{route, Candidate};
    use librarian_ingest::search::Lexicon;
    use serde_json::Value;

    fn functions(names: &[&str]) -> Vec<Candidate> {
        names.iter().enumerate().map(|(i, n)| Candidate { symbol: format!("s{i}"), name: (*n).to_owned(), path: format!("f{i}.rs") }).collect()
    }

    /// The rule on names alone: nothing here knows of any measure.
    #[test]
    fn the_target_is_resolved_from_the_names_alone() {
        let lexicon = Lexicon { groups: vec![], stop_words: vec![] };
        let names = functions(&["Default for Sphere::default", "Default for Stripe::default", "Stripe::color", "Groups::intersect", "intersect", "unica", "Matrix<4>::inverse", "Settings.url", "Mul<Tuple> for Matrix<4>::mul"]);
        let target = |q: &str| route(q, &lexicon, &names)["target"].clone();
        let name = |q: &str| target(q)["name"].as_str().map(str::to_owned);
        // With its owner: the type of an impl, and only that.
        assert_eq!(name("Otimize o Stripe::default").as_deref(), Some("Default for Stripe::default"));
        assert_eq!(name("Otimize o Default for Sphere::default").as_deref(), Some("Default for Sphere::default"));
        assert_eq!(name("Otimize o Matrix::inverse").as_deref(), Some("Matrix<4>::inverse"));
        assert_eq!(name("Otimize o Matrix<4>::mul").as_deref(), Some("Mul<Tuple> for Matrix<4>::mul"));
        // Written whole beats its last part, and a free function of that name.
        assert_eq!(name("Otimize o Groups::intersect?").as_deref(), Some("Groups::intersect"));
        assert_eq!(name("Otimize o Settings.url").as_deref(), Some("Settings.url"));
        // A qualified name never falls back to its last part.
        for q in ["Otimize o Cube::default", "Otimize o Stripe::nada", "Otimize o Outra.url"] {
            assert_eq!(target(q)["status"], "not_found", "{q}");
            assert!(target(q)["symbol"].is_null(), "{q}");
        }
        assert_eq!(target("Otimize o Cube::default")["written"], "Cube::default");
        assert_eq!(target("Otimize o Cube::default")["candidates"].as_array().unwrap().len(), 2);
        assert_eq!(route("Otimize o Cube::default", &lexicon, &names)["intent"], "optimize");
        // Unqualified: several is an ambiguity, one is the target.
        assert_eq!(target("Otimize default")["status"], "ambiguous");
        assert_eq!(target("Otimize default")["candidates"].as_array().unwrap().len(), 2);
        assert_eq!(target("Otimize intersect")["status"], "ambiguous");
        assert_eq!(name("Otimize a unica").as_deref(), Some("unica"));
        assert_eq!(name("Otimize color").as_deref(), Some("Stripe::color"));
        assert_eq!(name("Otimize url").as_deref(), Some("Settings.url"));
        // A part of a name is not the name, and no name at all stays for the model.
        assert_eq!(target("Otimize a unic")["status"], "none");
        assert_eq!(route("Otimize a unic", &lexicon, &names)["intent"], Value::Null);
        assert_eq!(target("A versão 3.5 é boa, otimize")["status"], "none");
        // The same name twice is two functions.
        let twice = functions(&["main", "main"]);
        assert_eq!(route("Otimize main", &lexicon, &twice)["target"]["status"], "ambiguous");
    }

    /// One qualified name asked for, whatever else the question writes.
    #[test]
    fn a_name_written_whole_is_one_target_and_a_file_is_none() {
        let lexicon = Lexicon { groups: vec![], stop_words: vec![] };
        let mut names = functions(&["ops::Mul<Tuple> for Matrix<4>::mul", "Default for Stripe::default", "Tuple::dot"]);
        names[2].path = "src/tuple.rs".to_owned();
        let target = |q: &str| route(q, &lexicon, &names)["target"].clone();
        // A name with `::` in two of its words, as the answers themselves write it.
        let full = target("Otimize o ops::Mul<Tuple> for Matrix<4>::mul");
        assert_eq!((full["status"].as_str(), full["name"].as_str()), (Some("resolved"), Some("ops::Mul<Tuple> for Matrix<4>::mul")));
        assert!(full.get("targets").is_none());
        assert_eq!(target("Otimize o Default for Stripe::default")["name"], "Default for Stripe::default");
        // The file says where, and it is not a function nobody found.
        for q in ["Otimize dot em src/tuple.rs", "Otimize dot em tuple.rs", "Otimize Tuple::dot em src/tuple.rs", "Otimize dot em outro/lugar.rs"] {
            assert_eq!(target(q)["name"], "Tuple::dot", "{q}");
        }
        // Written twice, or in both forms: one function.
        assert_eq!(target("Otimize Tuple::dot e tuple::dot")["name"], "Tuple::dot");
        assert_eq!(target("Otimize Stripe::default, ou Default for Stripe::default")["name"], "Default for Stripe::default");
        // A whole name beside one that is not there is still two names.
        let both = target("Otimize ops::Mul<Tuple> for Matrix<4>::mul e Cube::nada");
        assert_eq!((both["status"].as_str(), both["written"].as_str()), (Some("not_found"), Some("Cube::nada")));
        assert_eq!(both["targets"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn routes_typed_questions_by_words_and_lexicon() {
        let lexicon = Lexicon { groups: vec![vec!["raio".into(), "ray".into()]], stop_words: vec![] };
        let functions = functions(&["Groups::intersect", "World::color_at"]);
        let r = |q: &str| route(q, &lexicon, &functions);
        assert_eq!(r("Quais funções pesam?")["intent"], "heavy");
        // The lexicon widens the words: a synonym of a rule word counts as that word.
        let slow = Lexicon { groups: vec![vec!["devagar".into(), "lento".into()]], stop_words: vec![] };
        assert_eq!(route("Qual parte anda devagar?", &slow, &functions)["intent"], "heavy");
        assert_eq!(r("Onde dá para otimizar?")["intent"], "where");
        let named = r("Otimize o Groups::intersect");
        assert_eq!((named["intent"].as_str(), named["function"].as_str()), (Some("optimize"), Some("Groups::intersect")));
        assert_eq!(r("Bom dia")["intent"], serde_json::Value::Null);
    }
}
