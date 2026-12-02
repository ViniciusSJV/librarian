//! Steps 2 and 3 of the road to investigation: the operation inventory. The graph is walked
//! for operations worth asking about, each found by a declared rule over written names: a
//! database call, a lazy relationship read, math, files, network, a lock, a module write. And
//! the loops they sit in, directly or through a chain of calls. Nothing here says an operation
//! is slow or a cause: being inside a loop is structure; how often and how long needs a
//! measurement.
use crate::resolve::{matching_open, trailing_ident, Resolution, Resolver};
pub use crate::resolve::call_parts;
use crate::{
    graph::{v2, Evidence},
    hash, Catalog, Result,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub const VERSION: &str = "operation-inventory-v1";
/// How many calls a chain from a loop follows to reach an operation.
pub const MAX_CHAIN: usize = 6;

/// Rules of one project, or the built-in ones. Each finds operations by written names only.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleSet {
    #[serde(default)]
    pub rules: Vec<Rule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    /// What the operation is, as the report groups it: database, math, file, network...
    pub operation: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// Only occurrences in this language; absent, every language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(flatten)]
    pub matcher: Matcher,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "match", rename_all = "snake_case", deny_unknown_fields)]
pub enum Matcher {
    /// A call whose written name is one of `names`. With `receivers`, the name written just
    /// before it (`session` in `self.session.exec(...)`, `File` in `File::open`) must be one of
    /// them; `""` stands for a call with no receiver (`open(...)`).
    Call {
        names: Vec<String>,
        #[serde(default)]
        receivers: Vec<String>,
    },
    /// A read or write of a field whose declaration calls one of `calls` (`Relationship(...)`).
    FieldDeclaredWith { calls: Vec<String> },
    /// A write of a module name (`global x; x = ...`, `x[k] = v`).
    ModuleWrite {},
    /// `x in name` where the declaration binds `name` only to lists (`name = [...]`), never
    /// as a parameter or otherwise: each test walks the list (profile v6).
    ListMembership {},
}

/// Generic rules by language: what a name says in any project. Database rules depend on the
/// project's libraries and come from its own rules.
const BUILTIN: &str = r#"{ "rules": [
  { "id": "math.call", "operation": "math", "description": "Função matemática da biblioteca padrão",
    "match": "call", "names": ["sqrt", "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "radians", "degrees", "hypot", "exp", "log", "pow"],
    "receivers": ["", "math", "np", "numpy"], "language": "python" },
  { "id": "math.method", "operation": "math", "description": "Método matemático de número",
    "match": "call", "names": ["sqrt", "powi", "powf", "sin", "cos", "tan", "asin", "acos", "atan2", "hypot", "exp", "ln", "abs"], "language": "rust" },
  { "id": "file.open", "operation": "file", "description": "Abre ou lê arquivo",
    "match": "call", "names": ["open", "read_text", "write_text", "read_bytes", "write_bytes"], "language": "python" },
  { "id": "file.fs", "operation": "file", "description": "Abre ou lê arquivo",
    "match": "call", "names": ["open", "create", "read_to_string", "read", "write"], "receivers": ["File", "fs"], "language": "rust" },
  { "id": "network.http", "operation": "network", "description": "Requisição HTTP",
    "match": "call", "names": ["get", "post", "put", "patch", "delete", "request"], "receivers": ["requests", "httpx", "client"], "language": "python" },
  { "id": "network.urlopen", "operation": "network", "description": "Abre uma URL",
    "match": "call", "names": ["urlopen"], "language": "python" },
  { "id": "process.sleep", "operation": "sleep", "description": "Espera parada",
    "match": "call", "names": ["sleep"], "receivers": ["time", "asyncio", "thread", ""] },
  { "id": "process.subprocess", "operation": "process", "description": "Processo externo",
    "match": "call", "names": ["run", "Popen", "check_output", "check_call", "call"], "receivers": ["subprocess"], "language": "python" },
  { "id": "lock.python", "operation": "lock", "description": "Cria ou toma uma trava",
    "match": "call", "names": ["Lock", "RLock", "Semaphore", "BoundedSemaphore", "acquire"], "language": "python" },
  { "id": "lock.rust", "operation": "lock", "description": "Toma uma trava",
    "match": "call", "names": ["lock"], "language": "rust" },
  { "id": "state.module_write", "operation": "state", "description": "Escreve um nome do módulo",
    "match": "module_write" },
  { "id": "collection.list_membership", "operation": "list_scan", "description": "Procura com in numa lista: percorre a lista",
    "match": "list_membership", "language": "python" }
] }"#;

