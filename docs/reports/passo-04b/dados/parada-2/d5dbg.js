const rep = require('./rep.js');
const F = process.argv[2] + '/crates/librarian-ingest/src/resolve.rs';
rep(F, `    pub fn candidates(&self, occurrence: &str) -> &[&'g Edge] {`, `    /// SCRATCH: which D5 condition holds, and what the binding calls are.
    pub fn debug_d5(&self, occurrence: &str) -> Option<(bool, Vec<String>)> {
        let evidence = self.call_evidence.get(occurrence)?;
        let end = evidence.start_byte + written_receiver(self.label(occurrence))?.len();
        let facts = self.file_facts(&evidence.path)?;
        let op = facts.operator_receivers.contains_key(&(evidence.start_byte, end));
        let calls = facts.bound_calls.get(&(evidence.start_byte, end)).cloned().unwrap_or_else(|| vec![(evidence.start_byte, end)]);
        Some((op, calls.iter().filter_map(|(s, e)| self.call_at.get(&(evidence.path.as_str(), *s, *e))).map(|&(c, _)| self.label(c).lines().next().unwrap_or_default().to_owned()).collect()))
    }

    pub fn candidates(&self, occurrence: &str) -> &[&'g Edge] {`);
