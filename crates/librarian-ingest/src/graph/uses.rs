//! Step 2.4d (DEC-46): "where is it used?" by the inverse of the rule of "what does it call?". Every call
//! of the graph is answered once, by the same function that answers it forward (`v2::answer`), and the
//! answers are read by target. Nothing is recorded: the index is derived from a graph and its edition.
//!
//! Three kinds of use, never added up: `linked` (the rule settles the call on the declaration; that is the
//! rule's answer, not a verification), `possible` (it is one of the bodies that may run, or one of the
//! candidates nothing settles) and `name` (the name is written where nothing is called). Aside, and not
//! uses: calls above the limit of homonyms, calls written against an abstract method, and the names the
//! rule rules out.
use super::{
    declare,
    v2::{answer, CallSyntax, Edge, Graph, UsedNode},
    Evidence,
};
use librarian_core::catalog::{Id, Notice, Seal};
use crate::{resolve::Resolver, Result};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// What the rule said of one call, towards one declaration.
#[derive(Debug, Clone)]
struct Reached {
    call: usize,
    candidate_edge: Option<usize>,
    /// The `__init__` an instantiation runs is used through the class it builds.
    instance_of: Option<String>,
    relation: &'static str,
}

#[derive(Debug, Clone)]
struct Call {
    /// The edge observing the call.
    observation: usize,
    /// The method that declares the field whose value writes the call (step 2.3b).
    method: Option<String>,
    resolution: &'static str,
    basis: &'static str,
    count: usize,
    type_rule: Option<String>,
    /// Step 4: `full` or `dashed`, the reason of a dashed link, and whether the walk follows it (RD-129).
    certainty: &'static str,
    reason: Option<&'static str>,
    followed: bool,
}

/// The answers of every call of a graph, by target. Valid for the graph it was built from.
#[derive(Debug, Clone)]
pub struct UseIndex {
    calls: Vec<Call>,
    reached: BTreeMap<String, Vec<Reached>>,
    /// Occurrences that are not calls, by the declaration their name matches: the candidate edges.
    names: BTreeMap<String, Vec<usize>>,
    above_limit: BTreeMap<String, Vec<usize>>,
    abstract_calls: BTreeMap<String, Vec<usize>>,
    ruled_out: BTreeMap<String, Vec<usize>>,
    /// How many declarations an occurrence's written name matches.
    matches: BTreeMap<String, usize>,
    observed: BTreeMap<String, usize>,
    parent: BTreeMap<String, String>,
    declared: BTreeMap<String, usize>,
    /// Step 5b (A4): the declarations each call above the limit may name, by the call.
    above_candidates: BTreeMap<usize, Vec<String>>,
    /// Step 5b (RD-148, D2): the macro invocations whose tokens write a call, by (language, written name):
    /// the file, the symbol that writes it (if any) and the invocation.
    macro_uses: BTreeMap<(String, String), Vec<(String, Option<String>, crate::resolve::MacroCall)>>,
    /// Step 5b (D3): the calls of `getattr` and the like the rule does not link, by (language, the fixed
    /// string of their second argument): the call and the function.
    dynamic_uses: BTreeMap<(String, String), Vec<(usize, String)>>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Use {
    /// The symbol that writes it; for a field's value (`via`), the method that declares the field.
    pub from: String,
    pub to: String,
    pub occurrence: String,
    pub occurrence_kind: String,
    pub text: String,
    /// linked, possible or name.
    #[serde(rename = "use")]
    pub kind: &'static str,
    /// How many declarations it may be, as "what does it call?" counts them; for `name`, the written name's.
    pub candidates: usize,
    pub candidate_edge: Option<String>,
    /// As in `/api/calls`; absent for `name`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<&'static str>,
    /// Step 4: as in `/api/calls` (RD-121, RD-122); absent for `name`. A dashed link is a `possible` use.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certainty: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
    /// Step 4 (RD-129): the walk goes on from this use (a linked one, or until step 7 the dashed one
    /// by the name alone).
    #[serde(skip)]
    pub followed: bool,
    /// For `possible`: `type` (one of the bodies that may run) or `name` (a homonym).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basis: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relation: Option<&'static str>,
    /// `to` is the `__init__` that building this class runs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance_of: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub type_rule: Option<String>,
    pub evidence: Evidence,
    /// Step 5b (D7): the seals of the use, from its occurrence; always present, maybe empty.
    pub seals: Vec<Seal>,
}

/// A written call that is not a use: above the limit, against an abstract method, or ruled out.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Aside {
    pub from: String,
    pub occurrence: String,
    pub occurrence_kind: String,
    pub text: String,
    pub candidates: usize,
    pub evidence: Evidence,
    /// Step 5b (D7): the seals of the occurrence; always present, maybe empty.
    pub seals: Vec<Seal>,
}

