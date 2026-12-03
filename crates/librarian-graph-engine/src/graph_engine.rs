use serde::{Deserialize, Serialize};
use librarian_core::catalog::{Id, Notice};
use std::collections::HashSet;

#[path = "graph_engine/bundle.rs"]
pub mod bundle;
#[path = "graph_engine/capture.rs"]
pub mod capture;
#[path = "graph_engine/filesystem.rs"]
pub mod filesystem;
#[path = "graph_engine/metrics.rs"]
pub mod metrics;
#[path = "graph_engine/nature.rs"]
pub mod nature;

use nature::Nature;

pub use librarian_core::LibrarianFact as Fact;
pub type Source = librarian_core::Source<ExecutionRecord, CaptureLink>;
pub type Evidence = librarian_core::Evidence<Source>;

#[derive(Debug, Deserialize, Clone)]
pub struct Review {
    pub id: String,
    pub fact_id: String,
    pub original_statement: String,
    pub source: ReviewSource,
    pub evaluated_statement: String,
    pub verdict: String,
    pub justification: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct ReviewSource {
    pub id: String,
    pub line: usize,
    pub excerpt: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ExecutionRecord {
    pub id: String,
    pub command: String,
    pub started_at: String,
    pub finished_at: String,
    pub exit_code: i32,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct CaptureLink {
    pub path: String,
    pub sha256: String,
    pub run_id: String,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct ContextRange {
    pub source_id: String,
    pub start: usize,
    pub end: usize,
}

/// How context lines are exported. Plain keeps the original contract byte for byte;
/// Numbered pairs each text with its original file line so no offset must be counted.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LineFormat {
    #[default]
    Plain,
    Numbered,
}

/// Context lines `start..end` (0-based, exclusive) in the requested format.
fn context_lines(
    source: &Source,
    start: usize,
    end: usize,
    format: LineFormat,
) -> serde_json::Value {
    let lines = &source.lines[start..end];
    match format {
        LineFormat::Plain => serde_json::json!(lines),
        LineFormat::Numbered => lines
            .iter()
            .enumerate()
            .map(|(offset, text)| serde_json::json!({"number": start + offset + 1, "text": text}))
            .collect(),
    }
}

#[derive(Debug, Clone)]
pub struct PreparedQuery {
    evidence: Evidence,
    selected_fact_ids: Vec<String>,
    selection_json: String,
    query_json: Option<String>,
    dossier_json: String,
    question: Option<String>,
    radius: usize,
}

pub fn validate_source_ids(sources: &[Source]) -> Result<(), Notice> {
    let mut seen = HashSet::new();

    for source in sources {
        if source.id.trim().is_empty() {
            return Err(Notice::new(Id::DossierInvalid).with("check", "source_id_empty"));
        }
        if !seen.insert(source.id.as_str()) {
            return Err(Notice::new(Id::DossierInvalid).with("check", "duplicate_source").with("source", source.id.as_str()));
        }
    }

    Ok(())
}

pub fn validate_fact_ids(facts: &[Fact]) -> Result<(), Notice> {
    let mut seen = HashSet::new();

    for fact in facts {
        let outcome = fact.validate();
        if !outcome.ok {
            return Err(Notice::new(Id::DossierInvalid).with("check", "fact_invalid").with("fact", fact.id.as_str()).with("reason", outcome.reason.unwrap_or_default()));
        }
        if !seen.insert(fact.id.as_str()) {
            return Err(Notice::new(Id::DossierInvalid).with("check", "duplicate_fact").with("fact", fact.id.as_str()));
        }
    }

    Ok(())
}

pub fn find_fact<'a>(facts: &'a [Fact], fact_id: &str) -> Option<&'a Fact> {
    facts.iter().find(|fact| fact.id == fact_id)
}

pub fn find_source<'a>(sources: &'a [Source], source_id: &str) -> Option<&'a Source> {
    sources.iter().find(|source| source.id == source_id)
}

