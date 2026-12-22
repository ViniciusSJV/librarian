//! Language extractor contract and versioned registries. Parser types never leave an adapter.
use crate::{Chunk, Diagnostic, Source, Symbol};
use std::path::Path;

mod python;
mod python_types;
mod rust;
mod tradutor;

/// Records derived from one source's preserved bytes; nothing else is read.
pub(crate) struct Extraction {
    pub symbols: Vec<Symbol>,
    pub chunks: Vec<Chunk>,
    pub diagnostics: Vec<Diagnostic>,
}

/// Syntactic occurrence in original byte offsets. The graph builder attaches owner and evidence.
pub(crate) struct Occurrence {
    pub kind: &'static str,
    pub start: usize,
    pub end: usize,
    /// Written name that may match declarations; a navigational candidate, never a resolution.
    pub candidate: Option<String>,
    /// A block (a loop, a `with`) spans its body, but its label is only the head, up to here.
    /// None labels the whole range.
    pub label_end: Option<usize>,
    /// Step 2.3a: for a receiver_type, the rule that gave the type (`parameter`, `annotation`,
    /// `self`, `constructor`, `path`, `return`, `field`, `item`, `variant`). None before v9.
    pub rule: Option<&'static str>,
}

pub(crate) trait Extractor: Sync {
    fn extract(&self, source: &Source, bytes: &[u8]) -> Extraction;
    /// Empty when the bytes do not parse; `extract` already reports that diagnostic.
    fn observe(&self, bytes: &[u8]) -> Vec<Occurrence>;
    /// Symbol kinds a written name may point to as a candidate.
    fn candidate_kinds(&self) -> &'static [&'static str];
    /// Candidate kinds for one occurrence kind; profiles before G6 use `candidate_kinds` for all.
    fn candidate_kinds_for(&self, _occurrence: &str) -> &'static [&'static str] {
        self.candidate_kinds()
    }
    /// Container kinds used for navigation; search does not rank them as answers.
    fn navigation_kinds(&self) -> &'static [&'static str];
    /// How a method's owner type and the writes of its fields are written (G6d). None when the
    /// adapter does not record them.
    fn owner_syntax(&self) -> Option<&'static OwnerSyntax> {
        None
    }
    /// Occurrence kinds that are calls, followed by "what does it call?" (P1b).
    fn call_kinds(&self) -> &'static [&'static str] {
        &[]
    }
    /// What the rule of "what does it call?" reads from a file besides the graph (step 2.2): the
    /// names each scope binds to imports or locally, and the written type of method receivers.
    /// Read from the preserved bytes when the rule needs it; nothing is recorded. Empty when the
    /// bytes do not parse.
    fn call_facts(&self, _bytes: &[u8]) -> crate::resolve::CallFacts {
        Default::default()
    }
    /// Occurrence kinds recorded only when their written name matches a declaration (v5): a
    /// plain name is far more often a local than a use, and nothing is kept for those.
    fn matched_only(&self) -> &'static [&'static str] {
        &[]
    }
    /// Occurrence kinds whose plain name means the top-level declaration of the same file when
    /// there is one, as a module scope works (v5); otherwise every homonym is a candidate.
    fn file_scoped(&self) -> &'static [&'static str] {
        &[]
    }
    /// Step 3: the byte ranges of the lambdas (Python) or closures (Rust) of a file; the graph
    /// marks the occurrences inside them (RD-49). Empty before profile v10.
    fn anonymous_spans(&self, _bytes: &[u8]) -> Vec<(usize, usize)> {
        Vec::new()
    }
    /// Step 4 (RD-126): whether a `module` symbol of this adapter is the file's module, owner only of
    /// what no other declaration holds and never a container. False where a `module` is a container
    /// written in the file (a Rust `mod`).
    fn file_module(&self) -> bool {
        false
    }
}

/// Step 3: symbols of one file sharing descriptors and no role go by order, marked (RD-49).
pub(crate) fn number_identities(symbols: &mut [Symbol]) {
    let mut items: Vec<(String, bool)> = symbols.iter().map(|s| (s.identity.clone().unwrap_or_default(), false)).collect();
    crate::identity::number(&mut items);
    for (s, (d, marked)) in symbols.iter_mut().zip(items) {
        if s.identity.is_some() {
            s.identity = Some(d);
            s.order_dependent = marked;
        }
    }
}

/// Step 4 (RD-16): whether a path is marked as test by its file (`test_*.py`, `*_test.py`, `*_tests.py`,
/// `conftest.py`) and by a `tests/` folder. Step 5g (RD-253): a Python file marked by neither is production.
pub(crate) fn test_place(path: &str) -> (bool, bool) {
    let name = path.rsplit('/').next().unwrap_or(path);
    let file = name.ends_with(".py") && (name.starts_with("test_") || name.ends_with("_test.py") || name.ends_with("_tests.py") || name == "conftest.py");
    let folder = path.split('/').rev().skip(1).any(|d| d == "tests");
    (file, folder)
}

/// Step 4 (profile v11; RD-16, RD-131): the test mark by place, with the criterion that marked each
/// symbol. In this order: the adapter's own mark keeps its criterion (`own`: `name` in Python,
/// `attribute` in Rust, `#[cfg(test)]` included); then what a marked declaration holds, with the
/// container's criterion; then the file (`test_*.py`, `*_test.py`, `*_tests.py`, `conftest.py`);
/// then a `tests/` folder. `module_contains`: whether a `module` symbol is a container (a Rust
/// `mod`); the Python module symbol owns only what nothing else holds (RD-126).
pub(crate) fn mark_tests(path: &str, symbols: &mut [Symbol], chunks: &[Chunk], own: &str, module_contains: bool) {
    let by_id: std::collections::BTreeMap<&str, (usize, usize)> = chunks.iter().map(|c| (c.id.as_str(), (c.start_byte, c.end_byte))).collect();
    let spans: Vec<(usize, usize)> = symbols.iter().map(|s| by_id.get(s.chunk_id.as_str()).copied().unwrap_or((0, 0))).collect();
    let container = |i: usize| {
        (0..symbols.len())
            .filter(|&j| j != i && (module_contains || symbols[j].kind != "module"))
            .filter(|&j| spans[j].0 <= spans[i].0 && spans[j].1 >= spans[i].1 && spans[j] != spans[i])
            .min_by_key(|&j| spans[j].1 - spans[j].0)
    };
    let (file, folder) = test_place(path);
    // Containers first, so that each symbol reads its container's criterion.
    let mut order: Vec<usize> = (0..symbols.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(spans[i].1 - spans[i].0));
    let mut criterion: Vec<Option<String>> = vec![None; symbols.len()];
    for i in order {
        criterion[i] = if symbols[i].is_test {
            Some(own.to_owned())
        } else if let Some(c) = container(i).and_then(|j| criterion[j].clone()) {
            Some(c)
        } else if file {
            Some("file".to_owned())
        } else if folder {
            Some("folder".to_owned())
        } else {
            None
        };
    }
    for (s, c) in symbols.iter_mut().zip(criterion) {
        s.is_test = c.is_some();
        s.test_criterion = c;
    }
}