/// The direct uses of the seed, by kind; never a total.
#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct Counts {
    pub linked: usize,
    pub possible_type: usize,
    pub possible_homonym: usize,
    pub name: usize,
    pub above_limit: usize,
    pub abstract_calls: usize,
    pub ruled_out: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Uses {
    pub seed: String,
    pub depth: usize,
    pub max_nodes: usize,
    /// True when a node was left out because of `max_nodes`. The seed's own uses are always all in `links`.
    pub truncated: bool,
    pub nodes: Vec<UsedNode>,
    pub links: Vec<Use>,
    pub counts: Counts,
    /// Calls with the seed's name the rule does not settle, above the limit of homonyms: they may use it.
    pub above_limit: Vec<Aside>,
    /// Calls written against the seed, when it is an abstract method: a subclass's body runs.
    pub abstract_calls: Vec<Aside>,
    /// Calls whose name matches the seed and that the rule links elsewhere or rules out.
    pub ruled_out: Vec<Aside>,
    /// Step 5b (RD-148, D1): the catalog notices of the answer, `{id, kind, message, details}`, by the graph's
    /// ids: each call above the limit, the macros whose tokens write the seed's name as a call and the
    /// dynamic accesses whose fixed string is the seed's name ("may use it", never a link), and each node
    /// left out of the drawing, with where to continue. Nothing above changes for them.
    pub notices: Vec<serde_json::Value>,
}