pub fn validate_reference(fact: &Fact, source: &Source) -> Result<(), Notice> {
    if fact.source_id != source.id {
        return Err(Notice::new(Id::DossierInvalid).with("check", "source_not_found").with("fact", fact.id.as_str()).with("source", fact.source_id.as_str()));
    }

    if fact.line == 0 || fact.line > source.lines.len() {
        return Err(Notice::new(Id::DossierInvalid).with("check", "line_outside_source").with("fact", fact.id.as_str()).with("line", fact.line).with("source", source.id.as_str()).with("source_lines", source.lines.len()));
    }
    if fact.last_line() < fact.line || fact.last_line() > source.lines.len() {
        return Err(Notice::new(Id::DossierInvalid).with("check", "range_outside_source").with("fact", fact.id.as_str()).with("line", fact.line).with("end_line", fact.last_line()).with("source", source.id.as_str()).with("source_lines", source.lines.len()));
    }

    Ok(())
}

pub fn select_facts<'a>(facts: &'a [Fact], ids: &[&str]) -> Result<Vec<&'a Fact>, Notice> {
    if ids.is_empty() {
        return Err(Notice::new(Id::DossierInvalid).with("check", "no_fact_selected"));
    }
    validate_fact_ids(facts)?;
    let mut seen = HashSet::new();
    let mut selected = Vec::new();
    for id in ids {
        if !seen.insert(*id) {
            return Err(Notice::new(Id::DossierInvalid).with("check", "fact_selected_twice").with("fact", *id));
        }
        let fact =
            find_fact(facts, id).ok_or_else(|| Notice::new(Id::DossierInvalid).with("check", "fact_not_found").with("fact", *id))?;
        selected.push(fact);
    }
    Ok(selected)
}

pub fn merge_ranges(mut ranges: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
    ranges.sort_unstable();
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (start, end) in ranges {
        if let Some(last) = merged.last_mut() {
            if start <= last.1 {
                last.1 = last.1.max(end);
                continue;
            }
        }
        merged.push((start, end));
    }
    merged
}

pub fn context_ranges(
    facts: &[&Fact],
    sources: &[Source],
    radius: usize,
) -> Result<Vec<ContextRange>, Notice> {
    validate_source_ids(sources)?;
    let mut groups: Vec<(&Source, Vec<(usize, usize)>)> = Vec::new();
    for fact in facts {
        let source = find_source(sources, &fact.source_id)
            .ok_or_else(|| Notice::new(Id::DossierInvalid).with("check", "source_not_found").with("fact", fact.id.as_str()).with("source", fact.source_id.as_str()))?;
        validate_reference(fact, source)?;
        let range = (
            (fact.line - 1).saturating_sub(radius),
            fact.last_line().saturating_add(radius).min(source.lines.len()),
        );
        if let Some((_, ranges)) = groups
            .iter_mut()
            .find(|(candidate, _)| candidate.id == source.id)
        {
            ranges.push(range);
        } else {
            groups.push((source, vec![range]));
        }
    }

    let mut contexts = Vec::new();
    for (source, ranges) in groups {
        for (start, end) in merge_ranges(ranges) {
            contexts.push(ContextRange {
                source_id: source.id.clone(),
                start,
                end,
            });
        }
    }
    Ok(contexts)
}

/// The question and the selected evidence. No text for a model: the prompt is the agent's (RD-38, RD-82).
pub fn query_json(question: &str, selection: &str) -> Result<String, Notice> {
    if question.trim().is_empty() {
        return Err(Notice::new(Id::DossierInvalid).with("check", "question_empty"));
    }
    let evidence: serde_json::Value =
        serde_json::from_str(selection).map_err(|e| json_error(&e))?;
    let query = serde_json::json!({
        "question": question,
        "evidence": evidence
    });
    serde_json::to_string_pretty(&query).map_err(|e| json_error(&e))
}

/// Validate every source and fact, including items outside the requested selection.
/// The callback verifies external storage/captures; Ok(None) only means no capture report.
pub fn validate_dossier<F>(dossier_json: &str, mut check_source: F) -> Result<Evidence, Notice>
where
    F: FnMut(&Source) -> Result<Option<serde_json::Value>, Notice>,
{
    let evidence: Evidence = serde_json::from_str(dossier_json).map_err(|e| json_error(&e))?;
    validate_source_ids(&evidence.sources)?;
    validate_fact_ids(&evidence.facts)?;
    for source in &evidence.sources {
        nature::of(source)?;
        validate_execution_record(source)?;
        check_source(source)?;
    }
    for fact in &evidence.facts {
        let source = find_source(&evidence.sources, &fact.source_id)
            .ok_or_else(|| Notice::new(Id::DossierInvalid).with("check", "source_not_found").with("fact", fact.id.as_str()).with("source", fact.source_id.as_str()))?;
        validate_reference(fact, source)?;
    }
    Ok(evidence)
}

