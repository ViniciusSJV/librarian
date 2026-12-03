//! L4: gates from a checked claim to a reviewed fact. A FACT item is promoted only when its
//! answer passes the mechanical check again, the send is linked to the question's bundle and
//! that bundle still verifies, and a person approves it with a note. Promoted facts form the
//! project's collection (`facts.jsonl`, append-only), rechecked by text against any run's
//! edition. Only chain steps read them: current facts about the targets go to
//! `evidence.reviewed_facts`; an ordinary question does not.
//! Layout: sends/<NN>/reviews.jsonl (each decision), projects/<key>/facts.jsonl (promotions,
//! revocations and the marks of the facts an agent approved, RD-65).
//!
//! Who approved a fact is not something the route can tell (MAP-O126): a fact says it only when its
//! acervo marks it, and then it carries the seal `FACTS_APPROVED_BY_AGENT`. The others carry no seal
//! of review (D8 of step 5a) until a fact has the field of who reviewed it.
use crate::store::{safe_id, stamp, Store, Verified};
use librarian_core::catalog::{Id, Notice, Seal};
use librarian_ingest::{hash, prepare, Catalog, Result};
use librarian_llm_engine::claims::{self, Claim, Context, Kind, Resolution};
use serde_json::{json, Value};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
};

const FACTS: &str = "facts.jsonl";
const REVIEWS: &str = "reviews.jsonl";
/// The event that marks a promoted fact as approved by an agent (RD-65), appended, never rewritten.
pub const APPROVED_BY_AGENT: &str = "approved_by_agent";

impl Store {
    /// Records one person's decision on one claim of a send. `approved` passes every gate and
    /// promotes the claim; `rejected` only records the decision and revokes an earlier promotion.
    pub fn review(&self, key: &str, run: &str, turn: &str, send: &str, claim_id: &str, approved: bool, note: &str) -> Result<Value> {
        let send_dir = self.turn_dir(key, run, turn)?.join("sends").join(safe_id(send)?);
        let note = note.trim();
        // The verified context resolves the claim as the check read it; a rejection does not
        // need the question to verify, and then records the claim as the model wrote it.
        let verified = self.verify_for_send(key, run, turn);
        let context = verified.as_ref().ok().and_then(|v| v.context());
        let (claim, response_sha256, resolutions) = preserved_claim(&send_dir, claim_id, context)?;
        let claim_sha256 = hash(&serde_json::to_vec(&claim)?);
        let active = self.active_fact(key, |f| f["run"] == run && f["turn"] == turn && f["send"] == send && f["claim_id"] == claim_id)?;
        let mut review = json!({ "format_version": 1, "claim_id": claim_id, "claim_sha256": claim_sha256,
            "decision": if approved { "approved" } else { "rejected" }, "note": note, "reviewed": stamp() });
        if approved {
            if let Some(fact) = &active {
                return Err(Notice::new(Id::FactAlreadyPromoted).with("claim_id", claim_id).with("fact_id", fact["id"].clone()).into());
            }
            if note.is_empty() {
                return Err(Notice::new(Id::ReviewNoteMissing).into());
            }
            // Step 1 (RD-43): gate 3 (the Ruler ran the change) left with the Ruler. A change fact will
            // rest on the experiments agent's execution record; until step 8, none is approved.
            if matches!(claim.kind, Kind::Hypothesis) {
                return Err(Notice::new(Id::ChangeFactNotAccepted).into());
            }
            let link = gates(verified, &send_dir, &claim)?;
            let id = format!("F{}", self.facts_log(key)?.iter().filter(|e| e["event"] == "promoted").count() + 1);
            let location = claim.location.as_ref().ok_or(Notice::new(Id::FactWithoutLocation).with("level", "mechanical"))?;
            let mut fact = json!({
                "format_version": 1, "event": "promoted", "id": id, "kind": "FACT",
                "statement": claim.text,
                "path": location.path, "symbol_name": location.symbol_name, "declaration_line": location.declaration_line,
                "line": location.operation_start_line, "end_line": location.operation_end_line,
                "citations": claim.citations.iter().map(|c| json!({ "path": c.path, "start_line": c.start_line,
                    "end_line": c.end_line, "quote": c.quote })).collect::<Vec<_>>(),
                "edition": link["dossier_origin"], "run": run, "turn": turn, "send": send, "claim_id": claim_id,
                "claim_sha256": claim_sha256, "response_sha256": response_sha256, "link": link,
                "note": note, "reviewed": review["reviewed"],
                "gates": ["mechanical_passed", "link_verified", "human_review"],
            });
            if !resolutions.is_empty() {
                fact["resolutions"] = json!(resolutions);
            }
            review["fact_id"] = json!(id);
            append(&send_dir.join(REVIEWS), &review)?;
            append(&self.project_dir(key)?.join(FACTS), &fact)?;
        } else {
            append(&send_dir.join(REVIEWS), &review)?;
            if let Some(fact) = active {
                review["revoked"] = fact["id"].clone();
                append(&self.project_dir(key)?.join(FACTS), &json!({ "format_version": 1, "event": "revoked",
                    "id": fact["id"], "note": note, "reviewed": review["reviewed"] }))?;
            }
        }
        Ok(review)
    }


