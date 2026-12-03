//! Step 5b (RD-148): what "what does it call?" and "where is it used?" declare besides their links, from the
//! graph and from the facts each extractor reads at load (never recorded): the seals of a node or link (D7)
//! and the catalog notices (D1), each with its details by the graph's ids. The contract's `at_link`, `at_node`
//! and top `continue_from` come with the delivery of step 7. What a language writes (a macro, a `getattr`) is
//! known only by the facts its extractor gives; nothing here asks which language a file is.
use super::{
    v2::{Graph, Node},
    Evidence,
};
use crate::resolve::{MacroCall, Resolver};
use librarian_core::catalog::{Id, Notice, Seal};
use std::collections::{BTreeMap, BTreeSet};

/// The kinds of declaration a call may name (the extractors' candidate kinds for calls).
pub(crate) const CALLED: [&str; 6] = ["function", "method", "trait_method", "class", "struct", "variant"];

/// D7: the seals of a link, from its occurrence (step 3, RD-49): always a list, maybe empty.
pub(crate) fn occurrence_seals(graph: &Graph, occurrence: &str) -> Vec<Seal> {
    let Some(node) = graph.nodes.get(occurrence) else { return vec![] };
    let mut seals = vec![];
    if node.inside_lambda {
        seals.push(Seal::InsideLambda);
    }
    if node.order_dependent {
        seals.push(Seal::OrderDependentIdentity);
    }
    seals
}

/// D7: the seals of a node: a symbol whose identity depends on order (step 3, RD-110).
pub(crate) fn symbol_seals(graph: &Graph, id: &str) -> Vec<Seal> {
    graph.nodes.get(id).filter(|n| n.order_dependent).map_or(vec![], |_| vec![Seal::OrderDependentIdentity])
}

/// A notice about one written call: who writes it, the occurrence, its text and where.
pub(crate) fn at_call(notice: Notice, from: &str, occurrence: &str, text: &str, evidence: &Evidence) -> Notice {
    notice.with("from", from).with("occurrence", occurrence).with("text", text).with("path", evidence.path.as_str()).with("line", evidence.start_line)
}

/// The declarations a call may name, by language and written name (the label's last segment).
pub(crate) fn named_index(graph: &Graph) -> BTreeMap<(&str, &str), Vec<&str>> {
    let mut named: BTreeMap<(&str, &str), Vec<&str>> = BTreeMap::new();
    for (id, n) in &graph.nodes {
        if n.category == "symbol" && CALLED.contains(&n.kind.as_str()) {
            named.entry((&n.language, n.label.rsplit([':', '.']).next().unwrap_or_default())).or_default().push(id);
        }
    }
    named
}

/// A4: the declarations a call above the candidate limit may name. The graph keeps only how many, so they
/// are found again by the written name, among those the call's form reaches (as "where is it used?" does).
pub(crate) fn above_limit_candidates<'g>(graph: &'g Graph, resolver: &Resolver<'g>, named: &BTreeMap<(&'g str, &'g str), Vec<&'g str>>,
    observer: &str, occurrence: &str) -> Vec<&'g str> {
    let written = &graph.nodes[occurrence];
    let Some((_, name)) = crate::resolve::call_parts(&written.label) else { return vec![] };
    named.get(&(written.language.as_str(), name.as_str())).into_iter().flatten().copied().filter(|t| resolver.may_reach(observer, occurrence, t)).collect()
}

/// D3: `DYNAMIC_ACCESS` for a call the rule does not link to the project, when the file's facts say it is a
/// dynamic access written by name (`getattr` and the like), with the fixed string it names when there is one.
pub(crate) fn dynamic_access(resolver: &Resolver<'_>, written: &Node, from: &str, occurrence: &str, evidence: &Evidence) -> Option<Notice> {
    let facts = resolver.file_facts(&evidence.path)?;
    let (function, name) = facts.dynamic.get(&(evidence.start_byte, evidence.end_byte))?;
    let notice = at_call(Notice::new(Id::DynamicAccess), from, occurrence, &written.label, evidence).with("function", function.as_str());
    Some(match name {
        Some(name) => notice.with("name", name.as_str()),
        None => notice,
    })
}

/// D2: the declarations of each file, by span, to find the symbol that writes an invocation.
pub(crate) fn declared_by_path(graph: &Graph) -> BTreeMap<&str, Vec<(usize, usize, &str)>> {
    let mut by_path: BTreeMap<&str, Vec<(usize, usize, &str)>> = BTreeMap::new();
    for e in &graph.edges {
        if e.kind == "declares" && graph.nodes.get(&e.to).is_some_and(|n| n.category == "symbol") {
            by_path.entry(&e.evidence.path).or_default().push((e.evidence.start_byte, e.evidence.end_byte, &e.to));
        }
    }
    by_path
}

/// The innermost declaration of `spans` that holds `[start, end)`.
pub(crate) fn innermost<'g>(spans: &[(usize, usize, &'g str)], start: usize, end: usize) -> Option<&'g str> {
    spans.iter().filter(|(s, e, _)| *s <= start && end <= *e).min_by_key(|(s, e, _)| e - s).map(|(_, _, id)| *id)
}

/// D2: the names of the macros the project defines, over the facts of its files.
pub(crate) fn project_macros(graph: &Graph, resolver: &Resolver<'_>) -> BTreeSet<String> {
    graph.nodes.values().filter(|n| n.category == "source")
        .filter_map(|n| resolver.file_facts(&n.label))
        .flat_map(|f| f.macro_definitions.iter().cloned().collect::<Vec<_>>())
        .collect()
}

/// D2: `MACRO_NOT_EXPANDED` for a macro invocation, written by `from` when it is inside a declaration.
pub(crate) fn macro_notice(from: Option<&str>, path: &str, call: &MacroCall) -> Notice {
    let notice = Notice::new(Id::MacroNotExpanded);
    let notice = match from {
        Some(from) => notice.with("from", from),
        None => notice,
    };
    notice.with("macro", call.name.as_str()).with("path", path).with("line", call.line).with("calls", call.calls.clone())
}

/// D2: the macro invocations `caller` writes (the innermost declaration around them) that may hide a call:
/// a call written in their tokens, or a macro the project defines (its body may call the project). The
/// project's macros are read once per answer, and only when an invocation needs them.
pub(crate) fn unexpanded(graph: &Graph, resolver: &Resolver<'_>, by_path: &BTreeMap<&str, Vec<(usize, usize, &str)>>,
    defined: &mut Option<BTreeSet<String>>, caller: &str, place: &Evidence) -> Vec<Notice> {
    let Some(facts) = resolver.file_facts(&place.path) else { return vec![] };
    let spans = by_path.get(place.path.as_str()).map_or(&[][..], Vec::as_slice);
    let mut out = vec![];
    for call in &facts.macros {
        if call.start < place.start_byte || place.end_byte < call.end || innermost(spans, call.start, call.end) != Some(caller) {
            continue;
        }
        if call.calls.is_empty() && !defined.get_or_insert_with(|| project_macros(graph, resolver)).contains(&call.name) {
            continue;
        }
        out.push(macro_notice(Some(caller), &place.path, call));
    }
    out
}