/// G6d: the written forms an owner context follows in one language. Only names and occurrence
/// kinds; the graph-side rule (`owner.rs`) never names a language.
pub struct OwnerSyntax {
    /// Symbol kinds whose owner is looked for.
    pub method_kinds: &'static [&'static str],
    /// A container of these kinds is the owner itself.
    pub owner_containers: &'static [&'static str],
    /// A container of this kind names its owner with an occurrence of this kind.
    pub naming_container: Option<(&'static str, &'static str)>,
    /// Symbol kinds a naming container may name.
    pub owner_kinds: &'static [&'static str],
    /// The receiver of the method's own fields (`self.<field>`).
    pub receiver: &'static str,
    /// Occurrence kind of a field read through a receiver.
    pub read: &'static str,
    /// Occurrence kind of a field write through a receiver (`x.<field> = ...`).
    pub write: Option<&'static str>,
    /// Literal of a type and the fields it fills, and the written name that means the
    /// container's own type (`Self`).
    pub literal: Option<(&'static str, &'static str, &'static str)>,
}

impl Registry {
    /// Owner syntax of a language in this profile; None when the profile records no owner context.
    pub fn owner_syntax(&self, language: &str) -> Option<&'static OwnerSyntax> {
        if !self.owner_context {
            return None;
        }
        self.extractor(language)?.owner_syntax()
    }
}

/// Discovery, classification, extractors and limits behind one recorded identity.
/// Generation and verification use the same registry; editions are never reinterpreted.
pub(crate) struct Registry {
    pub identity: &'static str,
    /// Extensions discovered in directories and the language they are classified as.
    languages: &'static [(&'static str, &'static str)],
    extractors: &'static [(&'static str, &'static dyn Extractor)],
    limits: &'static [&'static str],
    /// Version recorded in graphs built from editions of this profile.
    pub graph_version: &'static str,
    /// Limits reported with each search; they describe what this profile cannot observe.
    pub search_limits: &'static [&'static str],
    /// Directory names never traversed during discovery (environments, caches, VCS).
    /// Explicit inputs are still selected.
    pub skipped_dirs: &'static [&'static str],
    /// Above this many symbols with the written name, no candidate edge is drawn and the
    /// occurrence records the count instead. None keeps every candidate (profiles before G6).
    pub max_candidates: Option<usize>,
    /// Whether editions record what a chain step needs to bring a method's owner context
    /// (impl self types and field writes; G6d).
    pub owner_context: bool,
}

/// Frozen v1 profile. Changing any of it requires a new identity, not an edit.
static V1: Registry = Registry {
    identity: crate::EXTRACTOR,
    languages: &[("rs", "rust")],
    extractors: &[("rust", &rust::RUST)],
    limits: &[
        "Structural declarations only; no behavioral claims or executed-test evidence.",
        "No macro expansion, cfg evaluation, cross-file name resolution or call graph.",
        "File-local scopes; ordinary comments are preserved in snapshots, not attached to declarations.",
        "Files read individually; no atomic repository snapshot or Git/author authentication.",
        "Parse failures preserve bytes and diagnostics; completeness requires inspecting diagnostics.",
        "Hashes establish consistency, not authenticity; manifest is not signed.",
    ],
    graph_version: "rust-syntax-graph-v1",
    search_limits: &[
        "Lexical candidates, not a semantic answer. Minimum coverage: 60% of query term groups; scores are not probabilities.",
        "Name candidates are not resolved types/calls. No macros, cfg evaluation, compiler or runtime proof.",
        "Graph expands only the first hit. Source nodes are leaves. Depth bounded to 0..3, 48 nodes, 96 edges.",
        "Excerpts limited to 4000 UTF-8 bytes each and 16000 total. Truncation is explicit; hashes/lines refer to full chunks.",
    ],
    skipped_dirs: &[],
    max_candidates: None,
    owner_context: false,
};

/// Rust (unchanged adapter) and Python. Rust records match v1; the identity differs.
static V2: Registry = Registry {
    identity: crate::EXTRACTOR_V2,
    languages: &[("rs", "rust"), ("py", "python")],
    extractors: &[("rust", &rust::RUST), ("python", &python::PYTHON)],
    limits: &[
        "Structural declarations only; no behavioral claims or executed-test evidence.",
        "Rust: no macro expansion, cfg evaluation, cross-file name resolution or call graph.",
        "Python: no import resolution, dynamic dispatch, decorator evaluation or runtime behavior; files that do not parse are diagnostics.",
        "Test markers are observations (Rust #[test]; Python test*/Test* names), not evidence that tests ran.",
        "File-local scopes; ordinary comments are preserved in snapshots, not attached to declarations.",
        "Files read individually; no atomic repository snapshot or Git/author authentication.",
        "Parse failures preserve bytes and diagnostics; completeness requires inspecting diagnostics.",
        "Hashes establish consistency, not authenticity; manifest is not signed.",
    ],
    graph_version: "rust-python-syntax-graph-v1",
    search_limits: &[
        "Lexical candidates, not a semantic answer. Minimum coverage: 60% of query term groups; scores are not probabilities.",
        "Name candidates are not resolved types/calls/imports. No macros, cfg or decorator evaluation, compiler or runtime proof.",
        "Graph expands only the first hit. Source nodes are leaves. Depth bounded to 0..3, 48 nodes, 96 edges.",
        "Excerpts limited to 4000 UTF-8 bytes each and 16000 total. Truncation is explicit; hashes/lines refer to full chunks.",
    ],
    skipped_dirs: &[
        ".git", ".hg", ".svn", ".venv", "venv", ".tox", ".nox", "__pycache__", ".mypy_cache",
        ".pytest_cache", ".ruff_cache", "site-packages", "node_modules", "target", ".studio",
    ],
    max_candidates: None,
    owner_context: false,
};

