//! Mechanical checks only: a valid citation does not establish entailment.
use librarian_core::catalog::{Id, Notice};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
mod edits;
mod location;
mod patch;
mod resolve;
mod text;
pub mod compare;
pub use edits::{diff as edits_diff, Edit};
pub use location::{Location, Symbol};
pub use resolve::{resolve, Resolution};

/// The answer's permissions, by the form and names of contract v0's `answer_permissions`
/// (`docs/plano/contrato/delivery-v0.schema.json`): what the answer may do, never text for a model.
#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct AnswerPermissions {
    pub inference: bool,
    pub hypothesis: bool,
    pub edits: bool,
}

/// The answer's schema, cited by its identifier; the file is the contract's (RD-38, RD-82).
pub const ANSWER_SCHEMA: &str = "librarian/answer/v0";

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub id: String,
    pub path: String,
    pub start_line: usize,
    pub end_line: usize,
    pub excerpt: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub symbols: Vec<Symbol>,
    /// The excerpt's last line is the file's last line, with no line break after it: a diff
    /// that reaches it says so (`\ No newline at end of file`), or it does not apply.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ends_file: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Context {
    pub schema_version: u32,
    pub answer_permissions: AnswerPermissions,
    pub evidence: Vec<Evidence>,
    #[serde(default)]
    pub require_location: bool,
    /// The server's gaps and cuts of the evidence, as catalog entries (RD-54, RD-60); shown, never checked.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notices: Vec<serde_json::Value>,
    /// Seals of the whole evidence, by their contract names (RD-58).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seals: Vec<String>,
    /// The limits the search wrote, as it wrote them (frozen, RD-27, RD-92).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub search_limits: Vec<String>,
    /// What the client declared about the evidence, as text it wrote.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unknowns: Vec<String>,
    /// Line numbers and backticked code in `text` must be covered by the claim's citations.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub strict_text: bool,
    /// A location's operation must not start at the declaration line (the whole symbol),
    /// except for one-line symbols.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub precise_location: bool,
    /// Facts of the acervo about this evidence, carried by a chain step. Shown as prior
    /// knowledge, never citable: claims still cite the evidence lines.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reviewed_facts: Vec<ReviewedFact>,
    /// A HYPOTHESIS may carry a unified diff over the evidence, checked line by line.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub allow_patch: bool,
    /// The query carries each excerpt once, in `evidence.line_map`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub compact_items: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewedFact {
    pub id: String,
    pub statement: String,
    /// Seals of the fact (`FACTS_APPROVED_BY_AGENT`); none says who reviewed it (RD-65).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seals: Vec<String>,
    pub path: String,
    pub start_line: usize,
    pub end_line: usize,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Citation {
    pub evidence_id: String,
    pub path: String,
    pub start_line: usize,
    pub end_line: usize,
    /// Exact complete cited lines, joined with LF (source CRLF is normalized here only).
    pub quote: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Kind {
    Fact,
    Inference,
    Hypothesis,
    Lacuna,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Claim {
    pub id: String,
    pub kind: Kind,
    pub text: String,
    pub citations: Vec<Citation>,
    pub premises: Vec<String>,
    pub verification_plan: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Location>,
    /// Unified diff of the change a HYPOTHESIS proposes (`allow_patch`); checked, never applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patch: Option<String>,
    /// Line edits of the change a HYPOTHESIS proposes (`allow_edits`); checked, never applied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edits: Option<Vec<Edit>>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Response {
    pub schema_version: u32,
    pub claims: Vec<Claim>,
}

#[derive(Debug, Serialize)]
pub struct Issue {
    pub claim_id: Option<String>,
    /// A refusal of the catalog (RD-54, RD-60).
    pub code: String,
    /// For `PERMISSION_NOT_GRANTED`: `{ permission }` (RD-104).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

impl Issue {
    /// The catalog's refusal for a check's code; the four permission codes are one, with the
    /// permission in the details.
    pub fn new(claim_id: Option<String>, code: &str) -> Self {
        let permission = match code {
            "inference_not_allowed" => Some("inference"),
            "hypothesis_not_allowed" => Some("hypothesis"),
            "edits_not_allowed" => Some("edits"),
            "patch_not_allowed" => Some("patch"),
            _ => None,
        };
        match permission {
            Some(permission) => Issue { claim_id, code: Id::PermissionNotGranted.as_str().into(), details: Some(serde_json::json!({ "permission": permission })) },
            None => Issue { claim_id, code: code.to_ascii_uppercase(), details: None },
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub schema_version: u32,
    pub mechanical_status: &'static str,
    pub semantic_status: &'static str,
    pub accepted: bool,
    pub issues: Vec<Issue>,
}

impl Context {
    pub fn validate(&self) -> Result<(), Notice> {
        if self.schema_version != 1 || self.evidence.is_empty() {
            return Err(Notice::new(Id::ClaimsContextInvalid).with("check", "schema_version_or_no_evidence"));
        }
        let mut ids = HashSet::new();
        for e in &self.evidence {
            if e.id.trim().is_empty()
                || e.path.trim().is_empty()
                || !ids.insert(&e.id)
                || e.start_line == 0
                || e.end_line < e.start_line
                || e.end_line - e.start_line != e.excerpt.lines().count().saturating_sub(1)
                || e.excerpt.is_empty()
            {
                return Err(Notice::new(Id::ClaimsContextInvalid).with("check", "evidence_identity_or_interval").with("evidence", e.id.as_str()));
            }
            location::validate_symbols(e)?;
        }
        let mut fact_ids = HashSet::new();
        for f in &self.reviewed_facts {
            if f.id.trim().is_empty() || f.statement.trim().is_empty() || !fact_ids.insert(&f.id) || f.start_line == 0 || f.end_line < f.start_line {
                return Err(Notice::new(Id::ClaimsContextInvalid).with("check", "reviewed_fact").with("fact", f.id.as_str()));
            }
        }
        Ok(())
    }
}

/// The permissions are chosen by the caller before generation. This does not classify intent,
/// recheck source files, or authenticate supplied excerpts.
pub fn query(context: &Context, question: &str) -> Result<String, Notice> {
    context.validate()?;
    if question.trim().is_empty() {
        return Err(Notice::new(Id::ClaimsContextInvalid).with("check", "question_empty"));
    }
    let line_map: Vec<_> = context
        .evidence
        .iter()
        .map(|e| {
            serde_json::json!({
                "evidence_id": e.id,
                "lines": e.excerpt.lines().enumerate().map(|(offset, text)| {
                    serde_json::json!({"number": e.start_line + offset, "text": text})
                }).collect::<Vec<_>>()
            })
        })
        .collect();
    let mut items = serde_json::to_value(&context.evidence).map_err(|e| Notice::new(Id::InternalError).with("check", "query_serialization").with("cause", e.to_string()))?;
    if context.compact_items {
        for item in items.as_array_mut().into_iter().flatten() {
            item.as_object_mut().map(|o| o.remove("excerpt"));
        }
    }
    let mut query = serde_json::json!({
        "question": question,
        "evidence": {"items": items, "line_map": line_map},
        "answer_permissions": context.answer_permissions,
        "require_location": context.require_location,
        "answer_schema": ANSWER_SCHEMA,
    });
    // Optional parts are added only when present.
    let evidence = &mut query["evidence"];
    if !context.notices.is_empty() {
        evidence["notices"] = serde_json::json!(context.notices);
    }
    if !context.seals.is_empty() {
        evidence["seals"] = serde_json::json!(context.seals);
    }
    if !context.search_limits.is_empty() {
        evidence["search_limits"] = serde_json::json!(context.search_limits);
    }
    if !context.unknowns.is_empty() {
        evidence["unknowns"] = serde_json::json!(context.unknowns);
    }
    if !context.reviewed_facts.is_empty() {
        evidence["reviewed_facts"] = serde_json::json!(context.reviewed_facts);
    }
    if context.precise_location {
        query["precise_location"] = serde_json::json!(true);
    }
    if context.strict_text {
        query["strict_text"] = serde_json::json!(true);
    }
    if context.allow_patch {
        query["allow_patch"] = serde_json::json!(true);
    }
    serde_json::to_string_pretty(&query).map_err(|e| Notice::new(Id::InternalError).with("check", "query_serialization").with("cause", e.to_string()))
}

/// The body of a response that is exactly one Markdown code fence, with nothing outside it.
/// `check` itself stays strict; a caller that accepts fences must record that it did.
pub fn extract_fenced(response: &str) -> Option<&str> {
    let rest = response.trim().strip_prefix("```")?;
    let (info, body) = rest.split_once('\n')?;
    let body = body.strip_suffix("```")?;
    let plain_info = info.trim().is_empty() || info.trim().eq_ignore_ascii_case("json");
    (plain_info && !body.contains("```")).then_some(body)
}

pub fn check(context: &Context, response: &str) -> Result<Report, Notice> {
    context.validate()?;
    let mut report = Report {
        schema_version: 1,
        mechanical_status: "passed",
        semantic_status: "pending",
        accepted: false,
        issues: vec![],
    };
    let parsed: Response = match serde_json::from_str(response) {
        Ok(value) => value,
        Err(_) => {
            report.mechanical_status = "rejected";
            report.issues.push(Issue::new(None, "invalid_response_schema"));
            return Ok(report);
        }
    };
    if parsed.schema_version != 1 || parsed.claims.is_empty() {
        report.issues.push(Issue::new(None, "invalid_version_or_empty_claims"));
    }
    let mut ids = HashSet::new();
    for claim in &parsed.claims {
        let mut fail = |code: &str| {
            report.issues.push(Issue::new(Some(claim.id.clone()), code))
        };
        if claim.id.trim().is_empty() || claim.text.trim().is_empty() || !ids.insert(&claim.id) {
            fail("invalid_or_duplicate_claim");
        }
        match claim.kind {
            Kind::Inference => {
                if !context.answer_permissions.inference {
                    fail("inference_not_allowed");
                }
                if claim.premises.is_empty() || claim.premises.iter().any(|s| s.trim().is_empty()) {
                    fail("missing_premises");
                }
            }
            Kind::Hypothesis => {
                if !context.answer_permissions.hypothesis {
                    fail("hypothesis_not_allowed");
                }
                if !claim
                    .verification_plan
                    .as_ref()
                    .is_some_and(|s| !s.trim().is_empty())
                {
                    fail("missing_verification_plan");
                }
            }
            _ => {}
        }
        if !matches!(claim.kind, Kind::Inference) && !claim.premises.is_empty() {
            fail("unexpected_premises");
        }
        if !matches!(claim.kind, Kind::Hypothesis) && claim.verification_plan.is_some() {
            fail("unexpected_verification_plan");
        }
        if !matches!(claim.kind, Kind::Lacuna) && claim.citations.is_empty() {
            fail("missing_citation");
        }
        for code in location::check(context, claim) {
            fail(code);
        }
        for code in patch::check(context, claim) {
            fail(code);
        }
        for code in edits::check(context, claim) {
            fail(code);
        }
        if context.strict_text {
            for code in text::check(context, claim) {
                fail(code);
            }
        }
        for c in &claim.citations {
            let Some(e) = context.evidence.iter().find(|e| e.id == c.evidence_id) else {
                fail("unknown_evidence");
                continue;
            };
            if c.path != e.path {
                fail("wrong_path");
            }
            if c.start_line < e.start_line || c.end_line > e.end_line || c.end_line < c.start_line {
                fail("citation_out_of_range");
                continue;
            }
            let expected = e
                .excerpt
                .lines()
                .skip(c.start_line - e.start_line)
                .take(c.end_line - c.start_line + 1)
                .collect::<Vec<_>>()
                .join("\n");
            if c.quote != expected {
                fail("quote_mismatch");
            }
        }
    }
    if !report.issues.is_empty() {
        report.mechanical_status = "rejected";
    }
    Ok(report)
}