    /// The collection: each promotion with its current state, rechecked by text against the
    /// edition of `run`. Revoked facts stay listed as revoked.
    pub fn facts(&self, key: &str, run: &str) -> Result<Value> {
        let catalog = Catalog::load(&self.edition(key, run)?)?;
        let log = self.facts_log(key)?;
        let facts: Vec<Value> = log
            .iter()
            .filter(|e| e["event"] == "promoted")
            .map(|fact| {
                let mut fact = fact.clone();
                let revoked = log.iter().rev().find(|e| e["event"] == "revoked" && e["id"] == fact["id"]);
                let (status, reason) = match revoked {
                    Some(r) => ("revoked", Some(json!({ "check": "revoked", "at": r["reviewed"], "note": r["note"] }))),
                    // A change is applied when every line it adds is in the edition's file; until then it is
                    // proposed while the code it cites is unchanged.
                    None if fact["kind"] == "CHANGE" => match (applied(&catalog, fact["diff"].as_str().unwrap_or_default()), recheck(&catalog, &fact["citations"])) {
                        (true, _) => ("applied", None),
                        (false, Ok(())) => ("proposed", None),
                        (false, Err(reason)) => ("stale", Some(reason)),
                    },
                    None => match recheck(&catalog, &fact["citations"]) {
                        Ok(()) => ("current", None),
                        Err(reason) => ("stale", Some(reason)),
                    },
                };
                fact["status"] = json!(status);
                fact["status_reason"] = json!(reason);
                // What a line written before step 5a says of its review is not what the route knows:
                // the seal comes from the mark, and the text stays only in the acervo's bytes.
                if let Some(fields) = fact.as_object_mut() {
                    fields.remove("authorship");
                }
                let seals = seals_of(&log, &fact["id"]);
                if !seals.is_empty() {
                    fact["seals"] = json!(seals);
                }
                fact
            })
            .collect();
        let origin = format!("edition:{}", hash(&serde_json::to_vec(catalog.manifest())?));
        Ok(json!({ "run": run, "edition": origin, "facts": facts }))
    }

    /// Decisions on the claims of one send, last one per claim.
    pub fn reviews(send_dir: &Path) -> Value {
        let mut latest = serde_json::Map::new();
        for review in read_jsonl(&send_dir.join(REVIEWS)).unwrap_or_default() {
            if let Some(id) = review["claim_id"].as_str() {
                latest.insert(id.to_owned(), review);
            }
        }
        Value::Object(latest)
    }

    /// Each promotion in the acervo, by its fact id, with the exact bytes of its line (no line end).
    /// A missing acervo has none.
    pub(crate) fn promotion_lines(&self, key: &str) -> Result<Vec<(String, Vec<u8>)>> {
        let Ok(bytes) = fs::read(self.project_dir(key)?.join(FACTS)) else { return Ok(vec![]) };
        Ok(bytes
            .split(|b| *b == b'\n')
            .filter(|line| !line.is_empty())
            .filter_map(|line| {
                let event: Value = serde_json::from_slice(line).ok()?;
                (event["event"] == "promoted").then(|| Some((event["id"].as_str()?.to_owned(), line.to_vec()))).flatten()
            })
            .collect())
    }

    fn facts_log(&self, key: &str) -> Result<Vec<Value>> {
        read_jsonl(&self.project_dir(key)?.join(FACTS))
    }

