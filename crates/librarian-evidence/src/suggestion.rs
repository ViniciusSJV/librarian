//! A suggestion: the envelope proposed for the declarations a client chose, over the edition and the
//! inventory. Its record names what it was made from (the nodes, the budget, the rules) so that H4
//! can make it again and tell whether the same answer comes back. H4 tells, it never refuses: a
//! suggestion made again is not proof it was true or enough.
//!
//! No measure goes in (RD-88; out of the record since step 5a): the envelope's rules over a measure
//! stay compiled (RD-81) and are given none. The facts of each item are the acervo's, attached by
//! whoever keeps it before the record is made; they are recorded as given and never made again.
use librarian_core::catalog::{Id, Notice};
use crate::{keeper::Keeper, package::edition_origin};
use librarian_ingest::{
    envelope, evidence::{self, EvidencePackage, InventoryRuleEntry, InventoryRuleOrigin, NotReplayable, Reproduction, Sha256Hex, SuggestionInput,
        SuggestionInventoryRules, SuggestionRecord, SuggestionReplay, SUGGESTION_RECORD_VERSION},
    hash, inventory, Catalog, Result,
};
use serde_json::{json, Value};

/// The declarations a measure can cover: functions and methods.
pub const MEASURED_KINDS: [&str; 3] = ["function", "method", "trait_method"];
/// A function with no reason in the record: a measure from before they were kept.
pub const NOT_RECORDED: &str = "not_recorded";
/// A function with no reason in a record that keeps them: it could not be classified.
pub const NOT_CLASSIFIED: &str = "not_classified";

/// The reason of a function with none, by whether its record keeps reasons at all.
pub fn missing_reason(recorded: bool) -> &'static str {
    if recorded { NOT_CLASSIFIED } else { NOT_RECORDED }
}

/// What a suggestion answers, but for the facts of each item: the selection over the edition, with
/// the inventory found.
pub fn answer(catalog: &Catalog, found: &inventory::Inventory, nodes: &[String], budget: usize, max_items: usize) -> Result<Value> {
    let mut candidates = envelope::candidates(catalog, nodes, None)?;
    envelope::trait_impls(catalog, found, nodes, None, &mut candidates);
    let mut selection = envelope::select(catalog, &candidates, None, budget, max_items);
    selection.behavior = envelope::behavior(catalog, found, &selection);
    selection.notes = envelope::notes(&selection);
    Ok(serde_json::to_value(&selection)?)
}

/// The rules of a rule set, each with where it came from.
fn rule_entries(origin: InventoryRuleOrigin, set: &inventory::RuleSet) -> Result<Vec<InventoryRuleEntry>> {
    set.rules.iter().map(|rule| Ok(InventoryRuleEntry { origin, rule: serde_json::to_value(rule)? })).collect()
}

/// The record of a suggestion answered (`out`, its facts attached): the built-in rules as this code
/// has them and the project's as they were read for it.
pub fn record(catalog: &Catalog, input: SuggestionInput, project_rules: &inventory::RuleSet, out: &Value) -> Result<SuggestionRecord> {
    let mut applied = rule_entries(InventoryRuleOrigin::Builtin, &inventory::builtin())?;
    applied.extend(rule_entries(InventoryRuleOrigin::Project, project_rules)?);
    Ok(SuggestionRecord::new(edition_origin(catalog)?, envelope::RULES_VERSION, input, SuggestionInventoryRules::new(inventory::VERSION, applied)?, out)?)
}

/// A suggestion's record, if it is what its name says and still fits the run: the bytes are the
/// ones the hash names and the edition is this one.
pub fn verify(keeper: &dyn Keeper, catalog: &Catalog, sha256: &str) -> Result<SuggestionRecord> {
    let sha256 = Sha256Hex::try_from(sha256.to_owned())?;
    let record = SuggestionRecord::from_bytes(&keeper.suggestion(sha256.as_str())?, sha256.as_str())?;
    if record.edition_origin != edition_origin(catalog)? {
        return Err(Notice::new(Id::SuggestionOtherEdition).with("suggestion", sha256.as_str()).into());
    }
    Ok(record)
}