/// Prepare a query without HTTP. Use filesystem::SourceChecks for local file verification.
/// Callback verification applies to all sources once per operation, not just selected facts.
pub fn prepare_query<F>(
    dossier_json: &str,
    question: Option<&str>,
    fact_ids: &[&str],
    radius: usize,
    check_source: F,
) -> Result<PreparedQuery, Notice>
where
    F: FnMut(&Source) -> Result<Option<serde_json::Value>, Notice>,
{
    prepare_query_formatted(dossier_json, question, fact_ids, radius, LineFormat::Plain, check_source)
}

/// `prepare_query` choosing how context lines are exported.
pub fn prepare_query_formatted<F>(
    dossier_json: &str,
    question: Option<&str>,
    fact_ids: &[&str],
    radius: usize,
    format: LineFormat,
    mut check_source: F,
) -> Result<PreparedQuery, Notice>
where
    F: FnMut(&Source) -> Result<Option<serde_json::Value>, Notice>,
{
    let mut checks = std::collections::HashMap::new();
    let evidence = validate_dossier(dossier_json, |source| {
        let result = check_source(source)?;
        checks.insert(source.id.clone(), result);
        Ok(None)
    })?;
    let selected = select_facts(&evidence.facts, fact_ids)?;
    let selected_fact_ids = selected.iter().map(|fact| fact.id.clone()).collect();
    let selection_json = selections_json_formatted(
        &selected,
        &evidence.sources,
        radius,
        &evidence,
        format,
        |source| Ok(checks[&source.id].clone()),
    )?;
    let query_json = question
        .map(|text| query_json(text, &selection_json))
        .transpose()?;
    Ok(PreparedQuery {
        evidence,
        selected_fact_ids,
        selection_json,
        query_json,
        dossier_json: dossier_json.to_owned(),
        question: question.map(str::to_owned),
        radius,
    })
}

impl PreparedQuery {
    pub fn evidence(&self) -> &Evidence {
        &self.evidence
    }
    pub fn selected_fact_ids(&self) -> &[String] {
        &self.selected_fact_ids
    }
    pub fn selection_json(&self) -> &str {
        &self.selection_json
    }
    pub fn query_json(&self) -> Option<&str> {
        self.query_json.as_deref()
    }

    /// Writes the exact validated dossier/question/query. Path labels are provenance only.
    /// This preserves a past check; files are not rechecked at publication or a later send.
    pub fn write_bundle(
        &self,
        dir: &std::path::Path,
        dossier_path: &str,
        question_path: &str,
    ) -> Result<serde_json::Value, Notice> {
        let query = self
            .query_json
            .as_deref()
            .ok_or(Notice::new(Id::DossierInvalid).with("check", "bundle_without_question"))?;
        let facts: Vec<&str> = self.selected_fact_ids.iter().map(String::as_str).collect();
        bundle::write(
            dir,
            format!("{query}\n").as_bytes(),
            &bundle::Origin {
                dossier_path,
                dossier: &self.dossier_json,
                dossier_id: self.evidence.id.as_deref(),
                question_path,
                question: self.question.as_deref().expect("query requires question"),
                facts: &facts,
                context: self.radius,
            },
        )
    }
}

pub fn validate_execution_record(source: &Source) -> Result<(), Notice> {
    let Some(record) = &source.execution else {
        return Ok(());
    };
    if nature::of(source)? != Nature::ExecutionRecord {
        return Err(Notice::new(Id::DossierInvalid).with("check", "execution_not_a_record").with("source", source.id.as_str()));
    }
    let exit_code = record.exit_code.to_string();
    for (field, prefix, expected) in [
        ("command", "Comando: ", record.command.as_str()),
        ("started_at", "Início UTC: ", record.started_at.as_str()),
        ("finished_at", "Fim UTC: ", record.finished_at.as_str()),
        ("exit_code", "Código de término: ", exit_code.as_str()),
    ] {
        let mut values = source
            .lines
            .iter()
            .take_while(|line| !line.is_empty())
            .filter_map(|line| line.strip_prefix(prefix));
        let actual = values.next().ok_or_else(|| {
            Notice::new(Id::DossierInvalid).with("check", "execution_field_missing").with("source", source.id.as_str()).with("field", field)
        })?;
        if values.next().is_some() {
            return Err(Notice::new(Id::DossierInvalid).with("check", "execution_field_repeated").with("source", source.id.as_str()).with("field", field));
        }
        if actual != expected {
            return Err(Notice::new(Id::DossierInvalid).with("check", "execution_field_differs").with("source", source.id.as_str()).with("field", field));
        }
    }
    Ok(())
}

