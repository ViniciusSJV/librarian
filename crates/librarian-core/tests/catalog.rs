//! The catalog of the code is the catalog of the contract (RD-54, spec-02): the gap and cut
//! identifiers, the seals, the `basis`, the `call_kind` and the `relation_kind` of
//! `docs/plano/contrato/delivery-v0.schema.json`, with nothing missing and nothing extra.
use librarian_core::catalog::{Basis, CallKind, Id, Kind, Notice, RelationKind, Seal};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

fn schema() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/plano/contrato/delivery-v0.schema.json");
    serde_json::from_slice(&std::fs::read(path).expect("the contract schema")).expect("readable schema")
}

fn listed(schema: &Value, def: &str) -> BTreeSet<String> {
    schema["$defs"][def]["enum"].as_array().unwrap_or_else(|| panic!("{def} is a closed list")).iter()
        .map(|v| v.as_str().expect("a text value").to_owned()).collect()
}

fn set<'a>(values: impl IntoIterator<Item = &'a str>) -> BTreeSet<String> {
    values.into_iter().map(str::to_owned).collect()
}

#[test]
fn the_gap_and_cut_ids_of_the_code_are_the_catalog_id_of_the_schema() {
    let code = set(Id::ALL.iter().filter(|id| matches!(id.kind(), Kind::Gap | Kind::Cut)).map(|id| id.as_str()));
    assert_eq!(code, listed(&schema(), "CatalogId"));
}

#[test]
fn the_seals_basis_call_kinds_and_relation_kinds_of_the_code_are_the_schemas() {
    let schema = schema();
    assert_eq!(set(Seal::ALL.iter().map(|s| s.as_str())), listed(&schema, "Seal"));
    assert_eq!(set(Basis::ALL.iter().map(|b| b.as_str())), listed(&schema, "Basis"));
    assert_eq!(set(CallKind::ALL.iter().map(|c| c.as_str())), listed(&schema, "CallKind"));
    assert_eq!(set(RelationKind::ALL.iter().map(|r| r.as_str())), listed(&schema, "RelationKind"));
    assert_eq!(schema["$defs"]["Link"]["properties"]["verdict"]["properties"]["basis"]["$ref"], "#/$defs/Basis");
}

#[test]
fn every_entry_has_one_fixed_sentence_and_one_id() {
    let mut seen = BTreeSet::new();
    for id in Id::ALL {
        let (name, message) = (id.as_str(), id.message());
        assert!(seen.insert(name), "{name} twice");
        assert!(name.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_'), "{name}");
        assert!(!message.is_empty() && !message.contains(['{', '}', '\n']), "{name}: {message}");
        assert!(message.is_ascii(), "{name}: the sentence is English");
        assert_eq!(Id::parse(name), Some(*id));
    }
    assert_eq!(Id::ALL.len(), 135);
}

#[test]
fn relation_kind_not_computed_is_a_cut_as_the_schema_requires() {
    assert_eq!(Id::RelationKindNotComputed.kind(), Kind::Cut);
    let then = &schema()["$defs"]["Notice"]["then"]["properties"]["kind"]["const"];
    assert_eq!(then, "cut");
}

#[test]
fn an_entry_goes_out_with_its_kind_sentence_and_details() {
    let notice = Notice::new(Id::NodeLimit).with("max_nodes", 120);
    assert_eq!(notice.to_json(), serde_json::json!({
        "id": "NODE_LIMIT", "kind": "cut", "message": "The node limit was reached; the traversal stopped here.",
        "details": { "max_nodes": 120 } }));
    assert_eq!(notice.to_string(), "NODE_LIMIT: The node limit was reached; the traversal stopped here. {\"max_nodes\":120}");
    let boxed: Box<dyn std::error::Error> = notice.clone().into();
    assert_eq!(librarian_core::catalog::notice_of(boxed.as_ref()), Some(&notice));
}