/// G6: the v2 languages plus fields, attribute accesses, and calls and bases as name candidates.
/// Still syntax: a candidate is a written name that matches, never a resolved target.
static V3: Registry = Registry {
    identity: crate::EXTRACTOR_V3,
    languages: &[("rs", "rust"), ("py", "python")],
    extractors: &[("rust", &rust::RUST_V3), ("python", &python::PYTHON_V3)],
    limits: &[
        "Structural declarations only; no behavioral claims or executed-test evidence.",
        "Rust: no macro expansion, cfg evaluation, cross-file name resolution or call graph.",
        "Python: no import resolution, dynamic dispatch, decorator evaluation or runtime behavior; files that do not parse are diagnostics.",
        "Fields: Rust named struct fields; Python class-body assignments and self.<name> assignments in __init__.",
        "Calls, attribute accesses and base classes link to same-named declarations as candidates; receivers and types are not resolved.",
        "A name with more than 8 same-language declarations of a candidate kind gets no candidate edges; the occurrence records the count.",
        "Test markers are observations (Rust #[test]; Python test*/Test* names), not evidence that tests ran.",
        "File-local scopes; ordinary comments are preserved in snapshots, not attached to declarations.",
        "Files read individually; no atomic repository snapshot or Git/author authentication.",
        "Parse failures preserve bytes and diagnostics; completeness requires inspecting diagnostics.",
        "Hashes establish consistency, not authenticity; manifest is not signed.",
    ],
    graph_version: "rust-python-syntax-graph-v2",
    search_limits: &[
        "Lexical candidates, not a semantic answer. Minimum coverage: 60% of query term groups; scores are not probabilities.",
        "Name candidates are not resolved types/calls/fields/imports. No macros, cfg or decorator evaluation, compiler or runtime proof.",
        "Graph expands only the first hit. Source nodes are leaves. Depth bounded to 0..3, 48 nodes, 96 edges.",
        "Excerpts limited to 4000 UTF-8 bytes each and 16000 total. Truncation is explicit; hashes/lines refer to full chunks.",
    ],
    skipped_dirs: &[
        ".git", ".hg", ".svn", ".venv", "venv", ".tox", ".nox", "__pycache__", ".mypy_cache",
        ".pytest_cache", ".ruff_cache", "site-packages", "node_modules", "target", ".studio",
    ],
    max_candidates: Some(8),
    owner_context: false,
};

/// G6d: v3 plus, in Rust, struct literals (`struct_literal`, `field_init`), field writes
/// (`field_assign`) and the type written in an impl (`impl_self_type`). Enough for a chain step
/// to bring a method's owner type and the declarations that write the fields it reads.
static V4: Registry = Registry {
    identity: crate::EXTRACTOR_V4,
    languages: &[("rs", "rust"), ("py", "python")],
    extractors: &[("rust", &rust::RUST_V4), ("python", &python::PYTHON_V3)],
    limits: &[
        "Structural declarations only; no behavioral claims or executed-test evidence.",
        "Rust: no macro expansion, cfg evaluation, cross-file name resolution or call graph.",
        "Python: no import resolution, dynamic dispatch, decorator evaluation or runtime behavior; files that do not parse are diagnostics.",
        "Fields: Rust named struct fields; Python class-body assignments and self.<name> assignments in __init__.",
        "Calls, attribute accesses and base classes link to same-named declarations as candidates; receivers and types are not resolved.",
        "Rust: struct literals, the fields they fill, field writes (x.f = ..., x.f += ...) and the type written in an impl are candidates by name; patterns are not observed.",
        "A name with more than 8 same-language declarations of a candidate kind gets no candidate edges; the occurrence records the count.",
        "Test markers are observations (Rust #[test]; Python test*/Test* names), not evidence that tests ran.",
        "File-local scopes; ordinary comments are preserved in snapshots, not attached to declarations.",
        "Files read individually; no atomic repository snapshot or Git/author authentication.",
        "Parse failures preserve bytes and diagnostics; completeness requires inspecting diagnostics.",
        "Hashes establish consistency, not authenticity; manifest is not signed.",
    ],
    graph_version: "rust-python-syntax-graph-v3",
    search_limits: &[
        "Lexical candidates, not a semantic answer. Minimum coverage: 60% of query term groups; scores are not probabilities.",
        "Name candidates are not resolved types/calls/fields/imports. No macros, cfg or decorator evaluation, compiler or runtime proof.",
        "Graph expands only the first hit. Source nodes are leaves. Depth bounded to 0..3, 48 nodes, 96 edges.",
        "Excerpts limited to 4000 UTF-8 bytes each and 16000 total. Truncation is explicit; hashes/lines refer to full chunks.",
    ],
    skipped_dirs: &[
        ".git", ".hg", ".svn", ".venv", "venv", ".tox", ".nox", "__pycache__", ".mypy_cache",
        ".pytest_cache", ".ruff_cache", "site-packages", "node_modules", "target", ".studio",
    ],
    max_candidates: Some(8),
    owner_context: true,
};