/// What a selection says of the whole dossier: its id, the client's text, the server's catalog
/// entries and seals, and the search's own limits.
pub fn whole_evidence(evidence: &Evidence) -> serde_json::Map<String, serde_json::Value> {
    use serde_json::json;
    let mut whole = serde_json::Map::new();
    whole.insert("evidence_id".into(), json!(evidence.id));
    whole.insert("evidence_unknowns".into(), json!(evidence.unknowns));
    if !evidence.notices.is_empty() {
        whole.insert("evidence_notices".into(), json!(evidence.notices));
    }
    if !evidence.search_limits.is_empty() {
        whole.insert("evidence_search_limits".into(), json!(evidence.search_limits));
    }
    // The dossier's declarations come whole, not picked by relevance (RD-63).
    let mut seals = vec![librarian_core::catalog::Seal::NoRelevanceSelection.as_str().to_owned()];
    seals.extend(evidence.seals.iter().filter(|s| !seals.contains(s)).cloned().collect::<Vec<_>>());
    whole.insert("evidence_seals".into(), json!(seals));
    whole
}

pub fn selection_with_capture(
    fact: &Fact,
    source: &Source,
    radius: usize,
    evidence: &Evidence,
    capture_validation: Option<serde_json::Value>,
) -> Result<String, Notice> {
    selection_formatted(fact, source, radius, evidence, capture_validation, LineFormat::Plain)
}

fn selection_formatted(
    fact: &Fact,
    source: &Source,
    radius: usize,
    evidence: &Evidence,
    capture_validation: Option<serde_json::Value>,
    format: LineFormat,
) -> Result<String, Notice> {
    validate_reference(fact, source)?;
    validate_execution_record(source)?;
    let nature = nature::of(source)?;
    let index = fact.line - 1;
    let start = index.saturating_sub(radius);
    let end = fact.last_line().saturating_add(radius).min(source.lines.len());
    let mut selection = serde_json::Value::Object(whole_evidence(evidence));
    selection["fact_id"] = serde_json::json!(fact.id);
    if let Some(statement) = &fact.statement {
        selection["statement"] = serde_json::json!(statement);
    }
    if let Some(authorship) = &fact.authorship {
        selection["authorship"] = serde_json::json!(authorship);
    }
    if !fact.seals.is_empty() {
        selection["seals"] = serde_json::json!(fact.seals);
    }
    selection["source"] = serde_json::json!({
        "id": source.id,
        "kind": source.kind,
        "executed": source.executed,
        "git_commit": source.git_commit,
        "path": source.path,
        "sha256": source.sha256,
        "line": fact.line,
        "excerpt": source.lines[index],
        "context": {
            "requested_radius": radius,
            "start_line": start + 1,
            "end_line": end,
            "lines": context_lines(source, start, end, format)
        }
    });
    if let Some(content) = &source.content {
        selection["source"]["content"] = serde_json::json!(content);
    }
    if let Some(end_line) = fact.end_line {
        // Range facts: excerpt is the first line; context covers the whole range.
        selection["source"]["end_line"] = serde_json::json!(end_line);
    }
    if nature == Nature::ExecutionRecord {
        selection["source"]["execution"] =
            serde_json::to_value(&source.execution).map_err(|e| json_error(&e))?;
        if source.execution.is_some() {
            selection["source"]
                .as_object_mut()
                .unwrap()
                .remove("executed");
        }
        selection["source"]["execution_validation"] = if source.execution.is_some() {
            serde_json::json!({"status":"matches_report_header","compared_fields":["command","started_at","finished_at","exit_code"],"basis":"source.lines: the header before the first empty line; exact text comparison."})
        } else {
            serde_json::json!({"status":"no_execution_record","compared_fields":[]})
        };
        // The capture of a run is frozen (RD-64): its scope stays as it was written.
        selection["source"]["execution_scope"] = serde_json::json!("execution_validation descreve apenas a conferência da transcrição em source.lines, não a autenticação do relatório. O ID é atribuído ao catalogar e não é conferido no cabeçalho. O código de término é do comando registrado, não do validador atual; sua coerência com a saída dos testes não foi verificada. Não houve reexecução nem validação semântica de horários ou comando. Sem execution, nenhuma transcrição foi conferida.");
    }
    if nature == Nature::Code {
        selection["source"]
            .as_object_mut()
            .unwrap()
            .remove("executed");
        selection["source"]["seals"] = serde_json::json!([librarian_core::catalog::Seal::SourceDescribesCodeNotExecution.as_str()]);
    }
    if let Some(validation) = capture_validation {
        let obj = selection["source"].as_object_mut().unwrap();
        obj.remove("executed");
        obj.remove("execution");
        obj.remove("execution_validation");
        obj.remove("execution_scope");
        obj.remove("seals");
        obj.insert("capture_validation".into(), validation);
    }
    serde_json::to_string_pretty(&selection).map_err(|e| json_error(&e))
}

