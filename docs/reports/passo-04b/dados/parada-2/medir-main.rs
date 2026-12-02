// Scratch measurement for step 4b, Parada 2 (not part of the repository).
use librarian_ingest::graph::v2::Graph;
use librarian_ingest::resolve::{Resolution, Resolver};
use serde_json::json;
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let catalog = librarian_ingest::Catalog::load(std::path::Path::new(&args[1])).expect("load");
    let syntax = catalog.call_syntax();
    let graph = Graph::build(&catalog);
    let resolver = Resolver::new(&graph, &syntax);
    let mut f = std::io::BufWriter::new(std::fs::File::create(&args[2]).unwrap());
    for e in &graph.edges {
        if e.kind != "observes" { continue; }
        let occ = &graph.nodes[&e.to];
        let lang = &graph.nodes[&e.from].language;
        let Some((kinds, _)) = syntax.languages.get(lang) else { continue };
        if !kinds.contains(&occ.kind.as_str()) { continue; }
        let r = resolver.resolve(&e.from, &e.to, None);
        let (res, how, targets): (String, &str, Vec<&str>) = match &r {
            Resolution::Linked(h, t) => ("linked".into(), h.as_str(), t.clone()),
            Resolution::Homonym(t) => ("homonym".into(), "", t.clone()),
            Resolution::AboveLimit(_) => ("above_limit".into(), "", vec![]),
            Resolution::NoCandidate => ("no_candidate".into(), "", vec![]),
            Resolution::Overrides(t) => ("overrides".into(), "", t.clone()),
            Resolution::OutOfChain => ("out_of_chain".into(), "", vec![]),
            Resolution::RuledOut(b) => (format!("ruled_out:{:?}", b), "", vec![]),
        };
        let test = |id: &str| graph.nodes.get(id).is_some_and(|n| n.test_criterion.is_some());
        writeln!(f, "{}", json!({
            "occ": e.to, "observer": e.from, "kind": occ.kind, "lang": lang, "text": occ.label,
            "path": e.evidence.path, "line": e.evidence.start_line, "start": e.evidence.start_byte, "end": e.evidence.end_byte,
            "res": res, "how": how, "targets": targets.iter().map(|t| json!({"id": t, "label": graph.nodes[*t].label, "kind": graph.nodes[*t].kind})).collect::<Vec<_>>(),
            "rtypes": resolver.receiver_types(&e.from, &e.to),
            "nw": resolver.receiver_type_not_written(&e.from, &e.to),
            "a1": resolver.debug_a1(&e.from, &e.to), "d5": resolver.debug_d5(&e.to),
            "test_pair": targets.len() == 1 && !test(&e.from) && test(targets[0]),
        })).unwrap();
    }
}
