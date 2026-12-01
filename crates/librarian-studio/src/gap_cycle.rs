//! The LACUNA cycle (EF6; RD-42): what a send's answer says is missing, the names it gives, the
//! declarations the catalog finds for them and the room a gathered question still has. Moved out
//! of `ladder` in step 1, unchanged, because the Evidence Builder's keeper and the lacuna rounds
//! use it and the ladder left the surface (RD-23). The value recorded for these additions
//! (`gap_cycle::resolve`, `librarian-ingest/src/evidence.rs`) is renamed in step 2, not here.
/// The names a LACUNA asks for and the declarations they point to are the Evidence Builder's.
pub use librarian_evidence::gap_cycle::{gap_names, resolve_gap_names};
use serde_json::Value;

/// A gathered question holds at most 16 declarations: what a LACUNA can still add to it.
pub fn gap_room(gathered: usize) -> usize {
    16usize.saturating_sub(gathered).min(10)
}

/// A send's usable changes (each HYPOTHESIS with a derived diff, no issue of its own and no
/// issue of the whole answer), its LACUNA texts and its issue codes.
pub fn send_outcome(summary: &Value) -> (Vec<String>, Vec<String>, Vec<String>) {
    let check = &summary["check"];
    let issues: Vec<&Value> = check["report"]["issues"].as_array().into_iter().flatten().collect();
    let general = issues.iter().any(|i| i["claim_id"].is_null());
    let claims: Vec<&Value> = check["claims"].as_array().into_iter().flatten().collect();
    let usable = claims.iter().filter(|c| !general && c["kind"] == "HYPOTHESIS" && check["diffs"][c["id"].as_str().unwrap_or("")].is_string()
        && !issues.iter().any(|i| i["claim_id"] == c["id"])).filter_map(|c| c["id"].as_str().map(String::from)).collect();
    let lacunas = claims.iter().filter(|c| c["kind"] == "LACUNA").filter_map(|c| c["text"].as_str().map(String::from)).collect();
    let codes = issues.iter().filter_map(|i| i["code"].as_str().map(String::from)).collect();
    (usable, lacunas, codes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_question_has_no_room_for_a_lacuna() {
        assert_eq!(gap_room(16), 0);
        assert_eq!(gap_room(17), 0);
        assert_eq!(gap_room(15), 1);
        assert_eq!(gap_room(2), 10);
    }
}