/// One suggestion made again, or why not: its record, then the rules it names, then the suggestion
/// itself. A record in the bytes its hash names, but of another format or rules (one written with a
/// measure, before step 5a), is told by its rules, read before the record is: not as missing.
pub fn replay(keeper: &dyn Keeper, catalog: &Catalog, sha256: &Sha256Hex) -> Result<Option<NotReplayable>> {
    use NotReplayable as Not;
    let Ok(bytes) = keeper.suggestion(sha256.as_str()) else { return Ok(Some(Not::SuggestionMissing)) };
    let record = match SuggestionRecord::from_bytes(&bytes, sha256.as_str()) {
        Ok(record) => record,
        Err(_) => {
            let raw: Option<Value> = (hash(&bytes) == sha256.as_str()).then(|| serde_json::from_slice(&bytes).ok()).flatten();
            let other = raw.is_some_and(|r| r["format_version"] != json!(SUGGESTION_RECORD_VERSION) || r["rules_version"] != json!(envelope::RULES_VERSION));
            return Ok(Some(if other { Not::RulesVersionDiffers } else { Not::SuggestionMissing }));
        }
    };
    // The rules: of the selection, and of the inventory, the built-in ones as this code has them.
    let builtin_entries = rule_entries(InventoryRuleOrigin::Builtin, &inventory::builtin())?;
    let recorded_builtin: Vec<&InventoryRuleEntry> = record.inventory_rules.rules.iter().filter(|r| r.origin == InventoryRuleOrigin::Builtin).collect();
    if record.rules_version.0 != envelope::RULES_VERSION || record.inventory_rules.version != inventory::VERSION || recorded_builtin.into_iter().ne(builtin_entries.iter()) {
        return Ok(Some(Not::RulesVersionDiffers));
    }
    // The project's rules as the record copied them, not as the profile has them now.
    let project: Vec<&InventoryRuleEntry> = record.inventory_rules.rules.iter().filter(|r| r.origin == InventoryRuleOrigin::Project).collect();
    let project_rules: inventory::RuleSet = serde_json::from_value(json!({ "rules": project.iter().map(|r| &r.rule).collect::<Vec<_>>() }))?;
    let found = inventory::inventory(catalog, &project_rules)?;
    let mut out = answer(catalog, &found, &record.input.nodes, record.input.budget_bytes, record.input.max_items)?;
    // The facts of each item are the record's, as given: not made again.
    let recorded_facts = |id: &Value| record.output.items.iter().chain(&record.output.left_out).find(|i| i["id"] == *id).map_or(json!([]), |i| i["facts"].clone());
    for list in ["items", "left_out"] {
        for value in out[list].as_array_mut().into_iter().flatten() {
            value["facts"] = recorded_facts(&value["id"]);
        }
    }
    let mut applied = builtin_entries;
    applied.extend(project.into_iter().cloned());
    let again = SuggestionRecord::new(edition_origin(catalog)?, envelope::RULES_VERSION, record.input.clone(), SuggestionInventoryRules::new(inventory::VERSION, applied)?, &out)?;
    Ok((!evidence::same_but_facts(&record, &again)).then_some(Not::OutputDiffers))
}

/// H4 of a question: each suggestion its selection cites, made again by this code from what its
/// record names, and compared with the record but for the facts. Told, never enforced. A question
/// with no package, or a package with no selection, has nothing to make again.
pub fn reproduce(keeper: &dyn Keeper, catalog: std::result::Result<&Catalog, String>, package: Option<&[u8]>) -> Result<Reproduction> {
    let Some(bytes) = package else { return Ok(Reproduction::NotApplicable {}) };
    let package: EvidencePackage = serde_json::from_slice(bytes)?;
    let Some(selection) = &package.selection else { return Ok(Reproduction::NotApplicable {}) };
    let catalog = catalog?;
    let mut replays = vec![];
    for sha256 in &selection.suggestions {
        replays.push(match replay(keeper, catalog, sha256)? {
            None => SuggestionReplay::Reproduced { suggestion: sha256.clone() },
            Some(reason) => SuggestionReplay::NotReplayable { suggestion: sha256.clone(), reason },
        });
    }
    Ok(Reproduction::of(replays, &package.versions.builder))
}

