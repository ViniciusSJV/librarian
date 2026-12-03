//! Graph derived from verified snapshots. Syntax and name candidates are not type resolution.
use crate::{extractors::Occurrence, hash, Catalog, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub(crate) mod declare;
pub mod uses;
pub mod v2;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Node {
    pub id: String,
    pub kind: String,
    pub label: String,
    /// Occurrence whose written name matched more declarations than the profile links (G6):
    /// how many there were. No candidate edge is drawn for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ambiguous_candidates: Option<usize>,
    /// Step 2.3a (profile v9): on a receiver_type occurrence, the rule that gave the written type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_rule: Option<String>,
    /// Step 3 (profile v10): on a symbol, the SCIP descriptors of its identity (RD-47, RD-111).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,
    /// Step 3 (profile v10): on an occurrence, its identity relative to its owner (RD-50).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occurrence: Option<OccurrenceIdentity>,
    /// Step 3: the identity depends on order (RD-49, RD-114). Absent when false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub order_dependent: bool,
    /// Step 3: the occurrence is inside a lambda or closure; its owner is the function around it
    /// (RD-49). Absent when false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inside_lambda: bool,
    /// Step 4 (profile v11; RD-16, RD-131): on a symbol of test code, the criterion that marked it.
    /// Absent otherwise and before v11.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test_criterion: Option<String>,
}

/// Step 3: an occurrence's identity (RD-50; the shape of the contract's `OccurrenceId`). The
/// owner is given by its descriptors; with the language and the project key it is the owner's
/// whole identity. `order` counts, in byte order, the owner's occurrences with the same callee
/// text: calls of both kinds together, any other occurrence among those of its own kind.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct OccurrenceIdentity {
    pub owner: String,
    pub callee_text: String,
    pub order: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Evidence {
    pub source_id: String,
    pub path: String,
    pub source_sha256: String,
    pub start_byte: usize,
    pub end_byte: usize,
    pub start_line: usize,
    pub end_line: usize,
    pub excerpt_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Edge {
    pub from: String,
    pub to: String,
    pub kind: String,
    /// structural, syntax_only, or name_candidate (never compiler resolution).
    pub resolution: String,
    pub evidence: Evidence,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Graph {
    pub version: String,
    pub catalog_sha256: String,
    pub nodes: BTreeMap<String, Node>,
    pub edges: Vec<Edge>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Neighborhood {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub depth: usize,
    pub max_nodes: usize,
    pub max_edges: usize,
    pub truncated: bool,
    pub label_bytes_limit: usize,
    pub labels_truncated: usize,
}

impl Graph {
    pub fn build(catalog: &Catalog) -> Self {
        let mut graph = Self {
            version: catalog.registry.graph_version.into(),
            catalog_sha256: hash(
                &serde_json::to_vec(catalog.manifest()).expect("serializable manifest"),
            ),
            nodes: BTreeMap::new(),
            edges: vec![],
        };
        for source in catalog.sources.values() {
            graph.node(source.id.clone(), "source", source.path.clone());
        }
        for symbol in catalog.symbols.values() {
            graph.node(
                symbol.id.clone(),
                &symbol.kind,
                symbol.qualified_name.clone(),
            );
            let chunk = &catalog.chunks[&symbol.chunk_id];
            let evidence = evidence(catalog, &symbol.source_id, chunk.start_byte, chunk.end_byte);
            graph.edges.push(Edge {
                from: symbol.source_id.clone(),
                to: symbol.id.clone(),
                kind: "declares".into(),
                resolution: "structural".into(),
                evidence: evidence.clone(),
            });
            // Step 4 (RD-126): a file's module symbol (the extractor says which) owns only what nothing else holds; it is
            // never the container of a declaration.
            let file_module = |s: &crate::Symbol| {
                s.kind == "module" && catalog.registry.extractor(&catalog.sources[&s.source_id].language).is_some_and(|x| x.file_module())
            };
            if let Some(parent) = catalog
                .symbols
                .values()
                .filter(|s| s.source_id == symbol.source_id && s.id != symbol.id && !file_module(s))
                .filter(|s| {
                    let c = &catalog.chunks[&s.chunk_id];
                    c.start_byte <= chunk.start_byte && c.end_byte >= chunk.end_byte
                })
                .min_by_key(|s| {
                    let c = &catalog.chunks[&s.chunk_id];
                    c.end_byte - c.start_byte
                })
            {
                graph.edges.push(Edge {
                    from: parent.id.clone(),
                    to: symbol.id.clone(),
                    kind: "contains".into(),
                    resolution: "structural".into(),
                    evidence,
                });
            }
        }
        for source in catalog.sources.values() {
            let Some(extractor) = catalog.registry.extractor(&source.language) else {
                continue;
            };
            for found in extractor.observe(&catalog.snapshots[&source.id]) {
                let kinds = extractor.candidate_kinds_for(found.kind);
                let scope = Scope {
                    matched_only: extractor.matched_only().contains(&found.kind),
                    file_scoped: extractor.file_scoped().contains(&found.kind),
                };
                graph.occurrence(catalog, &source.id, found, kinds, catalog.registry.max_candidates, scope);
            }
        }
        if catalog.registry.identities() {
            graph.identities(catalog);
        }
        graph.edges.sort_by(|a, b| {
            (&a.from, &a.kind, &a.to, a.evidence.start_byte).cmp(&(
                &b.from,
                &b.kind,
                &b.to,
                b.evidence.start_byte,
            ))
        });
        graph.edges.dedup();
        graph
    }

    fn node(&mut self, id: String, kind: &str, label: String) {
        self.nodes.insert(
            id.clone(),
            Node {
                id,
                kind: kind.into(),
                label,
                ambiguous_candidates: None,
                type_rule: None,
                identity: None,
                occurrence: None,
                order_dependent: false,
                inside_lambda: false,
                test_criterion: None,
            },
        );
    }

    /// Step 3 (RD-49, RD-50, RD-114): each symbol's identity and marks, and each occurrence's
    /// identity relative to its owner, the order mark and the lambda mark.
    fn identities(&mut self, catalog: &Catalog) {
        for s in catalog.symbols.values() {
            if let Some(node) = self.nodes.get_mut(&s.id) {
                node.identity = s.identity.clone();
                node.order_dependent = s.order_dependent;
                node.test_criterion = s.test_criterion.clone();
            }
        }
        // Each occurrence is reached by one edge from its owner (`occurrence` below).
        let mut by_owner: BTreeMap<&str, Vec<(&str, &Evidence)>> = BTreeMap::new();
        for e in &self.edges {
            if catalog.symbols.contains_key(&e.from) && !catalog.symbols.contains_key(&e.to) && !catalog.sources.contains_key(&e.to) {
                by_owner.entry(&e.from).or_default().push((&e.to, &e.evidence));
            }
        }
        let mut spans: BTreeMap<&str, Vec<(usize, usize)>> = BTreeMap::new();
        let mut found = Vec::new();
        for (owner, mut list) in by_owner {
            list.sort_by(|a, b| (a.1.start_byte, a.1.end_byte, a.0).cmp(&(b.1.start_byte, b.1.end_byte, b.0)));
            let symbol = &catalog.symbols[owner];
            let source = &catalog.sources[&symbol.source_id];
            let Some(extractor) = catalog.registry.extractor(&source.language) else { continue };
            let lambdas = spans.entry(&symbol.source_id).or_insert_with(|| extractor.anonymous_spans(&catalog.snapshots[&symbol.source_id])).clone();
            let mut seen: BTreeMap<(String, String), Vec<usize>> = BTreeMap::new();
            for (id, ev) in list {
                let node = &self.nodes[id];
                let call = extractor.call_kinds().contains(&node.kind.as_str());
                let text = crate::identity::callee_text(&node.label, &source.language, call);
                let family = if call { "call".to_owned() } else { node.kind.clone() };
                let inside = lambdas.iter().any(|&(s, e)| s <= ev.start_byte && ev.end_byte <= e && (s, e) != (ev.start_byte, ev.end_byte));
                let group = seen.entry((family, text.clone())).or_default();
                group.push(found.len());
                found.push((id.to_owned(), OccurrenceIdentity { owner: symbol.identity.clone().unwrap_or_default(), callee_text: text, order: group.len() }, inside));
            }
            for group in seen.values().filter(|g| g.len() > 1) {
                for &i in group {
                    let id = found[i].0.clone();
                    self.nodes.get_mut(&id).expect("occurrence node").order_dependent = true;
                }
            }
        }
        for (id, identity, inside) in found {
            let node = self.nodes.get_mut(&id).expect("occurrence node");
            node.occurrence = Some(identity);
            node.inside_lambda = inside;
        }
    }

    /// Bidirectional navigation preserves directed edges. Source nodes are leaves,
    /// preventing file membership from flooding a neighborhood with unrelated symbols.
    pub fn neighborhood(
        &self,
        seed: &str,
        depth: usize,
        max_nodes: usize,
        max_edges: usize,
    ) -> Result<Neighborhood> {
        if !self.nodes.contains_key(seed)
            || depth > 3
            || !(1..=128).contains(&max_nodes)
            || !(1..=256).contains(&max_edges)
        {
            return Err(
                librarian_core::catalog::Notice::new(librarian_core::catalog::Id::InvalidRequest)
                    .with("check", "seed_or_limits").with("depth", "0..3").with("max_nodes", "1..128").with("max_edges", "1..256").into(),
            );
        }
        let mut adjacent: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for (i, e) in self.edges.iter().enumerate() {
            adjacent.entry(&e.from).or_default().push(i);
            adjacent.entry(&e.to).or_default().push(i);
        }
        let mut queue = VecDeque::from([(seed.to_owned(), 0)]);
        let mut seen = BTreeSet::from([seed.to_owned()]);
        let mut selected = BTreeSet::new();
        let mut truncated = false;
        while let Some((id, level)) = queue.pop_front() {
            if level >= depth || self.nodes[&id].kind == "source" {
                continue;
            }
            for index in adjacent.get(id.as_str()).into_iter().flatten() {
                let edge = &self.edges[*index];
                let neighbor = if edge.from == id {
                    &edge.to
                } else {
                    &edge.from
                };
                if (!seen.contains(neighbor) && seen.len() >= max_nodes)
                    || (!selected.contains(index) && selected.len() >= max_edges)
                {
                    truncated = true;
                    continue;
                }
                selected.insert(*index);
                if seen.insert(neighbor.clone()) {
                    queue.push_back((neighbor.clone(), level + 1));
                }
            }
        }
        let mut labels_truncated = 0;
        let nodes = seen
            .iter()
            .map(|id| {
                let mut node = self.nodes[id].clone();
                if node.label.len() > 256 {
                    let mut end = 256;
                    while !node.label.is_char_boundary(end) {
                        end -= 1;
                    }
                    node.label.truncate(end);
                    labels_truncated += 1;
                }
                node
            })
            .collect();
        Ok(Neighborhood {
            nodes,
            edges: selected
                .into_iter()
                .map(|i| self.edges[i].clone())
                .collect(),
            depth,
            max_nodes,
            max_edges,
            truncated,
            label_bytes_limit: 256,
            labels_truncated,
        })
    }

    pub fn verify(&self, catalog: &Catalog) -> Result<()> {
        if *self != Self::build(catalog) {
            return Err(librarian_core::catalog::Notice::new(librarian_core::catalog::Id::GraphMismatch).into());
        }
        Ok(())
    }
}

fn evidence(catalog: &Catalog, source_id: &str, start: usize, end: usize) -> Evidence {
    let s = &catalog.sources[source_id];
    let bytes = &catalog.snapshots[source_id];
    Evidence {
        source_id: source_id.into(),
        path: s.path.clone(),
        source_sha256: s.sha256.clone(),
        start_byte: start,
        end_byte: end,
        start_line: crate::line_at(bytes, start),
        end_line: crate::line_at(bytes, end.saturating_sub(1)),
        excerpt_sha256: hash(&bytes[start..end]),
    }
}

/// How an occurrence kind's written name is matched (v5).
struct Scope {
    /// Kept only when the name matches a declaration.
    matched_only: bool,
    /// The same file's top-level declaration, when there is one, is the only candidate.
    file_scoped: bool,
}

impl Graph {
    /// Attaches an extractor occurrence to its innermost declaration, with byte evidence.
    fn occurrence(
        &mut self,
        catalog: &Catalog,
        source_id: &str,
        found: Occurrence,
        candidate_kinds: &[&str],
        max_candidates: Option<usize>,
        scope: Scope,
    ) {
        let Occurrence {
            kind,
            start,
            end,
            candidate,
            label_end,
            rule,
        } = found;
        if start >= end {
            return;
        }
        // Name matches are navigational candidates, including ambiguities. Never a resolved call/type.
        // Equal names in other languages are not candidates: kinds are only comparable within one.
        let language = &catalog.sources[source_id].language;
        let matches: Vec<_> = candidate.as_ref().map_or_else(Vec::new, |name| {
            catalog
                .symbols_named(name)
                .into_iter()
                .filter(|s| candidate_kinds.contains(&s.kind.as_str()))
                .filter(|s| catalog.sources[&s.source_id].language == *language)
                .collect()
        });
        // A top-level declaration of the same file is what a module-scoped name means there.
        let top_level_here = |s: &&crate::Symbol| s.source_id == source_id && s.qualified_name == s.name;
        let matches = if scope.file_scoped && matches.iter().any(top_level_here) {
            matches.into_iter().filter(top_level_here).collect()
        } else {
            matches
        };
        if scope.matched_only && matches.is_empty() {
            return;
        }
        let owner = catalog
            .symbols
            .values()
            .filter(|s| s.source_id == source_id)
            .filter(|s| {
                let c = &catalog.chunks[&s.chunk_id];
                c.start_byte <= start && c.end_byte >= end
            })
            .min_by_key(|s| {
                let c = &catalog.chunks[&s.chunk_id];
                c.end_byte - c.start_byte
            });
        let Some(owner) = owner else { return };
        let id = format!("{source_id}:occurrence:{kind}:{start}:{end}");
        let label_end = label_end.map_or(end, |e| e.clamp(start + 1, end));
        let label =
            String::from_utf8_lossy(&catalog.snapshots[source_id][start..label_end]).into_owned();
        self.node(id.clone(), kind, label);
        self.nodes.get_mut(&id).expect("node just added").type_rule = rule.map(str::to_owned);
        let proof = evidence(catalog, source_id, start, end);
        self.edges.push(Edge {
            from: owner.id.clone(),
            to: id.clone(),
            kind: kind.into(),
            resolution: "syntax_only".into(),
            evidence: proof.clone(),
        });
        if candidate.is_some() {
            // Too many homonyms is noise, not navigation: the count is kept, no edge is drawn.
            if max_candidates.is_some_and(|max| matches.len() > max) {
                self.nodes.get_mut(&id).expect("node just added").ambiguous_candidates = Some(matches.len());
                return;
            }
            for symbol in matches {
                self.edges.push(Edge {
                    from: id.clone(),
                    to: symbol.id.clone(),
                    kind: "name_candidate".into(),
                    resolution: "name_candidate".into(),
                    evidence: proof.clone(),
                });
            }
        }
    }
}