    fn active_fact(&self, key: &str, matches: impl Fn(&Value) -> bool) -> Result<Option<Value>> {
        let log = self.facts_log(key)?;
        Ok(log.iter().filter(|e| e["event"] == "promoted" && matches(e)).last().cloned()
            .filter(|f| !log.iter().any(|e| e["event"] == "revoked" && e["id"] == f["id"])))
    }
}

/// The seals of one fact, by the marks of the acervo: `FACTS_APPROVED_BY_AGENT` when a mark names it.
/// A mark repeated gives one seal; a mark of an id never promoted names no fact, and none is made.
fn seals_of(log: &[Value], id: &Value) -> Vec<&'static str> {
    let marked = log.iter().any(|e| e["event"] == APPROVED_BY_AGENT && e["id"] == *id);
    if marked { vec![Seal::FactsApprovedByAgent.as_str()] } else { vec![] }
}

/// The send_link and mechanical checks (gates 1 and 2 before RD-39), recomputed now instead of trusting the stored records: the question still
/// verifies, the send was linked to that same query, the preserved query has the linked
/// hash, and the preserved answer, resolved as the check reads it, passes the mechanical check
/// against the verified context.
fn gates(verified: Result<Verified>, send_dir: &Path, claim: &Claim) -> Result<Value> {
    // A FACT, or a HYPOTHESIS that carries a change (refused before this since step 1, RD-43).
    if !matches!(claim.kind, Kind::Fact | Kind::Hypothesis) {
        return Err(Notice::new(Id::KindNotPromotable).with("kind", serde_json::to_value(&claim.kind).unwrap_or_default()).into());
    }
    let summary: Value = serde_json::from_slice(&fs::read(send_dir.join("send.json"))?)?;
    let link = summary["link"].clone();
    if !link.is_object() {
        return Err(Notice::new(Id::SendLinkMismatch).with("level", "send_link").with("check", "send_without_link").into());
    }
    let verified = verified.map_err(|e| Notice::new(Id::SendLinkMismatch).with("level", "send_link").with("check", "question_does_not_check").caused_by(e.as_ref()))?;
    if verified.link()["query_sha256"] != link["query_sha256"] {
        return Err(Notice::new(Id::QueryMismatch).with("level", "send_link").with("part", "question_query").into());
    }
    // The package checked now is the one the send was linked to (none, for an older question).
    if verified.link()["evidence_sha256"] != link["evidence_sha256"] {
        return Err(Notice::new(Id::SendLinkMismatch).with("level", "send_link").with("check", "package_not_linked").into());
    }
    let sent = ["query.json", "attempt/query.json"].iter().map(|f| send_dir.join(f)).find(|p| p.is_file())
        .ok_or(Notice::new(Id::SendLinkMismatch).with("level", "send_link").with("check", "sent_query_not_preserved"))?;
    if link["query_sha256"].as_str() != Some(hash(&fs::read(sent)?).as_str()) {
        return Err(Notice::new(Id::QueryMismatch).with("level", "send_link").with("part", "preserved_query").into());
    }
    let context = verified.into_context().ok_or(Notice::new(Id::MechanicalCheckFailed).with("level", "mechanical").with("check", "question_not_in_claims"))?;
    let text = fs::read_to_string(response_path(send_dir)?)?;
    let report = claims::check(&context, &crate::claims::resolved(&context, &text).0)?;
    if report.mechanical_status != "passed" {
        return Err(Notice::new(Id::MechanicalCheckFailed).with("level", "mechanical").with("check", "answer_refused").into());
    }
    Ok(link)
}