pub fn builtin() -> RuleSet {
    serde_json::from_str(BUILTIN).expect("built-in rules parse")
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Inventory {
    pub version: String,
    pub profile: String,
    pub graph_version: String,
    pub catalog_sha256: String,
    /// Every rule applied, where it came from and how many operations it found.
    pub rules: Vec<RuleSummary>,
    pub operations: Vec<Operation>,
    /// The declarations that hold operations, with the calls between them.
    pub symbols: Vec<SymbolOperations>,
    /// Loops with an operation inside, directly or through calls, or with a loop inside.
    pub loops: Vec<LoopFinding>,
    /// Loops with none of that, counted, not listed.
    pub loops_without_operations: usize,
    /// Calls that no rule matched: outside the inventory, counted.
    pub calls_unmatched: usize,
    /// Where each declaration named above is (with operations, with loops or a step of a
    /// chain), so that a measure taken at a line can be put next to the declaration that holds it.
    pub declarations: Vec<Place>,
    pub limits: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Place {
    pub symbol: String,
    pub name: String,
    pub path: String,
    pub line: usize,
    pub end_line: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct RuleSummary {
    pub id: String,
    pub operation: String,
    pub description: String,
    /// builtin or project.
    pub source: String,
    pub operations: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Operation {
    /// `op:` plus the hash of the occurrence and the rule: stable for the same edition.
    pub id: String,
    pub operation: String,
    pub rule: String,
    /// The declaration whose body writes it.
    pub symbol: String,
    pub symbol_name: String,
    pub path: String,
    pub line: usize,
    pub end_line: usize,
    /// The written text, at most 160 bytes.
    pub text: String,
    pub occurrence: String,
    pub occurrence_kind: String,
    /// For a field or module rule: the declarations the written name matched, all candidates.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub through: Vec<String>,
    /// For a list rule: the lines where the declaration binds the searched name to a list.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub bound_lines: Vec<usize>,
    /// Whether it is inside a loop of its own declaration.
    pub in_loop: bool,
    pub evidence: Evidence,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SymbolOperations {
    pub symbol: String,
    pub name: String,
    pub path: String,
    pub line: usize,
    /// Operation ids, in the order written.
    pub operations: Vec<String>,
    /// Declarations with operations that this one calls (only calls followed without
    /// homonyms), and those that call it.
    pub calls: Vec<String>,
    pub called_by: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LoopFinding {
    pub occurrence: String,
    pub symbol: String,
    pub symbol_name: String,
    pub path: String,
    pub line: usize,
    pub end_line: usize,
    /// The loop's head (`for d in deliveries`).
    pub head: String,
    /// Loops of the same declaration around this one.
    pub nesting: usize,
    /// Loops of the same declaration inside this one.
    pub inner_loops: usize,
    /// Operations written inside the loop itself.
    pub direct: Vec<String>,
    /// Operations reached through calls written inside the loop.
    pub through_calls: Vec<Chain>,
    /// Loops of other declarations reached through calls written inside the loop: a loop in
    /// a loop through a chain.
    pub loops_through_calls: Vec<LoopChain>,
    /// Names called more than once inside the loop, with the lines.
    pub repeated_calls: Vec<Repeated>,
    /// Calls inside the loop not followed because their name matches several declarations.
    pub unfollowed: Vec<Unfollowed>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Chain {
    pub operation: String,
    /// From the loop's declaration to the one that holds the operation.
    pub steps: Vec<Step>,
    /// Whether the operation is also inside a loop of its own declaration: a loop in a loop.
    pub inner_loop: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct LoopChain {
    pub occurrence: String,
    pub head: String,
    pub path: String,
    pub line: usize,
    pub end_line: usize,
    pub steps: Vec<Step>,
    /// The reached loop iterates a parameter, and the call inside the outer loop passes it
    /// something that does not change from one turn to the next: the whole collection is
    /// walked again at every turn (step 3b; one call away only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whole_each_turn: Option<WholeEachTurn>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct WholeEachTurn {
    /// The parameter the reached loop iterates.
    pub parameter: String,
    /// What the call passes for it, as written.
    pub argument: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Step {
    pub from: String,
    pub to: String,
    pub to_name: String,
    pub text: String,
    pub path: String,
    pub line: usize,
    /// unique or receiver, as in "what does it call?"; with several homonyms, type (the
    /// receiver's written type), trait_default (the default of a trait that type implements) or
    /// trait (a candidate: one of the implementations of one trait's method).
    pub resolution: String,
    /// With type or trait_default: the receiver's written type that chose the target (`child`
    /// in `Vec<Object>` gives Object). A trait's default reached this way runs for that type.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub receiver_types: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Repeated {
    pub name: String,
    pub lines: Vec<usize>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Unfollowed {
    pub text: String,
    pub line: usize,
    pub candidates: usize,
}

const LIMITS: &[&str] = &[
    "Operations are found by rules declared over written names; what no rule covers is left out and counted (calls_unmatched).",
    "An operation inside a loop is structure: it does not say how many times the loop runs, nor how long the operation takes. That needs a measure.",
    "Chains follow calls without homonyms (unique or of the receiver itself) and, in Rust, with homonyms: by the receiver's written type (type), by the default method of a trait that type implements (trait_default) or, without a written type, by every implementation when all the homonyms belong to the same trait (trait, candidates). Up to 6 calls; a declaration enters once per call that reaches it, and a chain does not go back to one of its declarations. The others are listed in unfollowed.",
    "Receivers are not resolved by inference: in Python, `session` is the name written before the call; in Rust, the type counts only when it is written (annotation, self in the impl, T::f, a field or variant declared in the same file).",
    "A field found by field_declared_with matches by name every same-named field the rule marked (through).",
    "\"Walks it whole each turn\" looks only one call away: the loop reached iterates a parameter, and the written argument uses nothing assigned inside the outer loop. It does not know the size of the collection.",
    "A list lookup (list_membership) needs the function to bind the name only to lists written as lists ([...], a comprehension, list(), sorted()); a list that arrives as a parameter or from another call is not seen.",
];

/// Indexes over the v2 graph, built once.
struct Index<'g> {
    graph: &'g v2::Graph,
    observed: BTreeMap<&'g str, Vec<&'g v2::Edge>>,
    candidates: BTreeMap<&'g str, Vec<&'g str>>,
    parent: BTreeMap<&'g str, &'g str>,
    declared: BTreeMap<&'g str, &'g Evidence>,
}

impl<'g> Index<'g> {
    fn new(graph: &'g v2::Graph) -> Self {
        let mut index = Self { graph, observed: BTreeMap::new(), candidates: BTreeMap::new(), parent: BTreeMap::new(), declared: BTreeMap::new() };
        for e in &graph.edges {
            match e.kind.as_str() {
                "observes" => index.observed.entry(&e.from).or_default().push(e),
                "name_candidate" => index.candidates.entry(&e.from).or_default().push(&e.to),
                "contains" => {
                    index.parent.insert(&e.to, &e.from);
                }
                "declares" => {
                    index.declared.insert(&e.to, &e.evidence);
                }
                _ => {}
            }
        }
        index
    }

    fn label(&self, id: &str) -> &'g str {
        &self.graph.nodes[id].label
    }

    fn kind(&self, id: &str) -> &'g str {
        &self.graph.nodes[id].kind
    }

    fn place(&self, symbol: &str) -> (String, usize) {
        self.declared.get(symbol).map_or((String::new(), 0), |e| (e.path.clone(), e.start_line))
    }
}


/// A step for the terminal: `name (path:line)`, and how it was followed when not by a unique
/// name (`[type]`, `[trait default]`, `[one of the implementations]`).
fn step_text(s: &Step) -> String {
    let how = match s.resolution.as_str() {
        "type" => " [type]",
        "trait_default" => " [trait default]",
        "trait" => " [one of the implementations]",
        _ => "",
    };
    format!("{}{how} ({}:{})", s.to_name, s.path, s.line)
}

fn short(text: &str) -> String {
    let mut end = text.len().min(160);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}

fn inside(outer: &Evidence, inner: &Evidence) -> bool {
    outer.source_id == inner.source_id && outer.start_byte <= inner.start_byte && inner.end_byte <= outer.end_byte
}

/// Checks a project's rules: ids unique and not built-in, names present.
pub fn check(rules: &RuleSet, builtin: &RuleSet) -> Result<()> {
    let mut seen: BTreeSet<&str> = builtin.rules.iter().map(|r| r.id.as_str()).collect();
    for rule in &rules.rules {
        if rule.id.trim().is_empty() || rule.operation.trim().is_empty() {
            return Err(librarian_core::catalog::Notice::new(librarian_core::catalog::Id::InventoryRulesInvalid).with("check", "rule_without_id_or_operation").into());
        }
        if !seen.insert(&rule.id) {
            return Err(librarian_core::catalog::Notice::new(librarian_core::catalog::Id::InventoryRulesInvalid).with("check", "rule_repeated").with("rule", rule.id.as_str()).into());
        }
        let empty = match &rule.matcher {
            Matcher::Call { names, .. } => names.is_empty(),
            Matcher::FieldDeclaredWith { calls } => calls.is_empty(),
            Matcher::ModuleWrite {} | Matcher::ListMembership {} => false,
        };
        if empty {
            return Err(librarian_core::catalog::Notice::new(librarian_core::catalog::Id::InventoryRulesInvalid).with("check", "rule_matches_no_name").with("rule", rule.id.as_str()).into());
        }
    }
    Ok(())
}

/// The inventory of an edition with the built-in rules and the project's own.
pub fn inventory(catalog: &Catalog, project: &RuleSet) -> Result<Inventory> {
    let builtin = builtin();
    check(project, &builtin)?;
    let graph = v2::Graph::build(catalog);
    let index = Index::new(&graph);
    let syntax = catalog.call_syntax();
    let rules: Vec<(&Rule, &str)> = builtin.rules.iter().map(|r| (r, "builtin")).chain(project.rules.iter().map(|r| (r, "project"))).collect();

    // Fields whose declaration calls what a field rule names, by rule.
    let field_rules: Vec<(usize, BTreeSet<&str>)> = rules
        .iter()
        .enumerate()
        .filter_map(|(i, (rule, _))| match &rule.matcher {
            Matcher::FieldDeclaredWith { calls } => {
                let fields = catalog
                    .symbols()
                    .values()
                    .filter(|s| s.kind == "field")
                    .filter(|s| {
                        index.observed.get(s.id.as_str()).into_iter().flatten().any(|e| {
                            index.kind(&e.to) == "call_observed" && call_parts(index.label(&e.to)).is_some_and(|(_, n)| calls.contains(&n))
                        })
                    })
                    .map(|s| s.id.as_str())
                    .collect();
                Some((i, fields))
            }
            _ => None,
        })
        .collect();

    // Loops by declaration, to tell whether an occurrence is inside one. A loop's iterable
    // (`for x in f()`, `[g(x) for x in f()]`) runs once: what is written there does not repeat.
    let mut loops_of: BTreeMap<&str, Vec<&v2::Edge>> = BTreeMap::new();
    let mut iterable_of: BTreeMap<&str, &v2::Edge> = BTreeMap::new();
    for (symbol, edges) in &index.observed {
        let loops: Vec<&v2::Edge> = edges.iter().filter(|e| index.kind(&e.to) == "loop").copied().collect();
        for iterable in edges.iter().filter(|e| index.kind(&e.to) == "loop_iterable") {
            // Its loop is the innermost one that contains it.
            if let Some(owner) = loops.iter().filter(|l| inside(&l.evidence, &iterable.evidence)).min_by_key(|l| l.evidence.end_byte - l.evidence.start_byte) {
                iterable_of.insert(&owner.to, iterable);
            }
        }
        if !loops.is_empty() {
            loops_of.insert(symbol, loops);
        }
    }
    let repeats = |l: &v2::Edge, evidence: &Evidence| {
        inside(&l.evidence, evidence) && l.evidence != *evidence && !iterable_of.get(l.to.as_str()).is_some_and(|it| inside(&it.evidence, evidence))
    };
    // Occurrences of one kind in a declaration, in the order written.
    let owned = |symbol: &str, kinds: &[&str]| -> Vec<&v2::Edge> {
        let mut found: Vec<&v2::Edge> = index.observed.get(symbol).into_iter().flatten().filter(|e| kinds.contains(&index.kind(&e.to))).copied().collect();
        found.sort_by_key(|e| e.evidence.start_byte);
        found
    };
    let in_loop = |symbol: &str, evidence: &Evidence| loops_of.get(symbol).into_iter().flatten().any(|l| repeats(l, evidence));

    let mut operations = vec![];
    let mut counts = vec![0usize; rules.len()];
    let mut calls_unmatched = 0;
    for (symbol, edges) in &index.observed {
        if graph.nodes[*symbol].category != "symbol" {
            continue;
        }
        let language = graph.nodes[*symbol].language.as_str();
        let call_kinds = syntax.languages.get(language).map(|(k, _)| k.clone()).unwrap_or_default();
        for edge in edges {
            let occurrence = edge.to.as_str();
            let kind = index.kind(occurrence);
            let text = index.label(occurrence);
            let is_call = call_kinds.contains(&kind);
            let parts = is_call.then(|| call_parts(text)).flatten();
            let mut matched = false;
            for (i, (rule, _)) in rules.iter().enumerate() {
                if rule.language.as_deref().is_some_and(|l| l != language) {
                    continue;
                }
                let mut bound_lines = vec![];
                let through: Option<Vec<String>> = match &rule.matcher {
                    Matcher::ListMembership {} if kind == "membership" => {
                        // The searched name is the one after `in`; the extractor records only a plain name there.
                        let name = trailing_ident(text.trim_end());
                        let named = |kinds: &[&str]| -> Vec<&v2::Edge> { owned(symbol, kinds).into_iter().filter(|e| Some(index.label(&e.to)) == name).collect() };
                        let lists = named(&["list_binding"]);
                        // Every binding of the name is one of its list bindings, and it is no parameter.
                        let only_lists = named(&["local_binding"]).iter().all(|b| lists.iter().any(|l| l.evidence.start_byte == b.evidence.start_byte))
                            && named(&["parameter", "keyword_parameter"]).is_empty();
                        bound_lines = lists.iter().map(|l| l.evidence.start_line).collect();
                        (!lists.is_empty() && only_lists).then(Vec::new)
                    }
                    Matcher::Call { names, receivers } => parts.as_ref().and_then(|(receiver, name)| {
                        (names.contains(name) && (receivers.is_empty() || receivers.contains(receiver))).then(Vec::new)
                    }),
                    Matcher::FieldDeclaredWith { .. } if kind == "attribute_access" => {
                        let fields = &field_rules.iter().find(|(r, _)| *r == i).expect("field rule indexed").1;
                        let hit: Vec<String> = index.candidates.get(occurrence).into_iter().flatten().filter(|c| fields.contains(**c)).map(|c| c.to_string()).collect();
                        (!hit.is_empty()).then_some(hit)
                    }
                    Matcher::ModuleWrite {} if kind == "name_write" => {
                        let hit: Vec<String> = index.candidates.get(occurrence).into_iter().flatten().map(|c| c.to_string()).collect();
                        (!hit.is_empty()).then_some(hit)
                    }
                    _ => None,
                };
                let Some(through) = through else { continue };
                matched = true;
                counts[i] += 1;
                let (path, line) = (edge.evidence.path.clone(), edge.evidence.start_line);
                let id = format!("op:{}", &hash(format!("{occurrence}|{}", rule.id).as_bytes())[..16]);
                operations.push(Operation {
                    id,
                    operation: rule.operation.clone(),
                    rule: rule.id.clone(),
                    symbol: symbol.to_string(),
                    symbol_name: index.label(symbol).to_owned(),
                    path,
                    line,
                    end_line: edge.evidence.end_line,
                    text: short(text),
                    occurrence: occurrence.to_owned(),
                    occurrence_kind: kind.to_owned(),
                    through,
                    bound_lines,
                    in_loop: in_loop(symbol, &edge.evidence),
                    evidence: edge.evidence.clone(),
                });
            }
            if is_call && !matched {
                calls_unmatched += 1;
            }
        }
    }
    operations.sort_by(|a, b| (&a.path, a.evidence.start_byte, &a.rule).cmp(&(&b.path, b.evidence.start_byte, &b.rule)));

    // Calls followed by the one rule of "what does it call?" (graph::resolve): without
    // homonyms, by the receiver's own call, by its written type, or to every implementation of
    // one trait's method. Every target is followed, one or several.
    let resolver = Resolver::new(&graph, &syntax);
    let receiver_type = |symbol: &str, occurrence: &str| -> Vec<String> { resolver.receiver_types(symbol, occurrence) };
    let follow = |symbol: &str, occurrence: &str| -> std::result::Result<Vec<(String, &'static str)>, usize> {
        // Step 2.3b (DEC-40): a decorator's call runs when the `def` runs, not when the decorated
        // declaration does; the walk never goes into it.
        if resolver.decorates(occurrence) {
            return Ok(vec![]);
        }
        match resolver.resolve(symbol, occurrence, None) {
            // Step 2.3a (DEC-39): an instantiation goes on in the `__init__` the class declares,
            // never in the class's body; a struct or a variant has no body to follow.
            Resolution::Linked(how, targets) => Ok(targets
                .into_iter()
                .filter_map(|t| match crate::resolve::INSTANTIATED.contains(&graph.nodes[t].kind.as_str()) {
                    true => resolver.instance_entry(t),
                    false => Some(t),
                })
                .map(|t| (t.to_owned(), how.as_str()))
                .collect()),
            Resolution::Homonym(candidates) => Err(candidates.len()),
            Resolution::Overrides(candidates) => Err(candidates.len()),
            Resolution::AboveLimit(_) | Resolution::NoCandidate | Resolution::OutOfChain | Resolution::RuledOut(_) => Err(0),
        }
    };
    let calls_of = |symbol: &str| -> Vec<&v2::Edge> {
        let language = &graph.nodes[symbol].language;
        let kinds = syntax.languages.get(language).map(|(k, _)| k.clone()).unwrap_or_default();
        index.observed.get(symbol).into_iter().flatten().filter(|e| kinds.contains(&index.kind(&e.to))).copied().collect()
    };

    let mut by_symbol: BTreeMap<&str, Vec<&Operation>> = BTreeMap::new();
    for op in &operations {
        by_symbol.entry(op.symbol.as_str()).or_default().push(op);
    }
    let mut symbols: Vec<SymbolOperations> = by_symbol
        .iter()
        .map(|(symbol, ops)| {
            let (path, line) = index.place(symbol);
            let mut calls: Vec<String> = calls_of(symbol)
                .iter()
                .filter_map(|e| follow(symbol, &e.to).ok())
                .flatten()
                .map(|(to, _)| to)
                .filter(|to| by_symbol.contains_key(to.as_str()) && to != symbol)
                .collect();
            calls.sort();
            calls.dedup();
            SymbolOperations { symbol: symbol.to_string(), name: index.label(symbol).to_owned(), path, line, operations: ops.iter().map(|o| o.id.clone()).collect(), calls, called_by: vec![] }
        })
        .collect();
    let callers: Vec<(String, String)> = symbols.iter().flat_map(|s| s.calls.iter().map(|c| (c.clone(), s.symbol.clone()))).collect();
    for s in &mut symbols {
        s.called_by = callers.iter().filter(|(to, _)| *to == s.symbol).map(|(_, from)| from.clone()).collect();
    }

    // Step 3: what each loop holds, directly or through calls.
    let mut loops = vec![];
    let mut loops_without_operations = 0;
    for (symbol, symbol_loops) in &loops_of {
        if graph.nodes[*symbol].category != "symbol" {
            continue;
        }
        let calls = calls_of(symbol);
        for l in symbol_loops {
            let nesting = symbol_loops.iter().filter(|o| o.to != l.to && repeats(o, &l.evidence)).count();
            let inner_loops = symbol_loops.iter().filter(|o| o.to != l.to && repeats(l, &o.evidence)).count();
            let direct: Vec<String> = by_symbol.get(symbol).into_iter().flatten().filter(|o| repeats(l, &o.evidence)).map(|o| o.id.clone()).collect();
            let inner_calls: Vec<&&v2::Edge> = calls.iter().filter(|c| repeats(l, &c.evidence)).collect();
            let mut through_calls = vec![];
            let mut loops_through_calls: Vec<LoopChain> = vec![];
            let mut unfollowed = vec![];
            let mut repeated: BTreeMap<String, Vec<usize>> = BTreeMap::new();
            for call in &inner_calls {
                if let Some((_, name)) = call_parts(index.label(&call.to)) {
                    repeated.entry(name).or_default().push(call.evidence.start_line);
                }
                match follow(symbol, &call.to) {
                    Ok(targets) => for (to, resolution) in targets {
                        let first = step(&index, symbol, &to, call, resolution, &receiver_type);
                        let (chains, mut reached) = reach(&index, &by_symbol, &loops_of, &follow, &calls_of, &receiver_type, first, &in_loop);
                        // Step 3b, one call away: the reached loop walks a parameter, and what the call
                        // passes for it does not change from one turn of this loop to the next.
                        let changing: BTreeSet<&str> = owned(symbol, &["local_binding"]).into_iter().filter(|b| repeats(l, &b.evidence)).map(|b| index.label(&b.to)).collect();
                        let arguments = arguments(catalog, call, index.label(&call.to));
                        for r in reached.iter_mut().filter(|r| r.steps.len() == 1) {
                            let Some(iterable) = iterable_of.get(r.occurrence.as_str()).map(|it| index.label(&it.to).trim()) else { continue };
                            let parameters = owned(&to, &["parameter", "keyword_parameter"]);
                            let Some(at) = parameters.iter().position(|p| index.label(&p.to) == iterable) else { continue };
                            let positional = index.kind(&parameters[at].to) == "parameter";
                            // A method called on a receiver fills `self` (or `cls`) without an argument.
                            let skip = usize::from(call_parts(index.label(&call.to)).is_some_and(|(receiver, _)| !receiver.is_empty())
                                && parameters.first().is_some_and(|p| matches!(index.label(&p.to), "self" | "cls")));
                            let argument = arguments.iter().find(|(name, _)| name.as_deref() == Some(iterable)).or_else(|| {
                                positional.then(|| at.checked_sub(skip)).flatten().and_then(|k| arguments.iter().filter(|(name, _)| name.is_none()).nth(k))
                            });
                            if let Some((_, argument)) = argument {
                                if !names_in(argument).iter().any(|n| changing.contains(n)) {
                                    r.whole_each_turn = Some(WholeEachTurn { parameter: iterable.to_owned(), argument: short(argument) });
                                }
                            }
                        }
                        through_calls.extend(chains);
                        loops_through_calls.extend(reached);
                    }
                    Err(candidates) if candidates > 1 => unfollowed.push(Unfollowed { text: short(index.label(&call.to)), line: call.evidence.start_line, candidates }),
                    Err(_) => {}
                }
            }
            // One chain per operation and per call that enters its declaration from another
            // one (a call written in this loop counts once): the shortest, then the first written.
            let entered = |steps: &[Step]| match steps {
                [_] => None,
                [.., last] => Some((last.path.clone(), last.line)),
                [] => None,
            };
            let mut seen = BTreeSet::new();
            through_calls.sort_by_key(|c: &Chain| c.steps.len());
            through_calls.retain(|c| seen.insert((c.operation.clone(), entered(&c.steps))));
            // A call site that walks the whole collection each turn wins over one that does not.
            loops_through_calls.sort_by_key(|c| (c.steps.len(), c.whole_each_turn.is_none()));
            loops_through_calls.retain(|c| seen.insert((c.occurrence.clone(), entered(&c.steps))));
            let repeated_calls: Vec<Repeated> = repeated
                .into_iter()
                .filter(|(_, lines)| lines.len() > 1)
                .map(|(name, mut lines)| {
                    lines.sort();
                    Repeated { name, lines }
                })
                .collect();
            if direct.is_empty() && through_calls.is_empty() && loops_through_calls.is_empty() && inner_loops == 0 {
                loops_without_operations += 1;
                continue;
            }
            loops.push(LoopFinding {
                occurrence: l.to.clone(),
                symbol: symbol.to_string(),
                symbol_name: index.label(symbol).to_owned(),
                path: l.evidence.path.clone(),
                line: l.evidence.start_line,
                end_line: l.evidence.end_line,
                head: short(index.label(&l.to)),
                nesting,
                inner_loops,
                direct,
                through_calls,
                loops_through_calls,
                repeated_calls,
                unfollowed,
            });
        }
    }
    loops.sort_by(|a, b| (&a.path, a.line, &a.occurrence).cmp(&(&b.path, b.line, &b.occurrence)));

    let named: BTreeSet<&str> = symbols
        .iter()
        .map(|s| s.symbol.as_str())
        .chain(loops.iter().flat_map(|l| {
            let steps = l.through_calls.iter().flat_map(|c| &c.steps).chain(l.loops_through_calls.iter().flat_map(|c| &c.steps));
            std::iter::once(l.symbol.as_str()).chain(steps.map(|s| s.to.as_str()))
        }))
        .collect();
    let declarations: Vec<Place> = named
        .into_iter()
        .filter_map(|s| {
            let evidence = index.declared.get(s)?;
            Some(Place { symbol: s.to_owned(), name: index.label(s).to_owned(), path: evidence.path.clone(), line: evidence.start_line, end_line: evidence.end_line })
        })
        .collect();

    Ok(Inventory {
        version: VERSION.into(),
        profile: catalog.manifest().extractor.clone(),
        graph_version: graph.derived_from.clone(),
        catalog_sha256: graph.catalog_sha256.clone(),
        rules: rules
            .iter()
            .zip(counts)
            .map(|((rule, source), operations)| RuleSummary {
                id: rule.id.clone(),
                operation: rule.operation.clone(),
                description: rule.description.clone(),
                source: source.to_string(),
                operations,
            })
            .collect(),
        operations,
        symbols,
        loops,
        loops_without_operations,
        calls_unmatched,
        declarations,
        limits: LIMITS.iter().map(|l| l.to_string()).collect(),
    })
}

/// The inventory as text for a terminal: operations by declaration, then the loops, each
/// with `path:line` to navigate.
pub fn summary(inventory: &Inventory) -> String {
    use std::fmt::Write;
    let ops: BTreeMap<&str, &Operation> = inventory.operations.iter().map(|o| (o.id.as_str(), o)).collect();
    let names: BTreeMap<&str, &str> = inventory.symbols.iter().map(|s| (s.symbol.as_str(), s.name.as_str())).collect();
    // Written text on one line: a call can span several.
    let line = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = String::new();
    let _ = writeln!(out, "Operations: {} in {} declarations; loops with an operation: {} (without: {}); calls without a rule: {}",
        inventory.operations.len(), inventory.symbols.len(), inventory.loops.len(), inventory.loops_without_operations, inventory.calls_unmatched);
    for s in &inventory.symbols {
        let _ = writeln!(out, "\n{}  {}:{}", s.name, s.path, s.line);
        for id in &s.operations {
            let o = ops[id.as_str()];
            let _ = writeln!(out, "  {:<9} {:<22} {}:{}  {}{}", o.operation, o.rule, o.path, o.line, line(&o.text),
                if o.in_loop { "  [in a loop]" } else { "" });
        }
        if !s.calls.is_empty() {
            let _ = writeln!(out, "  calls: {}", s.calls.iter().map(|c| names.get(c.as_str()).copied().unwrap_or(c)).collect::<Vec<_>>().join(", "));
        }
        if !s.called_by.is_empty() {
            let _ = writeln!(out, "  called by: {}", s.called_by.iter().map(|c| names.get(c.as_str()).copied().unwrap_or(c)).collect::<Vec<_>>().join(", "));
        }
    }
    if !inventory.loops.is_empty() {
        let _ = writeln!(out, "\nLoops");
    }
    for l in &inventory.loops {
        let _ = writeln!(out, "\n{}  {}:{}–{}  {}{}", l.symbol_name, l.path, l.line, l.end_line, line(&l.head),
            match (l.nesting, l.inner_loops) {
                (0, 0) => String::new(),
                (n, i) => format!("  [inside {n} loop(s); {i} loop(s) inside]"),
            });
        for id in &l.direct {
            let o = ops[id.as_str()];
            let bound = if o.bound_lines.is_empty() { String::new() } else {
                format!("  (list assigned at line {})", o.bound_lines.iter().map(usize::to_string).collect::<Vec<_>>().join(", "))
            };
            let _ = writeln!(out, "  direct: {} {}:{}  {}{bound}", o.operation, o.path, o.line, line(&o.text));
        }
        // The operations a chain reaches in one declaration are one line: the chain, then each
        // kind of operation with how many and where.
        let mut chains: Vec<(String, BTreeMap<&str, Vec<&Operation>>, bool)> = vec![];
        for c in &l.through_calls {
            let o = ops[c.operation.as_str()];
            let path: Vec<String> = c.steps.iter().map(step_text).collect();
            let path = path.join(" → ");
            match chains.iter_mut().find(|(p, _, _)| *p == path) {
                Some((_, kinds, inner)) => {
                    kinds.entry(o.operation.as_str()).or_default().push(o);
                    *inner |= c.inner_loop;
                }
                None => chains.push((path, BTreeMap::from([(o.operation.as_str(), vec![o])]), c.inner_loop)),
            }
        }
        for (path, kinds, inner) in chains {
            let reached: Vec<String> = kinds
                .iter()
                .map(|(kind, found)| match found.as_slice() {
                    [o] => format!("{kind} {}:{}  {}", o.path, o.line, line(&o.text)),
                    many => format!("{kind} ×{} {}:{}–{}", many.len(), many[0].path, many[0].line, many[many.len() - 1].line),
                })
                .collect();
            let _ = writeln!(out, "  through the chain: {path} → {}{}", reached.join("; "), if inner { "  [in a loop there too]" } else { "" });
        }
        for c in &l.loops_through_calls {
            let path: Vec<String> = c.steps.iter().map(step_text).collect();
            let whole = c.whole_each_turn.as_ref().map_or(String::new(), |w| format!("  [walks {} whole each turn: receives {}]", w.parameter, line(&w.argument)));
            let _ = writeln!(out, "  loop through the chain: {} → {} {}:{}–{}{whole}", path.join(" → "), line(&c.head), c.path, c.line, c.end_line);
        }
        for r in &l.repeated_calls {
            let _ = writeln!(out, "  repeated: {} × {} (lines {})", r.name, r.lines.len(), r.lines.iter().map(usize::to_string).collect::<Vec<_>>().join(", "));
        }
        for u in &l.unfollowed {
            let _ = writeln!(out, "  not followed: {} (line {}, {} homonyms)", line(&u.text), u.line, u.candidates);
        }
    }
    out
}

/// The arguments of a call, as written: `(Some(name), value)` for `name=value`, `(None, value)`
/// by position. A method call's text has them; a plain call's text is the name only, so they
/// are read from the preserved source right after it. Empty when there are none or no `(`.
fn arguments(catalog: &Catalog, call: &v2::Edge, text: &str) -> Vec<(Option<String>, String)> {
    let inner = if text.trim_end().ends_with(')') {
        let text = text.trim_end();
        matching_open(text, '(', ')').map(|open| text[open + 1..text.len() - 1].to_owned())
    } else {
        let bytes = &catalog.snapshots[&call.evidence.source_id];
        let rest = String::from_utf8_lossy(&bytes[call.evidence.end_byte..]);
        let rest = rest.trim_start();
        rest.strip_prefix('(').and_then(|after| {
            let mut depth = 1usize;
            let close = after.char_indices().find(|(_, c)| {
                match c {
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' => depth -= 1,
                    _ => {}
                }
                depth == 0
            })?;
            Some(after[..close.0].to_owned())
        })
    };
    let Some(inner) = inner else { return vec![] };
    let mut parts = vec![];
    let (mut depth, mut start) = (0i32, 0);
    for (i, c) in inner.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&inner[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&inner[start..]);
    parts
        .into_iter()
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .map(|p| match p.split_once('=') {
            Some((name, value)) if !value.starts_with('=') && !name.ends_with(['!', '<', '>']) && names_in(name) == [name.trim()] => {
                (Some(name.trim().to_owned()), value.trim().to_owned())
            }
            _ => (None, p.to_owned()),
        })
        .collect()
}

/// The names written in an expression, attributes included (`a.b` gives `a` and `b`).
fn names_in(text: &str) -> Vec<&str> {
    text.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| w.starts_with(|c: char| c.is_alphabetic() || c == '_')).collect()
}

fn step(index: &Index, from: &str, to: &str, call: &v2::Edge, resolution: &str, types: &dyn Fn(&str, &str) -> Vec<String>) -> Step {
    Step {
        from: from.to_owned(),
        to: to.to_owned(),
        to_name: index.label(to).to_owned(),
        text: short(index.label(&call.to)),
        path: call.evidence.path.clone(),
        line: call.evidence.start_line,
        resolution: resolution.into(),
        receiver_types: if matches!(resolution, "type" | "trait_default") { types(from, &call.to) } else { vec![] },
    }
}

/// Every operation and every loop reachable from a first call, breadth first, up to MAX_CHAIN
/// calls, with the steps that lead to each. A declaration is entered once by each call that
/// enters it (the call site matters for cost: the same loop reached from a cold and a hot place
/// are two findings), and never again within the same chain.
fn reach<'g>(
    index: &Index<'g>,
    by_symbol: &BTreeMap<&str, Vec<&Operation>>,
    loops_of: &BTreeMap<&str, Vec<&'g v2::Edge>>,
    follow: &dyn Fn(&str, &str) -> std::result::Result<Vec<(String, &'static str)>, usize>,
    calls_of: &dyn Fn(&str) -> Vec<&'g v2::Edge>,
    types: &dyn Fn(&str, &str) -> Vec<String>,
    first: Step,
    in_loop: &dyn Fn(&str, &Evidence) -> bool,
) -> (Vec<Chain>, Vec<LoopChain>) {
    let (mut found, mut loops) = (vec![], vec![]);
    let entry = |s: &Step| (s.to.clone(), s.path.clone(), s.line, s.text.clone());
    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::from([vec![first]]);
    while let Some(steps) = queue.pop_front() {
        let last = steps.last().expect("a chain has a step");
        let here = last.to.clone();
        if !visited.insert(entry(last)) {
            continue;
        }
        for op in by_symbol.get(here.as_str()).into_iter().flatten() {
            found.push(Chain { operation: op.id.clone(), steps: steps.clone(), inner_loop: in_loop(&here, &op.evidence) });
        }
        for l in loops_of.get(here.as_str()).into_iter().flatten() {
            loops.push(LoopChain {
                occurrence: l.to.clone(),
                head: short(index.label(&l.to)),
                path: l.evidence.path.clone(),
                line: l.evidence.start_line,
                end_line: l.evidence.end_line,
                steps: steps.clone(),
                whole_each_turn: None,
            });
        }
        if steps.len() >= MAX_CHAIN {
            continue;
        }
        for call in calls_of(&here) {
            for (to, resolution) in follow(&here, &call.to).unwrap_or_default() {
                let in_chain = steps[0].from == to || steps.iter().any(|s| s.to == to);
                let next_step = step(index, &here, &to, call, resolution, types);
                if !in_chain && !visited.contains(&entry(&next_step)) {
                    let mut next = steps.clone();
                    next.push(next_step);
                    queue.push_back(next);
                }
            }
        }
    }
    (found, loops)
}