/// Step 1 of the road to investigation: v4 plus what the graph did not see being used. Python:
/// module variables, names used as values or written (`Depends(get_db)`, `with _lock:`,
/// `_cache[k] = v`), keyword arguments, and annotations that name a module variable. Rust: enum
/// variants, paths used as values, struct patterns. Both: loops and, in Python, `with` blocks,
/// spanning their bodies. Plain names are kept only when they match a declaration.
static V5: Registry = Registry {
    identity: crate::EXTRACTOR_V5,
    languages: &[("rs", "rust"), ("py", "python")],
    extractors: &[("rust", &rust::RUST_V5), ("python", &python::PYTHON_V5)],
    limits: &[
        "Structural declarations only; no behavioral claims or executed-test evidence.",
        "Rust: no macro expansion, cfg evaluation, cross-file name resolution or call graph.",
        "Python: no import resolution, dynamic dispatch, decorator evaluation or runtime behavior; files that do not parse are diagnostics.",
        "Fields: Rust named struct fields; Python class-body assignments and self.<name> assignments in __init__. Python module variables: names assigned at module level, declared by their first assignment.",
        "Calls, attribute accesses, base classes, names used as values, keyword arguments and patterns link to same-named declarations as candidates; receivers and types are not resolved.",
        "Rust: struct literals, the fields they fill, field writes (x.f = ..., x.f += ...) and the type written in an impl are candidates by name.",
        "A plain name is a use only when it is not bound in its function (parameters, assignments, patterns) and matches a declaration; names in macros, getattr or strings are not seen.",
        "Python: a plain name used as a value or written links only to the top-level declaration of its own file when there is one (module scope); otherwise to every same-named declaration. Imports are not followed.",
        "Python module writes: assignment to a name declared global, and to an item of a module name (x[k] = v); mutating calls (x.update(...)) are reads of the name.",
        "Loops and with blocks are structure: being inside one says nothing about how many times or for how long the code runs.",
        "A name with more than 8 same-language declarations of a candidate kind gets no candidate edges; the occurrence records the count.",
        "Test markers are observations (Rust #[test]; Python test*/Test* names), not evidence that tests ran.",
        "File-local scopes; ordinary comments are preserved in snapshots, not attached to declarations.",
        "Files read individually; no atomic repository snapshot or Git/author authentication.",
        "Parse failures preserve bytes and diagnostics; completeness requires inspecting diagnostics.",
        "Hashes establish consistency, not authenticity; manifest is not signed.",
    ],
    graph_version: "rust-python-syntax-graph-v4",
    search_limits: &[
        "Lexical candidates, not a semantic answer. Minimum coverage: 60% of query term groups; scores are not probabilities.",
        "Name candidates are not resolved types/calls/fields/imports. No macros, cfg or decorator evaluation, compiler or runtime proof.",
        "Graph expands only the first hit. Source nodes are leaves. Depth bounded to 0..3, 48 nodes, 96 edges.",
        "Excerpts limited to 4000 UTF-8 bytes each and 16000 total. Truncation is explicit; hashes/lines refer to full chunks.",
    ],
    skipped_dirs: &[
        ".git", ".hg", ".svn", ".venv", "venv", ".tox", ".nox", "__pycache__", ".mypy_cache",
        ".pytest_cache", ".ruff_cache", "site-packages", "node_modules", "target", ".studio",
    ],
    max_candidates: Some(8),
    owner_context: true,
};

/// Steps 3b and 3c of the road to investigation: v5 plus, in Python, what a loop needs to tell
/// whether it walks a whole collection: parameters (`parameter`, `keyword_parameter`), `x in
/// name` comparisons (`membership`) and names bound to a list in a function (`list_binding`).
/// The Rust adapter is the v5 one.
static V6: Registry = Registry {
    identity: crate::EXTRACTOR_V6,
    languages: &[("rs", "rust"), ("py", "python")],
    extractors: &[("rust", &rust::RUST_V5), ("python", &python::PYTHON_V6)],
    limits: &[
        "Structural declarations only; no behavioral claims or executed-test evidence.",
        "Rust: no macro expansion, cfg evaluation, cross-file name resolution or call graph.",
        "Python: no import resolution, dynamic dispatch, decorator evaluation or runtime behavior; files that do not parse are diagnostics.",
        "Fields: Rust named struct fields; Python class-body assignments and self.<name> assignments in __init__. Python module variables: names assigned at module level, declared by their first assignment.",
        "Calls, attribute accesses, base classes, names used as values, keyword arguments and patterns link to same-named declarations as candidates; receivers and types are not resolved.",
        "Rust: struct literals, the fields they fill, field writes (x.f = ..., x.f += ...) and the type written in an impl are candidates by name.",
        "A plain name is a use only when it is not bound in its function (parameters, assignments, patterns) and matches a declaration; names in macros, getattr or strings are not seen.",
        "Python: a plain name used as a value or written links only to the top-level declaration of its own file when there is one (module scope); otherwise to every same-named declaration. Imports are not followed.",
        "Python module writes: assignment to a name declared global, and to an item of a module name (x[k] = v); mutating calls (x.update(...)) are reads of the name.",
        "Loops and with blocks are structure: being inside one says nothing about how many times or for how long the code runs.",
        "Python: parameters, `x in name` comparisons and names bound to a list literal, list comprehension, list(...) or sorted(...) in a function are recorded as written; a list built otherwise (append, a call's result) is not seen as a list.",
        "A name with more than 8 same-language declarations of a candidate kind gets no candidate edges; the occurrence records the count.",
        "Test markers are observations (Rust #[test]; Python test*/Test* names), not evidence that tests ran.",
        "File-local scopes; ordinary comments are preserved in snapshots, not attached to declarations.",
        "Files read individually; no atomic repository snapshot or Git/author authentication.",
        "Parse failures preserve bytes and diagnostics; completeness requires inspecting diagnostics.",
        "Hashes establish consistency, not authenticity; manifest is not signed.",
    ],
    graph_version: "rust-python-syntax-graph-v5",
    search_limits: &[
        "Lexical candidates, not a semantic answer. Minimum coverage: 60% of query term groups; scores are not probabilities.",
        "Name candidates are not resolved types/calls/fields/imports. No macros, cfg or decorator evaluation, compiler or runtime proof.",
        "Graph expands only the first hit. Source nodes are leaves. Depth bounded to 0..3, 48 nodes, 96 edges.",
        "Excerpts limited to 4000 UTF-8 bytes each and 16000 total. Truncation is explicit; hashes/lines refer to full chunks.",
    ],
    skipped_dirs: &[
        ".git", ".hg", ".svn", ".venv", "venv", ".tox", ".nox", "__pycache__", ".mypy_cache",
        ".pytest_cache", ".ruff_cache", "site-packages", "node_modules", "target", ".studio",
    ],
    max_candidates: Some(8),
    owner_context: true,
};

