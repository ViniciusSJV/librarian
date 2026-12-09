// Passo 5d, Parada 1: acrescenta o medidor (só leitura) a uma cópia: um método no fim do resolve.rs, outro no
// fim do graph/v2.rs, e o example medir5d. Só no scratchpad.
const fs = require('fs');
const R = process.argv[2] + '/crates/librarian-ingest/';
fs.appendFileSync(R + 'src/resolve.rs', `
// ===== SCRATCH (passo 5d, Parada 1): read-only facts for the measurement. Not in the repository. =====
impl<'g> Resolver<'g> {
    pub fn medir5d(&self, caller: &str, occurrence: &str) -> serde_json::Value {
        let text = self.label(occurrence);
        let form = match self.form(caller, occurrence) {
            Form::Module(f) => format!("module:{f}"),
            Form::Outside => "outside".into(),
            Form::Receiver => "receiver".into(),
            Form::Plain(_) => "plain".into(),
            Form::Other => "other".into(),
        };
        let receiver = written_receiver(text).map(str::to_owned);
        let head = receiver.as_deref().map(|r| r.split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or_default().to_owned());
        let ev = self.call_evidence.get(occurrence);
        let lang = self.graph.nodes[caller].language.clone();
        let head_import = match (ev, &head) {
            (Some(e), Some(h)) if lang == "python" => self.file_facts(&e.path).and_then(|f| self.bound(&f, e.start_byte, h)).map(|i| format!("{i:?}")),
            _ => None,
        };
        let plain_import = match (ev, call_parts(text)) {
            (Some(e), Some((r, n))) if lang == "python" && r.is_empty() => self.file_facts(&e.path).and_then(|f| self.bound(&f, e.start_byte, &n)).map(|i| format!("{i:?}")),
            _ => None,
        };
        let a1 = match self.by_return(caller, occurrence) { Some(b) => Some(format!("{b:?}")), None => None };
        serde_json::json!({"form": form, "head": head, "head_import": head_import, "plain_import": plain_import,
            "scoped": format!("{:?}", self.scoped(caller, occurrence)), "rtypes": self.receiver_types(caller, occurrence),
            "by_return": a1, "candidates": self.candidates(occurrence).len(), "above": self.graph.nodes[occurrence].ambiguous_candidates})
    }
}
`);
fs.appendFileSync(R + 'src/graph/v2.rs', `
// ===== SCRATCH (passo 5d, Parada 1): the answer of one call as /api/calls gives it. Not in the repository. =====
pub fn medir5d_answer<'g>(graph: &'g Graph, resolver: &Resolver<'g>, observer: &str, occurrence: &str) -> serde_json::Value {
    let a = answer(graph, resolver, observer, occurrence, None);
    serde_json::json!({
        "resolution": a.resolution, "basis": a.basis.as_str(), "certainty": a.certainty, "reason": a.reason.map(|r| r.as_str()),
        "unresolved": a.unresolved.map(|(r, n)| (r.as_str(), n)), "out": a.out_of_project.map(|b| b.as_str()),
        "targets": a.targets.iter().map(|(t, _)| serde_json::json!({"id": t, "label": graph.nodes[*t].label, "kind": graph.nodes[*t].kind})).collect::<Vec<_>>(),
    })
}
`);
fs.mkdirSync(R + 'examples', { recursive: true });
fs.writeFileSync(R + 'examples/medir5d.rs', `// SCRATCH (passo 5d, Parada 1): one line per call the rule answers, as /api/calls does. Not in the repository.
use librarian_ingest::graph::v2::{medir5d_answer, Graph};
use librarian_ingest::resolve::Resolver;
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
        writeln!(f, "{}", serde_json::json!({
            "occ": e.to, "observer": e.from, "kind": occ.kind, "lang": lang, "text": occ.label,
            "path": e.evidence.path, "line": e.evidence.start_line, "start": e.evidence.start_byte, "end": e.evidence.end_byte,
            "a": medir5d_answer(&graph, &resolver, &e.from, &e.to), "d": resolver.medir5d(&e.from, &e.to),
        })).unwrap();
    }
}
`);
console.log('ok');
