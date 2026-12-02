// Scratch measurement for step 4, Parada 1 (not part of the repository).
use librarian_ingest::graph::v2::Graph;
use librarian_ingest::resolve::{Resolution, Resolver, SUB, WHY};
use serde_json::json;
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let edition = std::path::Path::new(&args[1]);
    let out = &args[2];
    let catalog = librarian_ingest::Catalog::load(edition).expect("load");
    let syntax = catalog.call_syntax();
    librarian_ingest::graph::ORPHANS.lock().unwrap().clear();
    let graph = Graph::build(&catalog);
    let orphans = librarian_ingest::graph::ORPHANS.lock().unwrap().clone();
    let resolver = Resolver::new(&graph, &syntax);
    let mut f = std::fs::File::create(out).unwrap();
    for (path, kind, s, e, text, m) in orphans {
        writeln!(f, "{}", json!({"orphan": true, "path": path, "kind": kind, "start": s, "end": e, "text": text, "matches": m})).unwrap();
    }
    for e in &graph.edges {
        if e.kind != "observes" { continue; }
        let occ = &graph.nodes[&e.to];
        let lang = &graph.nodes[&e.from].language;
        let Some((kinds, _)) = syntax.languages.get(lang) else { continue };
        if !kinds.contains(&occ.kind.as_str()) { continue; }
        let all = resolver.candidates(&e.to).len();
        let admitted = resolver.admitted(&e.from, &e.to).len();
        let r = resolver.resolve(&e.from, &e.to, None);
        let why = WHY.with(|w| w.get());
        let sub = SUB.with(|w| w.get());
        let (res, how, targets): (&str, &str, Vec<&str>) = match &r {
            Resolution::Linked(h, t) => ("linked", h.as_str(), t.clone()),
            Resolution::Homonym(t) => ("homonym", "", t.clone()),
            Resolution::AboveLimit(_) => ("above_limit", "", vec![]),
            Resolution::NoCandidate => ("no_candidate", "", vec![]),
            Resolution::Overrides(t) => ("overrides", "", t.clone()),
            Resolution::OutOfChain => ("out_of_chain", "", vec![]),
        };
        let cands: Vec<&str> = resolver.candidates(&e.to).iter().map(|c| c.to.as_str()).collect();
        writeln!(f, "{}", json!({
            "occ": e.to, "observer": e.from, "kind": occ.kind, "lang": lang, "text": occ.label,
            "path": e.evidence.path, "line": e.evidence.start_line, "start": e.evidence.start_byte, "end": e.evidence.end_byte,
            "all": all, "admitted": admitted, "ambiguous": occ.ambiguous_candidates,
            "res": res, "how": how, "why": why, "sub": sub, "targets": targets, "cands": cands,
            "rtypes": resolver.receiver_types(&e.from, &e.to),
        })).unwrap();
    }
}