/// R1 of the renderer phase (step 7 for Rust): v6 plus, in Rust, a closure run once per element
/// of a written iterator chain as a loop, and the type of a method call receiver when it is
/// written (`self` in an impl, an annotated parameter or `let`, `T::f(..)`, `T { .. }`, a field
/// or the element of a field declared in the same file, a tuple variant pattern).
static V7: Registry = Registry {
    identity: crate::EXTRACTOR_V7,
    languages: &[("rs", "rust"), ("py", "python")],
    extractors: &[("rust", &rust::RUST_V6), ("python", &python::PYTHON_V6)],
    limits: &[
        "Structural declarations only; no behavioral claims or executed-test evidence.",
        "Rust: no macro expansion, cfg evaluation, cross-file name resolution or call graph.",
        "Python: no import resolution, dynamic dispatch, decorator evaluation or runtime behavior; files that do not parse are diagnostics.",
        "Fields: Rust named struct fields; Python class-body assignments and self.<name> assignments in __init__. Python module variables: names assigned at module level, declared by their first assignment.",
        "Calls, attribute accesses, base classes, names used as values, keyword arguments and patterns link to same-named declarations as candidates; receivers and types are not resolved.",
        "Rust: struct literals, the fields they fill, field writes (x.f = ..., x.f += ...) and the type written in an impl are candidates by name.",
        "A plain name is a use only when it is not bound in its function (parameters, assignments, patterns) and matches a declaration; names in macros, getattr or strings are not seen.",
        "Python: a plain name used as a value or written links only to the top-level declaration of its own file when there is one (module scope); otherwise to every same-named declaration. Imports are not followed.",
        "Python module writes: assignment to a name declared global, and to an item of a module name (x[k] = v); mutating calls (x.update(...)) are reads of the name.",
        "Rust: a closure passed to for_each, map, filter, fold and the like on a written iterator chain (iter(), par_bridge(), a range, ...) is a loop; one passed to a method on anything else (Option::map) is not.",
        "Rust: a method call receiver gets a receiver_type when its type is written: self in an impl, an annotated parameter or let, T::f(..), T { .. }, a field or the element of a collection field declared in the same file, a tuple variant pattern of an enum declared in the same file. A later binding of a name replaces the earlier in the whole function; blocks are not scopes.",
        "Loops and with blocks are structure: being inside one says nothing about how many times or for how long the code runs.",
        "Python: parameters, `x in name` comparisons and names bound to a list literal, list comprehension, list(...) or sorted(...) in a function are recorded as written; a list built otherwise (append, a call's result) is not seen as a list.",
        "A name with more than 8 same-language declarations of a candidate kind gets no candidate edges; the occurrence records the count.",
        "Test markers are observations (Rust #[test]; Python test*/Test* names), not evidence that tests ran.",
        "File-local scopes; ordinary comments are preserved in snapshots, not attached to declarations.",
        "Files read individually; no atomic repository snapshot or Git/author authentication.",
        "Parse failures preserve bytes and diagnostics; completeness requires inspecting diagnostics.",
        "Hashes establish consistency, not authenticity; manifest is not signed.",
    ],
    graph_version: "rust-python-syntax-graph-v5",
    search_limits: &[
        "Lexical candidates, not a semantic answer. Minimum coverage: 60% of query term groups; scores are not probabilities.",
        "Name candidates are not resolved types/calls/fields/imports. No macros, cfg or decorator evaluation, compiler or runtime proof.",
        "Graph expands only the first hit. Source nodes are leaves. Depth bounded to 0..3, 48 nodes, 96 edges.",
        "Excerpts limited to 4000 UTF-8 bytes each and 16000 total. Truncation is explicit; hashes/lines refer to full chunks.",
    ],
    skipped_dirs: &[
        ".git", ".hg", ".svn", ".venv", "venv", ".tox", ".nox", "__pycache__", ".mypy_cache",
        ".pytest_cache", ".ruff_cache", "site-packages", "node_modules", "target", ".studio",
    ],
    max_candidates: Some(8),
    owner_context: true,
};

/// R5 of the renderer phase: v7 plus, in Rust, the written type of the base of a field access or
/// write (`group.transform = ..` when `group` has a written type), so that a write through
/// another receiver can be told apart from writes to same-named fields of other types.
static V8: Registry = Registry {
    identity: crate::EXTRACTOR_V8,
    languages: &[("rs", "rust"), ("py", "python")],
    extractors: &[("rust", &rust::RUST_V7), ("python", &python::PYTHON_V6)],
    limits: &[
        "Structural declarations only; no behavioral claims or executed-test evidence.",
        "Rust: no macro expansion, cfg evaluation, cross-file name resolution or call graph.",
        "Python: no import resolution, dynamic dispatch, decorator evaluation or runtime behavior; files that do not parse are diagnostics.",
        "Fields: Rust named struct fields; Python class-body assignments and self.<name> assignments in __init__. Python module variables: names assigned at module level, declared by their first assignment.",
        "Calls, attribute accesses, base classes, names used as values, keyword arguments and patterns link to same-named declarations as candidates; receivers and types are not resolved.",
        "Rust: struct literals, the fields they fill, field writes (x.f = ..., x.f += ...) and the type written in an impl are candidates by name.",
        "A plain name is a use only when it is not bound in its function (parameters, assignments, patterns) and matches a declaration; names in macros, getattr or strings are not seen.",
        "Python: a plain name used as a value or written links only to the top-level declaration of its own file when there is one (module scope); otherwise to every same-named declaration. Imports are not followed.",
        "Python module writes: assignment to a name declared global, and to an item of a module name (x[k] = v); mutating calls (x.update(...)) are reads of the name.",
        "Rust: a closure passed to for_each, map, filter, fold and the like on a written iterator chain (iter(), par_bridge(), a range, ...) is a loop; one passed to a method on anything else (Option::map) is not.",
        "Rust: a method call receiver gets a receiver_type when its type is written: self in an impl, an annotated parameter or let, T::f(..), T { .. }, a field or the element of a collection field declared in the same file, a tuple variant pattern of an enum declared in the same file; the base of a field access or write gets one the same way. A later binding of a name replaces the earlier in the whole function; blocks are not scopes.",
        "Loops and with blocks are structure: being inside one says nothing about how many times or for how long the code runs.",
        "Python: parameters, `x in name` comparisons and names bound to a list literal, list comprehension, list(...) or sorted(...) in a function are recorded as written; a list built otherwise (append, a call's result) is not seen as a list.",
        "A name with more than 8 same-language declarations of a candidate kind gets no candidate edges; the occurrence records the count.",
        "Test markers are observations (Rust #[test]; Python test*/Test* names), not evidence that tests ran.",
        "File-local scopes; ordinary comments are preserved in snapshots, not attached to declarations.",
        "Files read individually; no atomic repository snapshot or Git/author authentication.",
        "Parse failures preserve bytes and diagnostics; completeness requires inspecting diagnostics.",
        "Hashes establish consistency, not authenticity; manifest is not signed.",
    ],
    graph_version: "rust-python-syntax-graph-v5",
    search_limits: &[
        "Lexical candidates, not a semantic answer. Minimum coverage: 60% of query term groups; scores are not probabilities.",
        "Name candidates are not resolved types/calls/fields/imports. No macros, cfg or decorator evaluation, compiler or runtime proof.",
        "Graph expands only the first hit. Source nodes are leaves. Depth bounded to 0..3, 48 nodes, 96 edges.",
        "Excerpts limited to 4000 UTF-8 bytes each and 16000 total. Truncation is explicit; hashes/lines refer to full chunks.",
    ],
    skipped_dirs: &[
        ".git", ".hg", ".svn", ".venv", "venv", ".tox", ".nox", "__pycache__", ".mypy_cache",
        ".pytest_cache", ".ruff_cache", "site-packages", "node_modules", "target", ".studio",
    ],
    max_candidates: Some(8),
    owner_context: true,
};