/// The claim of the preserved answer, resolved with `context` when there is one, with the
/// resolutions that touched it; and that answer's hash, which must be the one the stored check
/// recorded.
fn preserved_claim(send_dir: &Path, claim_id: &str, context: Option<&Context>) -> Result<(Claim, String, Vec<Resolution>)> {
    let text = fs::read_to_string(response_path(send_dir)?)?;
    let response_sha256 = hash(text.as_bytes());
    let check: Value = serde_json::from_slice(&fs::read(send_dir.join("check.json")).map_err(|_| Notice::new(Id::ClaimsCheckMissing))?)?;
    if check["response_sha256"].as_str() != Some(response_sha256.as_str()) {
        return Err(Notice::new(Id::ResponseMismatch).into());
    }
    let (body, resolutions) = match context {
        Some(context) => {
            let (body, resolutions, _) = crate::claims::resolved(context, &text);
            (body, resolutions)
        }
        None => (claims::extract_fenced(&text).unwrap_or(&text).to_owned(), vec![]),
    };
    let parsed: claims::Response = serde_json::from_str(&body).map_err(|_| Notice::new(Id::ResponseUnreadable))?;
    let claim = parsed.claims.into_iter().find(|c| c.id == claim_id).ok_or_else(|| Notice::new(Id::ClaimNotFound).with("claim_id", claim_id))?;
    Ok((claim, response_sha256, resolutions.into_iter().filter(|r| r.claim_id == claim_id).collect()))
}

fn response_path(send_dir: &Path) -> Result<std::path::PathBuf> {
    Ok(["response.txt", "attempt/response.txt"].iter().map(|f| send_dir.join(f)).find(|p| p.is_file())
        .ok_or(Notice::new(Id::ResponseNotPreserved))?)
}

/// Every cited quote is still the text of the same lines of the same file. Nothing is moved
/// or searched for: a line that shifted makes the fact stale.
fn recheck(catalog: &Catalog, citations: &Value) -> std::result::Result<(), Value> {
    for citation in citations.as_array().into_iter().flatten() {
        let line = |name: &str| citation[name].as_u64().unwrap_or(0) as usize;
        prepare::check_quote(catalog, citation["path"].as_str().unwrap_or_default(), line("start_line"), line("end_line"),
            citation["quote"].as_str().unwrap_or_default())?;
    }
    Ok(())
}

/// Paths a unified diff writes, from its `+++ b/` headers.
fn applied(catalog: &Catalog, diff: &str) -> bool {
    let mut file: Option<Vec<String>> = None;
    let mut any = false;
    for line in diff.lines() {
        if let Some(path) = line.strip_prefix("+++ b/") {
            file = catalog.source_bytes(path.trim()).map(|b| String::from_utf8_lossy(b).lines().map(|l| l.trim_end().to_owned()).collect());
        } else if let Some(added) = line.strip_prefix('+').filter(|_| !line.starts_with("+++")) {
            if added.trim().is_empty() {
                continue;
            }
            any = true;
            if !file.as_ref().is_some_and(|f| f.iter().any(|l| l == added.trim_end())) {
                return false;
            }
        }
    }
    any
}

fn read_jsonl(path: &Path) -> Result<Vec<Value>> {
    if !path.is_file() {
        return Ok(vec![]);
    }
    fs::read_to_string(path)?.lines().filter(|l| !l.trim().is_empty()).map(|l| Ok(serde_json::from_str(l)?)).collect()
}

fn append(path: &Path, value: &Value) -> Result<()> {
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(format!("{}\n", serde_json::to_string(value)?).as_bytes())?;
    file.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{seals_of, APPROVED_BY_AGENT};
    use serde_json::json;

    /// The marks of the acervo, as the migration of step 5a appends them: one seal per marked fact,
    /// the same with a mark repeated, and a mark of an id never promoted names no fact.
    #[test]
    fn a_mark_gives_one_seal_to_its_fact_and_none_to_an_id_never_promoted() {
        let promoted = |id: &str| json!({ "format_version": 1, "event": "promoted", "id": id });
        let mark = |id: &str| json!({ "format_version": 1, "event": APPROVED_BY_AGENT, "id": id, "basis": "RD-65", "marked": "20261203-120000" });
        let log = vec![promoted("F1"), promoted("F2"), mark("F1"), mark("F1"), mark("F9")];
        assert_eq!(seals_of(&log, &json!("F1")), vec!["FACTS_APPROVED_BY_AGENT"], "a repeated mark is one seal");
        assert!(seals_of(&log, &json!("F2")).is_empty(), "no mark, no seal of review");
        // F9 was never promoted: its mark makes no fact and no seal of anything else.
        let facts: Vec<_> = log.iter().filter(|e| e["event"] == "promoted").map(|e| e["id"].clone()).collect();
        assert_eq!(facts, vec![json!("F1"), json!("F2")]);
    }
}