pub fn selections_json_with_capture<F>(
    facts: &[&Fact],
    sources: &[Source],
    radius: usize,
    evidence: &Evidence,
    capture_validation: F,
) -> Result<String, Notice>
where
    F: FnMut(&Source) -> Result<Option<serde_json::Value>, Notice>,
{
    selections_json_formatted(facts, sources, radius, evidence, LineFormat::Plain, capture_validation)
}

fn selections_json_formatted<F>(
    facts: &[&Fact],
    sources: &[Source],
    radius: usize,
    evidence: &Evidence,
    format: LineFormat,
    mut capture_validation: F,
) -> Result<String, Notice>
where
    F: FnMut(&Source) -> Result<Option<serde_json::Value>, Notice>,
{
    if facts.is_empty() {
        return Err(Notice::new(Id::DossierInvalid).with("check", "no_fact_selected"));
    }
    validate_source_ids(sources)?;
    let mut seen = HashSet::new();
    let mut selections = Vec::new();
    for fact in facts {
        if !seen.insert(fact.id.as_str()) {
            return Err(Notice::new(Id::DossierInvalid).with("check", "fact_selected_twice").with("fact", fact.id.as_str()));
        }
        let source = find_source(sources, &fact.source_id)
            .ok_or_else(|| Notice::new(Id::DossierInvalid).with("check", "source_not_found").with("fact", fact.id.as_str()).with("source", fact.source_id.as_str()))?;
        let validation = capture_validation(source)?;
        let json = selection_formatted(fact, source, radius, evidence, validation, format)?;
        if facts.len() == 1 {
            return Ok(json);
        }
        selections.push(
            serde_json::from_str::<serde_json::Value>(&json).map_err(|e| json_error(&e))?,
        );
    }

    let ranges = context_ranges(facts, sources, radius)?;
    let mut contexts = Vec::new();
    for range in ranges {
        let context_id = format!("CTX_{}", contexts.len() + 1);
        for (fact, selection) in facts.iter().zip(&mut selections) {
            if fact.source_id == range.source_id
                && (range.start..range.end).contains(&(fact.line - 1))
            {
                let context = selection["source"]["context"].as_object_mut().unwrap();
                context.remove("lines");
                context.insert("context_id".into(), serde_json::json!(context_id));
            }
        }
        let source = find_source(sources, &range.source_id).expect("source already checked");
        contexts.push(serde_json::json!({
            "id": context_id,
            "source_id": range.source_id,
            "start_line": range.start + 1,
            "end_line": range.end,
            "lines": context_lines(source, range.start, range.end, format)
        }));
    }
    serde_json::to_string_pretty(&serde_json::json!({
        "selections": selections,
        "contexts": contexts
    })).map_err(|e| json_error(&e))
}