/// The v9 texts, shared by the v10 profile without a character changed (RD-92, RD-112).
const V9_LIMITS: &[&str] = &[
    "Structural declarations only; no behavioral claims or executed-test evidence.",
    "Rust: no macro expansion, cfg evaluation, cross-file name resolution or call graph.",
    "Python: no import resolution, dynamic dispatch, decorator evaluation or runtime behavior; files that do not parse are diagnostics.",
    "Fields: Rust named struct fields; Python class-body assignments and self.<name> assignments in __init__. Python module variables: names assigned at module level, declared by their first assignment.",
    "Calls, attribute accesses, base classes, names used as values, keyword arguments and patterns link to same-named declarations as candidates; receivers and types are not resolved.",
    "Rust: struct literals, the fields they fill, field writes (x.f = ..., x.f += ...) and the type written in an impl are candidates by name.",
    "A plain name is a use only when it is not bound in its function (parameters, assignments, patterns) and matches a declaration; names in macros, getattr or strings are not seen.",
    "Python: a plain name used as a value or written links only to the top-level declaration of its own file when there is one (module scope); otherwise to every same-named declaration. Imports are not followed.",
    "Python module writes: assignment to a name declared global, and to an item of a module name (x[k] = v); mutating calls (x.update(...)) are reads of the name.",
    "Rust: a closure passed to for_each, map, filter, fold and the like on a written iterator chain (iter(), par_bridge(), a range, ...) is a loop; one passed to a method on anything else (Option::map) is not.",
    "Rust: a method call receiver gets a receiver_type when its type is written: self in an impl, an annotated parameter or let, T::f(..), T { .. }, a field or the element of a collection field declared in the same file, a tuple variant pattern of an enum declared in the same file; the base of a field access or write gets one the same way. A later binding of a name replaces the earlier in the whole function; blocks are not scopes.",
    "Each receiver_type records the rule that gave the type (type_rule); the rule reads what is written, never inferred as a compiler would.",
    "Python: a method call receiver gets a receiver_type when its type is written in the file: an annotated parameter or variable (T, m.T, \"T\", T | None, Optional[T]; an annotation holds for the whole function), self in a method, a constructor call (x = T(..), x = m.T(..), T(..).m(); every assignment of x in the function agreeing, None ignored), or a field of a class of the same file (self.x = T(..) or self.x = p with p: T in __init__, self.x: T, x: T in the class body). Which class the name means is read at query time from the file's imports.",
    "Loops and with blocks are structure: being inside one says nothing about how many times or for how long the code runs.",
    "Python: parameters, `x in name` comparisons and names bound to a list literal, list comprehension, list(...) or sorted(...) in a function are recorded as written; a list built otherwise (append, a call's result) is not seen as a list.",
    "A name with more than 8 same-language declarations of a candidate kind gets no candidate edges; the occurrence records the count.",
    "Test markers are observations (Rust #[test]; Python test*/Test* names), not evidence that tests ran.",
    "File-local scopes; ordinary comments are preserved in snapshots, not attached to declarations.",
    "Files read individually; no atomic repository snapshot or Git/author authentication.",
    "Parse failures preserve bytes and diagnostics; completeness requires inspecting diagnostics.",
    "Hashes establish consistency, not authenticity; manifest is not signed.",
];
const V9_SEARCH_LIMITS: &[&str] = &[
    "Lexical candidates, not a semantic answer. Minimum coverage: 60% of query term groups; scores are not probabilities.",
    "Name candidates are not resolved types/calls/fields/imports. No macros, cfg or decorator evaluation, compiler or runtime proof.",
    "Graph expands only the first hit. Source nodes are leaves. Depth bounded to 0..3, 48 nodes, 96 edges.",
    "Excerpts limited to 4000 UTF-8 bytes each and 16000 total. Truncation is explicit; hashes/lines refer to full chunks.",
];
const V9_SKIPPED_DIRS: &[&str] = &[
    ".git", ".hg", ".svn", ".venv", "venv", ".tox", ".nox", "__pycache__", ".mypy_cache",
    ".pytest_cache", ".ruff_cache", "site-packages", "node_modules", "target", ".studio",
];

