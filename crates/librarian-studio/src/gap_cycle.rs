//! The gap cycle (EF6; RD-42): what a send's answer says is missing (its GAP claims, LACUNA before step 5c), the names it gives, the
//! declarations the catalog finds for them and the room a gathered question still has. Moved out
//! of `ladder` in step 1, unchanged, because the Evidence Builder's keeper and the lacuna rounds
//! use it and the ladder left the surface (RD-23). The value recorded for these additions
//! (`gap_cycle::resolve`, `librarian-ingest/src/evidence.rs`) is renamed in step 2, not here.
/// The names a GAP asks for and the declarations they point to are the Evidence Builder's.
#[cfg(test)]
pub use librarian_evidence::gap_cycle::{gap_names, resolve_gap_names};
use serde_json::Value;

/// A gathered question holds at most 16 declarations: what a GAP can still add to it.
#[cfg(test)]
pub fn gap_room(gathered: usize) -> usize {
    16usize.saturating_sub(gathered).min(10)
}

/// A send's usable changes (each HYPOTHESIS with a derived diff, no issue of its own and no
/// refusal of the whole answer), its GAP texts and its refusal ids.
pub fn send_outcome(summary: &Value) -> (Vec<String>, Vec<String>, Vec<String>) {
    let check = &summary["check"];
    let refusals: Vec<&Value> = check["report"]["refusals"].as_array().into_iter().flatten().collect();
    let general = refusals.iter().any(|i| i["details"]["claim_id"].is_null());
    let claims: Vec<&Value> = check["claims"].as_array().into_iter().flatten().collect();
    let usable = claims.iter().filter(|c| !general && c["kind"] == "HYPOTHESIS" && check["diffs"][c["id"].as_str().unwrap_or("")].is_string()
        && !refusals.iter().any(|i| i["details"]["claim_id"] == c["id"])).filter_map(|c| c["id"].as_str().map(String::from)).collect();
    let gaps = claims.iter().filter(|c| c["kind"] == "GAP").filter_map(|c| c["text"].as_str().map(String::from)).collect();
    let ids = refusals.iter().filter_map(|i| i["id"].as_str().map(String::from)).collect();
    (usable, gaps, ids)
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