/// A JSON value that could not be read or written: the dossier, a selection or a query.
pub(crate) fn json_error(error: &serde_json::Error) -> Notice {
    Notice::new(Id::DossierInvalid).with("check", "json").with("cause", error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepare_query_validates_dossier_and_preserves_selection() {
        let dossier = r#"{
            "id": "D1",
            "unknowns": ["execution provenance"],
            "sources": [{"id": "S1", "kind": "text", "lines": ["first", "second"]}],
            "facts": [{"id": "F1", "statement": "second line", "source_id": "S1", "line": 2}]
        }"#;

        let prepared =
            prepare_query(dossier, Some("Explain F1."), &["F1"], 1, |_| Ok(None)).unwrap();

        assert_eq!(prepared.evidence.id.as_deref(), Some("D1"));
        assert_eq!(prepared.selected_fact_ids, vec!["F1"]);
        assert!(prepared.selection_json.contains("second line"));
        assert!(prepared.query_json.unwrap().contains("Explain F1."));
    }

    #[test]
    fn numbered_lines_carry_file_lines_and_change_nothing_else() {
        let dossier = r#"{
            "sources": [{"id": "S1", "kind": "text", "lines": ["a", "b", "c", "d", "e", "f"]}],
            "facts": [
                {"id": "F1", "statement": "c", "source_id": "S1", "line": 3},
                {"id": "F2", "statement": "e", "source_id": "S1", "line": 5}
            ]
        }"#;
        let selection = |ids: &[&str], format| -> serde_json::Value {
            let prepared =
                prepare_query_formatted(dossier, None, ids, 1, format, |_| Ok(None))
                    .unwrap();
            serde_json::from_str(prepared.selection_json()).unwrap()
        };
        let numbered = |lines: &serde_json::Value| -> Vec<(u64, String)> {
            let lines = lines.as_array().unwrap().iter();
            lines
                .map(|l| (l["number"].as_u64().unwrap(), l["text"].as_str().unwrap().into()))
                .collect()
        };
        let pairs = |start: u64, texts: &[&str]| -> Vec<(u64, String)> {
            (start..).zip(texts.iter().map(|t| t.to_string())).collect()
        };

        // Single selection: lines inline, starting at the window's first file line.
        let mut single = selection(&["F1"], LineFormat::Numbered);
        let context = single["source"]["context"].as_object_mut().unwrap();
        assert_eq!(numbered(&context["lines"]), pairs(2, &["b", "c", "d"]));
        context.insert("lines".into(), serde_json::json!(["b", "c", "d"]));
        assert_eq!(single, selection(&["F1"], LineFormat::Plain));

        // Merged context block: numbering lives with the lines, not in the selections.
        let mut multi = selection(&["F2", "F1"], LineFormat::Numbered);
        let block = multi["contexts"][0].as_object_mut().unwrap();
        assert_eq!(numbered(&block["lines"]), pairs(2, &["b", "c", "d", "e", "f"]));
        block.insert("lines".into(), serde_json::json!(["b", "c", "d", "e", "f"]));
        assert_eq!(multi, selection(&["F2", "F1"], LineFormat::Plain));
    }

    #[test]
    fn graph_fact_accepts_librarian_core_fact() {
        let core_fact = librarian_core::LibrarianFact::new("F-1", "a generic fact", "source-1", 4);
        let graph_fact: Fact = core_fact.into();

        assert_eq!(graph_fact.id, "F-1");
        assert_eq!(graph_fact.source_id, "source-1");
        assert_eq!(graph_fact.line, 4);
    }
}

pub fn validate_review(review: &Review, facts: &[Fact], sources: &[Source]) -> Result<(), Notice> {
    validate_fact_ids(facts)?;
    validate_source_ids(sources)?;

    let fact = match facts.iter().find(|fact| fact.id == review.fact_id) {
        Some(fact) => fact,
        None => {
            return Err(Notice::new(Id::DossierInvalid).with("check", "review_fact_not_found").with("review", review.id.as_str()).with("fact", review.fact_id.as_str()))
        }
    };

    if fact.statement.as_deref() != Some(review.original_statement.as_str()) {
        return Err(Notice::new(Id::DossierInvalid).with("check", "review_statement_differs").with("review", review.id.as_str()).with("fact", fact.id.as_str()));
    }
    if review.source.id != fact.source_id || review.source.line != fact.line {
        return Err(Notice::new(Id::DossierInvalid).with("check", "review_reference_differs").with("review", review.id.as_str()).with("fact", fact.id.as_str()));
    }

    let source = match find_source(sources, &fact.source_id) {
        Some(source) => source,
        None => {
            return Err(Notice::new(Id::DossierInvalid).with("check", "source_not_found").with("review", review.id.as_str()).with("source", fact.source_id.as_str()))
        }
    };
    validate_reference(fact, source)?;

    if review.source.excerpt != source.lines[fact.line - 1] {
        return Err(Notice::new(Id::DossierInvalid).with("check", "review_excerpt_differs").with("review", review.id.as_str()));
    }
    Ok(())
}
