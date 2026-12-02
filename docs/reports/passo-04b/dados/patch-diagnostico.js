const fs=require('fs');const p=process.argv[2];let s=fs.readFileSync(p,'utf8');
const anchor="    pub fn candidates(&self, occurrence: &str) -> &[&'g Edge] {";
const add=`    /// SCRATCH (passo 4b, Parada 1): what the file facts hold for the call's whole written receiver.
    pub fn debug_receiver(&self, caller: &str, occurrence: &str) -> serde_json::Value {
        let ev = match self.call_evidence.get(occurrence) { Some(e) => e, None => return serde_json::Value::Null };
        let Some(w) = written_receiver(self.label(occurrence)) else { return serde_json::Value::Null };
        let span = (ev.start_byte, ev.start_byte + w.len());
        let facts = self.file_facts(&ev.path);
        let written = facts.as_ref().and_then(|f| f.receiver_types.get(&span).cloned());
        let node = self.receiver_type_node(occurrence).map(|(n, _)| (self.graph.nodes[n].label.clone(), self.graph.nodes[n].type_rule.clone(), self.candidates(n).len()));
        let bound = facts.as_ref().map(|f| f.bound_calls.contains_key(&span)).unwrap_or(false);
        let field = facts.as_ref().and_then(|f| f.field_receivers.get(&span).cloned());
        let br = if self.graph.nodes[caller].language != "python" { format!("{:?}", self.by_return(caller, occurrence)) } else { String::new() };
        let pyc = self.python_class(caller, occurrence).map(|c| self.label(c).to_owned());
        let imp = written.as_ref().map(|(t, _)| self.impl_traits.iter().filter(|(x, _)| x == t).map(|(_, tr)| tr.clone()).collect::<Vec<_>>());
        serde_json::json!({"receiver": w, "written": written, "node": node, "bound": bound, "field": field, "by_return": br, "python_class": pyc, "impl_for_written": imp})
    }

`;
if(!s.includes(anchor)) throw 'no anchor'; s=s.replace(anchor, add+anchor); fs.writeFileSync(p,s);