impl UseIndex {
    pub fn build(graph: &Graph, syntax: &CallSyntax) -> Self {
        let resolver = Resolver::new(graph, syntax);
        let mut index = UseIndex {
            calls: vec![],
            reached: BTreeMap::new(),
            names: BTreeMap::new(),
            above_limit: BTreeMap::new(),
            abstract_calls: BTreeMap::new(),
            ruled_out: BTreeMap::new(),
            matches: BTreeMap::new(),
            observed: BTreeMap::new(),
            parent: BTreeMap::new(),
            declared: BTreeMap::new(),
            above_candidates: BTreeMap::new(),
            macro_uses: BTreeMap::new(),
            dynamic_uses: BTreeMap::new(),
        };
        let mut edge_at: BTreeMap<(&str, &str), usize> = BTreeMap::new();
        for (i, e) in graph.edges.iter().enumerate() {
            match e.kind.as_str() {
                "name_candidate" => {
                    edge_at.insert((&e.from, &e.to), i);
                    *index.matches.entry(e.from.clone()).or_default() += 1;
                }
                "observes" => {
                    index.observed.insert(e.to.clone(), i);
                }
                "contains" => {
                    index.parent.insert(e.to.clone(), e.from.clone());
                }
                "declares" => {
                    index.declared.insert(e.to.clone(), i);
                }
                _ => {}
            }
        }
        let named = declare::named_index(graph);
        let is_call = |occurrence: &str| {
            let n = &graph.nodes[occurrence];
            syntax.languages.get(&n.language).is_some_and(|(kinds, _)| kinds.contains(&n.kind.as_str()))
        };
        // The declarations each call reaches, and the call.
        let mut answered: BTreeMap<&str, (BTreeSet<&str>, usize)> = BTreeMap::new();
        for (i, e) in graph.edges.iter().enumerate().filter(|(_, e)| e.kind == "observes" && is_call(&e.to)) {
            let (observer, occurrence) = (e.from.as_str(), e.to.as_str());
            let said = answer(graph, &resolver, observer, occurrence, None);
            let call = index.calls.len();
            let method = index.parent.get(observer).filter(|m| {
                graph.nodes[observer].kind == "field" && matches!(graph.nodes[m.as_str()].kind.as_str(), "method" | "function")
            });
            let entry = Call {
                observation: i,
                method: method.cloned(),
                resolution: said.resolution,
                basis: said.basis.as_str(),
                count: said.unresolved.map_or(said.count, |(_, count)| count),
                type_rule: if said.targets.is_empty() { None } else { said.type_rule(&resolver, observer, occurrence) },
                certainty: said.certainty,
                reason: said.reason.map(|r| r.as_str()),
                followed: said.followed(),
            };
            index.calls.push(entry);
            let mut reached: BTreeSet<&str> = BTreeSet::new();
            for &(to, edge) in &said.targets {
                let (relation, runs) = said.relation(graph, &resolver, to);
                let relation = relation.as_str();
                let candidate_edge = edge.and_then(|e| edge_at.get(&(e.from.as_str(), e.to.as_str())).copied());
                index.reached.entry(to.to_owned()).or_default().push(Reached { call, candidate_edge, instance_of: None, relation });
                reached.insert(to);
                if let Some(init) = runs {
                    index.reached.entry(init.to_owned()).or_default().push(Reached { call, candidate_edge: None, instance_of: Some(to.to_owned()), relation });
                    reached.insert(init);
                }
            }
            if let Some(method) = said.abstract_method {
                index.abstract_calls.entry(method.to_owned()).or_default().push(call);
                reached.insert(method);
            }
            if let Some((Id::AboveCandidateLimit, _)) = said.unresolved {
                let targets = declare::above_limit_candidates(graph, &resolver, &named, observer, occurrence);
                for target in &targets {
                    index.above_limit.entry((*target).to_owned()).or_default().push(call);
                }
                index.above_candidates.insert(call, targets.into_iter().map(str::to_owned).collect());
            }
            // Step 5b (D3): a dynamic access the rule does not link, by the fixed string it names.
            if said.targets.is_empty() {
                let written = &graph.nodes[occurrence];
                if let Some(facts) = resolver.file_facts(&e.evidence.path) {
                    if let Some((function, Some(name))) = facts.dynamic.get(&(e.evidence.start_byte, e.evidence.end_byte)) {
                        index.dynamic_uses.entry((written.language.clone(), name.clone())).or_default().push((call, function.clone()));
                    }
                }
            }
            answered.insert(occurrence, (reached, call));
        }
        // Step 5b (D2): each macro invocation of the project whose tokens write a call, by the name written.
        let by_path = declare::declared_by_path(graph);
        for n in graph.nodes.values().filter(|n| n.category == "source") {
            let Some(facts) = resolver.file_facts(&n.label) else { continue };
            let spans = by_path.get(n.label.as_str()).map_or(&[][..], Vec::as_slice);
            for m in &facts.macros {
                let from = declare::innermost(spans, m.start, m.end).map(str::to_owned);
                for name in m.calls.iter().collect::<BTreeSet<_>>() {
                    index.macro_uses.entry((n.language.clone(), name.clone())).or_default().push((n.label.clone(), from.clone(), m.clone()));
                }
            }
        }
        for (i, e) in graph.edges.iter().enumerate().filter(|(_, e)| e.kind == "name_candidate") {
            match answered.get(e.from.as_str()) {
                Some((reached, call)) => {
                    if !reached.contains(e.to.as_str()) {
                        index.ruled_out.entry(e.to.clone()).or_default().push(*call);
                    }
                }
                None => {
                    if index.observed.contains_key(&e.from) {
                        index.names.entry(e.to.clone()).or_default().push(i);
                    }
                }
            }
        }
        index
    }

