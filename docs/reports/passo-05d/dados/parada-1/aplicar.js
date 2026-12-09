// Passo 5d, Parada 1: as mudanças 1 a 4 (RD-188 a RD-191) na cópia `novo` do resolve.rs, cada uma atrás de uma
// chave de medição (LIB5D_SEM=<dígitos> desliga as listadas). Só na cópia do scratchpad.
const fs = require('fs');
const F = process.argv[2] + '/crates/librarian-ingest/src/resolve.rs';
let s = fs.readFileSync(F, 'utf8').split('\r\n').join('\n');
const rep = (a, b) => { const n = s.split(a).length - 1; if (n !== 1) throw new Error(`esperava 1, achei ${n}: ${a.slice(0, 90)}`); s = s.replace(a, b); };
s += `
/// SCRATCH (passo 5d, Parada 1): each change is on unless LIB5D_SEM lists its number.
fn on5d(k: char) -> bool {
    static OFF: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    !OFF.get_or_init(|| std::env::var("LIB5D_SEM").unwrap_or_default()).contains(k)
}
`;
// 1 (RD-188): bound to something outside, the call goes out of the project, with or without a same-named candidate.
rep(`Scoped::Outside(basis) => return if same_named { Resolution::RuledOut(basis) } else { Resolution::NoCandidate },`,
    `Scoped::Outside(basis) => return if same_named || on5d('1') { Resolution::RuledOut(basis) } else { Resolution::NoCandidate },`);
rep(`            if outside && !all.is_empty() {`, `            if outside && (!all.is_empty() || on5d('1')) {`);
// 2 (RD-189): a receiver with a call or an index is not bound to an import by its first name.
rep(`        let head = receiver.split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or_default();
        let at = evidence.start_byte;`, `        let head = receiver.split(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or_default();
        if on5d('2') && receiver.contains(['(', '[']) {
            return None;
        }
        let at = evidence.start_byte;`);
// 3 (RD-190): the call that binds a receiver gives its return only by a full link, in both languages.
rep(`        if self.kind(call) == "method_call_observed" && self.graph.nodes[observer].language == "rust" {
            let test = |id: &str|`, `        if on5d('3') || (self.kind(call) == "method_call_observed" && self.graph.nodes[observer].language == "rust") {
            let test = |id: &str|`);
// 4 (RD-191), Rust \`T::f\`: a type name the scope sends outside does not name the project's type of that name.
rep(`            return vec![receiver];
        }`, `            if on5d('4') && self.graph.nodes[caller].language == "rust" && self.type_names.contains(&receiver) {
                if let Some(e) = self.call_evidence.get(occurrence) {
                    if matches!(self.rust_type_at(&e.path, e.start_byte, &receiver), TypeAt::Outside(_)) {
                        return vec![];
                    }
                }
            }
            return vec![receiver];
        }`);
// 4 (RD-191), \`x.m()\`: the names the graph matched are dropped when the scope sends the written name outside (Rust)
// or does not bind it to the class (Python).
rep(`        let names: BTreeSet<String> = self.candidates(written).iter().map(|t| last_segment(self.label(&t.to))).collect();`,
    `        let mut names: BTreeSet<String> = self.candidates(written).iter().map(|t| last_segment(self.label(&t.to))).collect();
        if on5d('4') && !names.is_empty() && !self.written_by_scope(caller, occurrence, span) {
            names.clear();
        }`);
// The helper, before path_types.
rep(`    /// Step 4b (RD-76): the receiver's type by its written path (Rust), as \`receiver_types\` gives it: a`,
    `    /// Step 5d (RD-191): whether the scope lets the written type of a receiver name the declarations the graph
    /// matched by name: in Rust, unless it says the name is from outside (what it does not decide keeps the
    /// name); in Python, only when it binds the name to the class (\`written_class\`).
    fn written_by_scope(&self, caller: &str, occurrence: &str, span: (usize, usize)) -> bool {
        match self.graph.nodes[caller].language.as_str() {
            "python" => self.written_class(caller, occurrence).is_some(),
            "rust" => {
                let Some(path) = self.call_evidence.get(occurrence).map(|e| e.path.as_str()) else { return true };
                let Some((text, _)) = self.file_facts(path).and_then(|f| f.receiver_types.get(&span).cloned()) else { return true };
                let name = text.split('<').next().unwrap_or_default().trim();
                !matches!(self.rust_type_at(path, span.0, name), TypeAt::Outside(_))
            }
            _ => true,
        }
    }

    /// Step 4b (RD-76): the receiver's type by its written path (Rust), as \`receiver_types\` gives it: a`);
fs.writeFileSync(F, s);
console.log('ok');
