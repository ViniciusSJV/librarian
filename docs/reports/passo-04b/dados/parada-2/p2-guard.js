const rep = require('./rep.js');
const R = process.argv[2] + '/crates/librarian-ingest/src/resolve.rs';
rep(R, `    /// Step 4b (RD-76): the receiver's type by its written path (Rust), as \`receiver_types\` gives it: a
    /// type of the project by its name (P2, P3, P6), or a type from outside it that a trait of the project
    /// is implemented for (P1). Empty when the path gives none.
    fn path_types(&self, occurrence: &str) -> Vec<String> {
        match self.path_type(occurrence) {
            Some(PathType::Project(id, _)) => vec![last_segment(self.label(id))],
            Some(PathType::Outside(name)) if self.impl_traits.iter().any(|(t, _)| *t == name) => vec![name],`, `    /// Step 4b (RD-76): the receiver's type by its written path (Rust), as \`receiver_types\` gives it: a
    /// type of the project by its name (P2, P3, P6), or a type from outside it that a trait of the project
    /// is implemented for (P1). Empty when the path gives none. The rule matches impls by the type's name:
    /// a type from outside with the name of a type of the project gives none (D8).
    fn path_types(&self, occurrence: &str) -> Vec<String> {
        match self.path_type(occurrence) {
            Some(PathType::Project(id, _)) => vec![last_segment(self.label(id))],
            Some(PathType::Outside(name)) if !self.type_names.contains(&name) && self.impl_traits.iter().any(|(t, _)| *t == name) => vec![name],`);
console.log('ok');
