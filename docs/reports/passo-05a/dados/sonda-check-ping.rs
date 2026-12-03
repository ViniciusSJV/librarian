//! Step 5a, D1 (criterion 2): the gaps of the real `Check.ping`, on a copy of the Healthchecks edition.
//! Not a test of the workspace: `sonda-check-ping.sh` copies this file into `crates/librarian-ingest/tests/`,
//! runs it once and removes it. Without PING_EDITION it does nothing.
use librarian_ingest::{envelope, Catalog};

#[test]
fn ping_probe_temporary() {
    let Ok(dir) = std::env::var("PING_EDITION") else { return };
    let catalog = Catalog::load(std::path::Path::new(&dir)).unwrap();
    let ping = catalog.symbols().values().find(|s| s.qualified_name == "Check.ping").unwrap_or_else(|| panic!("no Check.ping"));
    println!("SYMBOL {} {}", ping.qualified_name, catalog.sources()[&ping.source_id].path);
    let candidates = envelope::candidates(&catalog, &[ping.id.clone()], None).unwrap();
    for g in &candidates.gaps {
        println!("GAP {} | {} | {} | {:?}", g.code, g.for_target, g.text, g.count);
    }
}