/// Step 4: the v9 texts with the test mark of the v11 profile (RD-131); only that line changes.
const V11_LIMITS: &[&str] = &[
    "Structural declarations only; no behavioral claims or executed-test evidence.",
    "Rust: no macro expansion, cfg evaluation, cross-file name resolution or call graph.",
    "Python: no import resolution, dynamic dispatch, decorator evaluation or runtime behavior; files that do not parse are diagnostics.",
    "Fields: Rust named struct fields; Python class-body assignments and self.<name> assignments in __init__. Python module variables: names assigned at module level, declared by their first assignment.",
    "Calls, attribute accesses, base classes, names used as values, keyword arguments and patterns link to same-named declarations as candidates; receivers and types are not resolved.",
    "Rust: struct literals, the fields they fill, field writes (x.f = ..., x.f += ...) and the type written in an impl are candidates by name.",
    "A plain name is a use only when it is not bound in its function (parameters, assignments, patterns) and matches a declaration; names in macros, getattr or strings are not seen.",
    "Python: a plain name used as a value or written links only to the top-level declaration of its own file when there is one (module scope); otherwise to every same-named declaration. Imports are not followed.",
    "Python module writes: assignment to a name declared global, and to an item of a module name (x[k] = v); mutating calls (x.update(...)) are reads of the name.",
    "Rust: a closure passed to for_each, map, filter, fold and the like on a written iterator chain (iter(), par_bridge(), a range, ...) is a loop; one passed to a method on anything else (Option::map) is not.",
    "Rust: a method call receiver gets a receiver_type when its type is written: self in an impl, an annotated parameter or let, T::f(..), T { .. }, a field or the element of a collection field declared in the same file, a tuple variant pattern of an enum declared in the same file; the base of a field access or write gets one the same way. A later binding of a name replaces the earlier in the whole function; blocks are not scopes.",
    "Each receiver_type records the rule that gave the type (type_rule); the rule reads what is written, never inferred as a compiler would.",
    "Python: a method call receiver gets a receiver_type when its type is written in the file: an annotated parameter or variable (T, m.T, \"T\", T | None, Optional[T]; an annotation holds for the whole function), self in a method, a constructor call (x = T(..), x = m.T(..), T(..).m(); every assignment of x in the function agreeing, None ignored), or a field of a class of the same file (self.x = T(..) or self.x = p with p: T in __init__, self.x: T, x: T in the class body). Which class the name means is read at query time from the file's imports.",
    "Loops and with blocks are structure: being inside one says nothing about how many times or for how long the code runs.",
    "Python: parameters, `x in name` comparisons and names bound to a list literal, list comprehension, list(...) or sorted(...) in a function are recorded as written; a list built otherwise (append, a call's result) is not seen as a list.",
    "A name with more than 8 same-language declarations of a candidate kind gets no candidate edges; the occurrence records the count.",
    "Test markers are observations (Rust #[test] and #[cfg(test)]; Python test*/Test* names; test_*.py, *_test.py, *_tests.py and conftest.py files; tests/ folders; and what a marked declaration holds), each with the criterion that marked it, not evidence that tests ran.",
    "File-local scopes; ordinary comments are preserved in snapshots, not attached to declarations.",
    "Files read individually; no atomic repository snapshot or Git/author authentication.",
    "Parse failures preserve bytes and diagnostics; completeness requires inspecting diagnostics.",
    "Hashes establish consistency, not authenticity; manifest is not signed.",
];

/// Step 5f2 (RD-245): the v11 texts plus three limits of the v12 profile, so its editions say them: the
/// constructions that refuse a file, and two limits of annotations written as strings that v11 already had.
const V12_LIMITS: &[&str] = &[
    "Structural declarations only; no behavioral claims or executed-test evidence.",
    "Rust: no macro expansion, cfg evaluation, cross-file name resolution or call graph.",
    "Python: no import resolution, dynamic dispatch, decorator evaluation or runtime behavior; files that do not parse are diagnostics.",
    "Fields: Rust named struct fields; Python class-body assignments and self.<name> assignments in __init__. Python module variables: names assigned at module level, declared by their first assignment.",
    "Calls, attribute accesses, base classes, names used as values, keyword arguments and patterns link to same-named declarations as candidates; receivers and types are not resolved.",
    "Rust: struct literals, the fields they fill, field writes (x.f = ..., x.f += ...) and the type written in an impl are candidates by name.",
    "A plain name is a use only when it is not bound in its function (parameters, assignments, patterns) and matches a declaration; names in macros, getattr or strings are not seen.",
    "Python: a plain name used as a value or written links only to the top-level declaration of its own file when there is one (module scope); otherwise to every same-named declaration. Imports are not followed.",
    "Python module writes: assignment to a name declared global, and to an item of a module name (x[k] = v); mutating calls (x.update(...)) are reads of the name.",
    "Rust: a closure passed to for_each, map, filter, fold and the like on a written iterator chain (iter(), par_bridge(), a range, ...) is a loop; one passed to a method on anything else (Option::map) is not.",
    "Rust: a method call receiver gets a receiver_type when its type is written: self in an impl, an annotated parameter or let, T::f(..), T { .. }, a field or the element of a collection field declared in the same file, a tuple variant pattern of an enum declared in the same file; the base of a field access or write gets one the same way. A later binding of a name replaces the earlier in the whole function; blocks are not scopes.",
    "Each receiver_type records the rule that gave the type (type_rule); the rule reads what is written, never inferred as a compiler would.",
    "Python: a method call receiver gets a receiver_type when its type is written in the file: an annotated parameter or variable (T, m.T, \"T\", T | None, Optional[T]; an annotation holds for the whole function), self in a method, a constructor call (x = T(..), x = m.T(..), T(..).m(); every assignment of x in the function agreeing, None ignored), or a field of a class of the same file (self.x = T(..) or self.x = p with p: T in __init__, self.x: T, x: T in the class body). Which class the name means is read at query time from the file's imports.",
    "Loops and with blocks are structure: being inside one says nothing about how many times or for how long the code runs.",
    "Python: parameters, `x in name` comparisons and names bound to a list literal, list comprehension, list(...) or sorted(...) in a function are recorded as written; a list built otherwise (append, a call's result) is not seen as a list.",
    "A name with more than 8 same-language declarations of a candidate kind gets no candidate edges; the occurrence records the count.",
    "Test markers are observations (Rust #[test] and #[cfg(test)]; Python test*/Test* names; test_*.py, *_test.py, *_tests.py and conftest.py files; tests/ folders; and what a marked declaration holds), each with the criterion that marked it, not evidence that tests ran.",
    "File-local scopes; ordinary comments are preserved in snapshots, not attached to declarations.",
    "Files read individually; no atomic repository snapshot or Git/author authentication.",
    "Parse failures preserve bytes and diagnostics; completeness requires inspecting diagnostics.",
    "Python (v12): files are read by ruff_python_parser 0.0.24; a file with a t-string or a type parameter default (with or without a call) is refused whole, as a python_construct_not_supported diagnostic.",
    "Python: an annotation written as a string is read by rustpython-parser 0.4.0; when that parser does not read it, its type is dropped without a diagnostic.",
    "Python: an annotation written as a string gives a type reference only when it is a plain name (\"Foo\"); any other string (\"Foo | None\", \"m.Foo\") gives none, without a diagnostic; the receiver type is still read as above.",
    "Hashes establish consistency, not authenticity; manifest is not signed.",
];