    /// Every use of one declaration: linked, the bodies that may run, the homonyms, the names.
    fn uses(&self, graph: &Graph, to: &str) -> Vec<Use> {
        let mut out: Vec<Use> = vec![];
        for r in self.reached.get(to).into_iter().flatten() {
            let call = &self.calls[r.call];
            let observation = &graph.edges[call.observation];
            let edge: Option<&Edge> = r.candidate_edge.map(|i| &graph.edges[i]);
            let written = &graph.nodes[&observation.to];
            out.push(Use {
                from: call.method.clone().unwrap_or_else(|| observation.from.clone()),
                to: to.to_owned(),
                occurrence: observation.to.clone(),
                occurrence_kind: written.kind.clone(),
                text: written.label.clone(),
                kind: if call.certainty == "dashed" { "possible" } else { "linked" },
                candidates: call.count,
                candidate_edge: edge.map(|e| e.id.clone()),
                resolution: Some(call.resolution),
                certainty: Some(call.certainty),
                reason: call.reason,
                followed: call.followed,
                basis: Some(call.basis),
                relation: Some(r.relation),
                instance_of: r.instance_of.clone(),
                via: call.method.is_some().then(|| observation.from.clone()),
                type_rule: call.type_rule.clone(),
                evidence: edge.map_or(&observation.evidence, |e| &e.evidence).clone(),
                seals: declare::occurrence_seals(graph, &observation.to),
            });
        }
        for i in self.names.get(to).into_iter().flatten() {
            let edge = &graph.edges[*i];
            let written = &graph.nodes[&edge.from];
            out.push(Use {
                from: graph.edges[self.observed[&edge.from]].from.clone(),
                to: to.to_owned(),
                occurrence: edge.from.clone(),
                occurrence_kind: written.kind.clone(),
                text: written.label.clone(),
                kind: "name",
                candidates: self.matches[&edge.from],
                candidate_edge: Some(edge.id.clone()),
                resolution: None,
                certainty: None,
                reason: None,
                followed: false,
                basis: None,
                relation: None,
                instance_of: None,
                via: None,
                type_rule: None,
                evidence: edge.evidence.clone(),
                seals: declare::occurrence_seals(graph, &edge.from),
            });
        }
        out.sort_by_key(rank);
        out
    }

    fn aside(&self, graph: &Graph, calls: Option<&Vec<usize>>) -> Vec<Aside> {
        let one = |i: &usize| {
            let call = &self.calls[*i];
            let observation = &graph.edges[call.observation];
            let written = &graph.nodes[&observation.to];
            Aside {
                from: call.method.clone().unwrap_or_else(|| observation.from.clone()),
                occurrence: observation.to.clone(),
                occurrence_kind: written.kind.clone(),
                text: written.label.clone(),
                candidates: call.count,
                evidence: observation.evidence.clone(),
                seals: declare::occurrence_seals(graph, &observation.to),
            }
        };
        calls.into_iter().flatten().map(one).collect()
    }

    /// Who uses `seed`, in layers. Only a linked use is gone up from, and never one in a decorator
    /// (it runs when the `def` does); the others are shown and stop. `max_nodes` cuts the drawing, the
    /// linked uses last; the seed's own uses are all in `links`, drawn or not. A homonym is never drawn for
    /// itself: it is counted and listed (DEC-46: measured on a draw, 0 of 20 and 4 of 20 may run it).
    pub fn used_by(&self, graph: &Graph, seed: &str, depth: usize, max_nodes: usize) -> Result<Uses> {
        if graph.nodes.get(seed).is_none_or(|n| n.category != "symbol") || !(1..=6).contains(&depth) || !(1..=300).contains(&max_nodes) {
            return Err(librarian_core::catalog::Notice::new(librarian_core::catalog::Id::InvalidRequest).with("check", "seed_or_limits").with("depth", "1..6").with("max_nodes", "1..300").into());
        }
        let node = |id: &str, layer: usize| {
            let n = &graph.nodes[id];
            let place = self.declared.get(id).map(|i| &graph.edges[*i].evidence);
            UsedNode {
                id: id.into(),
                label: n.label.clone(),
                kind: n.kind.clone(),
                language: n.language.clone(),
                layer,
                container: self.parent.get(id).map(|p| graph.nodes[p].label.clone()),
                path: place.map_or_else(String::new, |e| e.path.clone()),
                line: place.map_or(0, |e| e.start_line),
                seals: super::declare::symbol_seals(graph, id),
            }
        };
        let mut nodes = vec![node(seed, 0)];
        let mut drawn: BTreeSet<String> = BTreeSet::from([seed.to_owned()]);
        let mut walked: BTreeSet<String> = BTreeSet::from([seed.to_owned()]);
        let mut truncated = false;
        // Step 5b (D6): the nodes left out of the drawing, in the order they were met.
        let mut left_out: Vec<String> = vec![];
        let mut frontier = vec![seed.to_owned()];
        let mut found: Vec<(usize, Vec<Use>)> = vec![];
        for layer in 1..=depth {
            let mut next = vec![];
            for used in &frontier {
                let uses = self.uses(graph, used);
                for u in uses.iter().filter(|u| u.followed) {
                    if !drawn.contains(&u.from) {
                        if nodes.len() >= max_nodes {
                            truncated = true;
                            if !left_out.contains(&u.from) {
                                left_out.push(u.from.clone());
                            }
                            continue;
                        }
                        drawn.insert(u.from.clone());
                        nodes.push(node(&u.from, layer));
                    }
                    if u.relation != Some("decorates") && walked.insert(u.from.clone()) {
                        next.push(u.from.clone());
                    }
                }
                found.push((layer, uses));
            }
            frontier = next;
        }
        // The rest of the drawing, kind by kind, after every linked use.
        for kind in [1, 3] {
            for (layer, uses) in &found {
                for u in uses.iter().filter(|u| rank(u) == kind) {
                    if drawn.contains(&u.from) {
                        continue;
                    }
                    if nodes.len() >= max_nodes {
                        truncated = true;
                        if !left_out.contains(&u.from) {
                            left_out.push(u.from.clone());
                        }
                        continue;
                    }
                    drawn.insert(u.from.clone());
                    nodes.push(node(&u.from, *layer));
                }
            }
        }
        let above_limit = self.aside(graph, self.above_limit.get(seed));
        let abstract_calls = self.aside(graph, self.abstract_calls.get(seed));
        let ruled_out = self.aside(graph, self.ruled_out.get(seed));
        let direct = |kind: usize| found[0].1.iter().filter(|u| rank(u) == kind).count();
        let counts = Counts {
            linked: direct(0),
            possible_type: direct(1),
            possible_homonym: direct(2),
            name: direct(3),
            above_limit: above_limit.len(),
            abstract_calls: abstract_calls.len(),
            ruled_out: ruled_out.len(),
        };
        let links = found.into_iter().flat_map(|(_, uses)| uses).filter(|u| u.to == seed || (rank(u) != 2 && drawn.contains(&u.from))).collect();
        let notices = self.notices(graph, seed, &left_out).iter().map(Notice::to_json).collect();
        Ok(Uses { seed: seed.into(), depth, max_nodes, truncated, nodes, links, counts, above_limit, abstract_calls, ruled_out, notices })
    }

