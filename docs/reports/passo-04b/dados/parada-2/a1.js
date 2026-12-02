const rep = require('./rep.js');
const F = process.argv[2] + '/crates/librarian-ingest/src/resolve.rs';
rep(F, `    pub fn candidates(&self, occurrence: &str) -> &[&'g Edge] {`, `    /// SCRATCH (passo 4b, Parada 2): A1. When the receiver's type comes from the return of the call that
    /// binds it (2.3c), how each binding call resolves (by the rule, one level).
    pub fn debug_a1(&self, caller: &str, occurrence: &str) -> Option<Vec<String>> {
        match self.by_return(caller, occurrence) { Some(ByReturn::Class(_)) | Some(ByReturn::Named(_)) => {}, _ => return None }
        let evidence = self.call_evidence.get(occurrence)?;
        let end = evidence.start_byte + written_receiver(self.label(occurrence))?.len();
        let facts = self.file_facts(&evidence.path)?;
        let calls = facts.bound_calls.get(&(evidence.start_byte, end))?.clone();
        let outer = self.inner.replace(true);
        let out = calls.iter().filter_map(|(s, e)| self.call_at.get(&(evidence.path.as_str(), *s, *e))).map(|&(call, observer)| match self.resolve(observer, call, None) {
            Resolution::Linked(h, t) => format!("{}:{}:{}", h.as_str(), t.len(), self.label(call).lines().next().unwrap_or_default()),
            Resolution::Homonym(t) => format!("homonym:{}:{}", t.len(), self.label(call).lines().next().unwrap_or_default()),
            r => format!("{:?}", std::mem::discriminant(&r)),
        }).collect();
        self.inner.set(outer);
        Some(out)
    }

    pub fn candidates(&self, occurrence: &str) -> &[&'g Edge] {`);
console.log('ok');