/// Step 2.3a: v8 plus the rule that gave each receiver_type, recorded on its node (`type_rule`);
/// in Python, the written type of a method call's receiver (receiver_type) and a class as a
/// candidate of a method call (`modulo.Classe(..)`).
static V9: Registry = Registry {
    identity: crate::EXTRACTOR_V9,
    languages: &[("rs", "rust"), ("py", "python")],
    extractors: &[("rust", &rust::RUST_V8), ("python", &python::PYTHON_V9)],
    limits: V9_LIMITS,
    graph_version: "rust-python-syntax-graph-v6",
    search_limits: V9_SEARCH_LIMITS,
    skipped_dirs: V9_SKIPPED_DIRS,
    max_candidates: Some(8),
    owner_context: true,
};

/// Step 3 (RD-106 to RD-114): v9 plus the identity of each symbol (its SCIP descriptors) and of
/// each occurrence (owner, callee text, order), the order mark and the lambda/closure mark.
/// Same texts as v9; editions of this profile are written with schema version 2.
static V10: Registry = Registry {
    identity: crate::EXTRACTOR_V10,
    languages: &[("rs", "rust"), ("py", "python")],
    extractors: &[("rust", &rust::RUST_V9), ("python", &python::PYTHON_V10)],
    limits: V9_LIMITS,
    graph_version: "rust-python-syntax-graph-v7",
    search_limits: V9_SEARCH_LIMITS,
    skipped_dirs: V9_SKIPPED_DIRS,
    max_candidates: Some(8),
    owner_context: true,
};

/// Step 4 (RD-16, RD-126, RD-131): v10 plus the test mark by place, with the criterion of each mark,
/// and in Python a module symbol owning what no declaration holds. Editions of this profile are
/// written with schema version 3.
static V11: Registry = Registry {
    identity: crate::EXTRACTOR_V11,
    languages: &[("rs", "rust"), ("py", "python")],
    extractors: &[("rust", &rust::RUST_V10), ("python", &python::PYTHON_V11)],
    limits: V11_LIMITS,
    graph_version: "rust-python-syntax-graph-v8",
    search_limits: V9_SEARCH_LIMITS,
    skipped_dirs: V9_SKIPPED_DIRS,
    max_candidates: Some(8),
    owner_context: true,
};

/// Step 5f2 (RD-238 to RD-240): v11 with Python read by ruff_python_parser through `tradutor`; the
/// records keep v11's shape and graph version (RD-244); the limits add three (RD-245). Older editions keep their own reader.
static V12: Registry = Registry {
    identity: crate::EXTRACTOR_V12,
    languages: &[("rs", "rust"), ("py", "python")],
    extractors: &[("rust", &rust::RUST_V10), ("python", &python::PYTHON_V12)],
    limits: V12_LIMITS,
    graph_version: "rust-python-syntax-graph-v8",
    search_limits: V9_SEARCH_LIMITS,
    skipped_dirs: V9_SKIPPED_DIRS,
    max_candidates: Some(8),
    owner_context: true,
};

impl Registry {
    /// Profile used for new editions.
    pub fn current() -> &'static Self {
        &V12
    }

    /// Whether editions of this profile record identities (step 3); they are schema version 2 or more.
    pub fn identities(&self) -> bool {
        std::ptr::eq(self, &V10) || std::ptr::eq(self, &V11) || std::ptr::eq(self, &V12)
    }

    /// Whether editions of this profile mark test code by place, with the criterion (step 4).
    pub fn marks_tests(&self) -> bool {
        std::ptr::eq(self, &V11) || std::ptr::eq(self, &V12)
    }

    /// Edition format version this profile writes and accepts.
    pub fn schema_version(&self) -> u32 {
        if self.marks_tests() { 3 } else if self.identities() { 2 } else { 1 }
    }

    /// Profile that produced an edition; unknown identities are refused, never upgraded.
    pub fn for_identity(identity: &str) -> Option<&'static Self> {
        [&V1, &V2, &V3, &V4, &V5, &V6, &V7, &V8, &V9, &V10, &V11, &V12].into_iter().find(|r| r.identity == identity)
    }

    /// Unlisted extensions are auxiliary: preserved and hashed, never extracted.
    pub fn language(&self, path: &str) -> &'static str {
        let extension = Path::new(path).extension().and_then(|e| e.to_str());
        self.languages
            .iter()
            .find(|(e, _)| Some(*e) == extension)
            .map_or("auxiliary", |(_, language)| language)
    }

    /// Whether directory traversal selects this path. Explicit inputs are always selected.
    pub fn discovers(&self, path: &str) -> bool {
        self.language(path) != "auxiliary"
    }

    pub fn extractor(&self, language: &str) -> Option<&'static dyn Extractor> {
        self.extractors
            .iter()
            .find(|(l, _)| *l == language)
            .map(|(_, extractor)| *extractor)
    }

    pub fn limits(&self) -> Vec<String> {
        self.limits.iter().map(|l| l.to_string()).collect()
    }
}