    /// Step 5b (RD-148): the notices of the answer for `seed`, in a fixed order: the calls above the limit
    /// that may name it, the macros and the dynamic accesses that write its name, the nodes left out.
    fn notices(&self, graph: &Graph, seed: &str, left_out: &[String]) -> Vec<Notice> {
        let mut out = vec![];
        let call_at = |i: usize| {
            let call = &self.calls[i];
            let observation = &graph.edges[call.observation];
            let from = call.method.clone().unwrap_or_else(|| observation.from.clone());
            (from, observation)
        };
        for &i in self.above_limit.get(seed).into_iter().flatten() {
            let (from, observation) = call_at(i);
            let text = &graph.nodes[&observation.to].label;
            out.push(declare::at_call(Notice::new(Id::AboveCandidateLimit), &from, &observation.to, text, &observation.evidence)
                .with("count", self.calls[i].count).with("candidates", self.above_candidates.get(&i).cloned().unwrap_or_default()));
        }
        let n = &graph.nodes[seed];
        let key = (n.language.clone(), n.label.rsplit([':', '.']).next().unwrap_or_default().to_owned());
        for (path, from, m) in self.macro_uses.get(&key).into_iter().flatten() {
            out.push(declare::macro_notice(from.as_deref(), path, m).with("name", key.1.as_str()));
        }
        for (i, function) in self.dynamic_uses.get(&key).into_iter().flatten() {
            let (from, observation) = call_at(*i);
            let text = &graph.nodes[&observation.to].label;
            out.push(declare::at_call(Notice::new(Id::DynamicAccess), &from, &observation.to, text, &observation.evidence)
                .with("function", function.as_str()).with("name", key.1.as_str()));
        }
        for node in left_out {
            out.push(Notice::new(Id::NodeLimit).with("node", node.as_str()).with("continue_from", vec![node.as_str()]));
        }
        out
    }
}

/// The order of the kinds: linked, possible by the type, possible homonym, name.
fn rank(u: &Use) -> usize {
    match (u.kind, u.basis) {
        ("linked", _) => 0,
        ("possible", Some("type")) => 1,
        ("possible", _) => 2,
        _ => 3,
    }
}
