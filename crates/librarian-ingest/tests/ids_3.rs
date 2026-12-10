//! Step 3 (RD-106 to RD-114): the identity of each symbol (SCIP descriptors) and of each
//! occurrence (owner, callee text, order), the order mark and the lambda mark, in profile v10.
//! The proof stays the byte range: a line added on top changes every proof id of the file and no
//! identity.
use librarian_ingest::{
    generate, generate_with_profile,
    graph::{v2, OccurrenceIdentity},
    Catalog, Config, EXTRACTOR_V9,
};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

const LIB: &str = "pub mod matrix;\n";

const MATRIX: &str = "use std::ops;

pub struct Matrix<const N: usize> { pub cells: [f64; 4] }
pub struct Tuple { pub x: f64 }

impl ops::Mul for Matrix<4> {
    type Output = Self;
    fn mul(self, other: Self) -> Self { other }
}

impl ops::Mul<Tuple> for Matrix<4> {
    type Output = Tuple;
    fn mul(self, t: Tuple) -> Tuple { t }
}

pub trait Equivalence<T> { fn equivalent(&self, other: &T) -> bool; }

impl Equivalence<Matrix<4>> for Matrix<4> {
    fn equivalent(&self, _other: &Matrix<4>) -> bool { true }
}

impl Tuple {
    pub fn new(x: f64) -> Self { Tuple { x } }
}

impl Tuple {
    pub fn norm(&self) -> f64 { self.x }
}

pub fn outer(v: Vec<f64>) -> f64 {
    fn inner(x: f64) -> f64 { x.abs() }
    let total: f64 = v.iter().map(|x| inner(*x).sqrt()).sum();
    \" \".repeat(1).len() as f64 + \"\".repeat(1).len() as f64 + total
}
";

const BIN_A: &str = "fn main() { renderer::matrix::outer(vec![1.0]); }\n";
const BIN_B: &str = "fn main() { println!(\"b\"); }\n";
const TEST: &str = "#[test]\nfn accepts_equal_values() { assert!(true); }\n";

const MODELS: &str = "from typing import overload


class Check:
    def ping(self, addr):
        return addr

    @property
    def status(self):
        return self._status

    @status.setter
    def status(self, value):
        self._status = value


@overload
def envsecret(s: str) -> str | None: ...


@overload
def envsecret(s: str, default: str) -> str: ...


def envsecret(s, default=None):
    return default


TIMEOUT = int(\"5\")


def views(items, check):
    def helper(x):
        return x
    check.ping(1)
    check.ping(2)
    \"\".join(items)
    \" \".join(items)
    items.sort(key=lambda item: item[0].lower())
    return helper(items)
";

struct Project(PathBuf);

impl Project {
    fn new() -> Self {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("librarian-ids3-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for (path, text) in [
            ("src/lib.rs", LIB),
            ("src/matrix.rs", MATRIX),
            ("src/bin/a.rs", BIN_A),
            ("src/bin/b.rs", BIN_B),
            ("tests/equivalence_boundary.rs", TEST),
            ("hc/__init__.py", ""),
            ("hc/api/__init__.py", ""),
            ("hc/api/models.py", MODELS),
        ] {
            let file = dir.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        Self(dir)
    }

    fn config() -> Config {
        Config { package_roots: vec![], project: "ids".into(), inputs: vec!["src".into(), "tests".into(), "hc".into()] }
    }

    fn edition(&self, name: &str) -> Catalog {
        let path = self.0.join(name);
        generate(&self.0, &Self::config(), &path).unwrap();
        Catalog::load(&path).unwrap()
    }

    fn prepend(&self, path: &str, line: &str) {
        let file = self.0.join(path);
        let text = fs::read_to_string(&file).unwrap();
        fs::write(file, format!("{line}{text}")).unwrap();
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Each symbol's identity by its file and qualified name (the order mark after a space).
fn identities(catalog: &Catalog) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for s in catalog.symbols().values() {
        let path = &catalog.sources()[&s.source_id].path;
        let mark = if s.order_dependent { " [order]" } else { "" };
        let key = format!("{path} {} {}", s.qualified_name, s.chunk_id.rsplit(':').nth(1).unwrap());
        out.insert(key, format!("{}{mark}", s.identity.clone().unwrap()));
    }
    out
}

/// Each occurrence's identity, with its marks, by its kind and label.
fn occurrences(graph: &v2::Graph) -> Vec<(String, OccurrenceIdentity, bool, bool)> {
    let mut out: Vec<_> = graph
        .nodes
        .values()
        .filter(|n| n.category == "occurrence")
        .map(|n| (format!("{} {}", n.kind, n.label), n.occurrence.clone().unwrap(), n.order_dependent, n.inside_lambda))
        .collect();
    out.sort_by(|a, b| (&a.1.owner, &a.0, a.1.order).cmp(&(&b.1.owner, &b.0, b.1.order)));
    out
}

fn find<'a>(ids: &'a BTreeMap<String, String>, key: &str) -> &'a str {
    ids.iter().find(|(k, _)| k.starts_with(key)).unwrap_or_else(|| panic!("{key} in {ids:#?}")).1
}

#[test]
fn rust_descriptors_follow_rust_analyzer() {
    let project = Project::new();
    let ids = identities(&project.edition("e"));
    assert_eq!(find(&ids, "src/lib.rs matrix "), "matrix/");
    assert_eq!(find(&ids, "src/matrix.rs Matrix "), "matrix/Matrix#");
    assert_eq!(find(&ids, "src/matrix.rs Matrix::cells "), "matrix/Matrix#cells.");
    // RD-107: the trait as rust-analyzer writes it.
    assert_eq!(find(&ids, "src/matrix.rs impl ops::Mul for Matrix<4>::mul "), "matrix/impl#[`Matrix<4>`][`Mul<Self>`]mul().");
    assert_eq!(find(&ids, "src/matrix.rs impl ops::Mul<Tuple> for Matrix<4>::mul "), "matrix/impl#[`Matrix<4>`][`Mul<Tuple>`]mul().");
    assert_eq!(find(&ids, "src/matrix.rs impl Equivalence<Matrix<4>> for Matrix<4>::equivalent "),
        "matrix/impl#[`Matrix<4>`][`Equivalence<Self>`]equivalent().");
    assert_eq!(find(&ids, "src/matrix.rs Equivalence::equivalent "), "matrix/Equivalence#equivalent().");
    // Two inherent impls of the same type: the blocks by order, their methods without it.
    assert_eq!(ids.values().filter(|v| v.as_str() == "matrix/impl#[Tuple] [order]").count(), 1);
    assert_eq!(ids.values().filter(|v| v.as_str() == "matrix/impl#[Tuple](+1) [order]").count(), 1);
    assert_eq!(find(&ids, "src/matrix.rs impl Tuple::new "), "matrix/impl#[Tuple]new().");
    assert_eq!(find(&ids, "src/matrix.rs impl Tuple::norm "), "matrix/impl#[Tuple]norm().");
    // RD-108: an item inside a function body belongs to the module.
    assert_eq!(find(&ids, "src/matrix.rs outer::inner "), "matrix/inner().");
    // RD-106: every target outside the library starts with its file's path.
    assert_eq!(find(&ids, "src/bin/a.rs main "), "`src/bin/a.rs`/main().");
    assert_eq!(find(&ids, "src/bin/b.rs main "), "`src/bin/b.rs`/main().");
    assert_eq!(find(&ids, "tests/equivalence_boundary.rs accepts_equal_values "), "`tests/equivalence_boundary.rs`/accepts_equal_values().");
}

#[test]
fn python_descriptors_roles_and_order() {
    let project = Project::new();
    let ids = identities(&project.edition("e"));
    // RD-109: the module between backticks.
    assert_eq!(find(&ids, "hc/api/models.py Check "), "`hc.api.models`/Check#");
    assert_eq!(find(&ids, "hc/api/models.py Check.ping "), "`hc.api.models`/Check#ping().");
    assert_eq!(find(&ids, "hc/api/models.py TIMEOUT "), "`hc.api.models`/TIMEOUT.");
    assert_eq!(find(&ids, "hc/api/models.py views.helper "), "`hc.api.models`/views().helper().");
    // RD-49: the property's setter by its role, never by order.
    let status: Vec<&String> = ids.iter().filter(|(k, _)| k.starts_with("hc/api/models.py Check.status ")).map(|(_, v)| v).collect();
    assert_eq!(status.len(), 2);
    assert!(status.contains(&&"`hc.api.models`/Check#status().".to_string()));
    assert!(status.contains(&&"`hc.api.models`/Check#status(setter).".to_string()));
    // RD-110: overloads go by order, marked.
    let mut envsecret: Vec<&String> = ids.iter().filter(|(k, _)| k.starts_with("hc/api/models.py envsecret ")).map(|(_, v)| v).collect();
    envsecret.sort();
    assert_eq!(envsecret, [
        "`hc.api.models`/envsecret(). [order]",
        "`hc.api.models`/envsecret(+1). [order]",
        "`hc.api.models`/envsecret(+2). [order]",
    ]);
    // Every identity is unique.
    let all: Vec<_> = ids.values().collect();
    let distinct: std::collections::BTreeSet<_> = all.iter().collect();
    assert_eq!(all.len(), distinct.len());
}

#[test]
fn occurrences_by_owner_callee_text_and_order() {
    let project = Project::new();
    let graph = v2::Graph::build(&project.edition("e"));
    let occ = occurrences(&graph);
    let calls = |owner: &str| -> Vec<String> {
        occ.iter()
            .filter(|(k, o, _, _)| o.owner == owner && (k.starts_with("call_observed") || k.starts_with("method_call_observed")))
            .map(|(_, o, order, lambda)| format!("{} {}{}{}", o.callee_text, o.order, if *order { " [order]" } else { "" }, if *lambda { " [lambda]" } else { "" }))
            .collect()
    };
    let mut views = calls("`hc.api.models`/views().");
    views.sort();
    // RD-114: the strings stay as written; the two check.ping go by order, both marked; the call
    // inside the lambda is the function's, marked.
    assert_eq!(views, [
        "\" \".join 1",
        "\"\".join 1",
        "check.ping 1 [order]",
        "check.ping 2 [order]",
        "helper 1",
        "item[0].lower 1 [lambda]",
        "items.sort 1",
    ]);
    let mut outer = calls("matrix/outer().");
    outer.sort();
    assert_eq!(outer, [
        "\" \".repeat 1",
        "\" \".repeat(1).len 1",
        "\"\".repeat 1",
        "\"\".repeat(1).len 1",
        "inner 1 [lambda]",
        "inner(*x).sqrt 1 [lambda]",
        "v.iter 1",
        "v.iter().map 1",
        "v.iter().map(|x|inner(*x).sqrt()).sum 1",
    ]);
    // A call inside a module variable has the variable as its owner (RD-113).
    assert_eq!(calls("`hc.api.models`/TIMEOUT."), ["int 1"]);
    // No two occurrences share an identity.
    let keys: Vec<_> = occ.iter().map(|(k, o, _, _)| (o.owner.clone(), k.split(' ').next().unwrap().replace("method_call_observed", "call_observed"), o.callee_text.clone(), o.order)).collect();
    let distinct: std::collections::BTreeSet<_> = keys.iter().collect();
    assert_eq!(keys.len(), distinct.len());
}

/// The case that breaks every id today (report 06, E): a line on top of a file changes every
/// proof id and no identity, of symbols or of occurrences.
#[test]
fn a_line_on_top_changes_the_proof_and_not_the_identity() {
    let project = Project::new();
    let before = project.edition("before");
    let graph_before = v2::Graph::build(&before);
    project.prepend("src/matrix.rs", "// a comment on top\n");
    project.prepend("hc/api/models.py", "# a comment on top\n");
    let after = project.edition("after");
    let graph_after = v2::Graph::build(&after);
    let proof = |c: &Catalog| c.symbols().keys().cloned().collect::<std::collections::BTreeSet<_>>();
    let changed = proof(&before).difference(&proof(&after)).count();
    assert!(changed > 20, "proof ids of both files change: {changed}");
    let ids = |c: &Catalog| c.symbols().values().map(|s| s.identity.clone().unwrap()).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids(&before), ids(&after));
    let occ = |g: &v2::Graph| occurrences(g).into_iter().map(|(k, o, m, l)| (k, o.owner, o.callee_text, o.order, m, l)).collect::<Vec<_>>();
    assert_eq!(occ(&graph_before), occ(&graph_after));
}

/// RD-112: the old profiles write no identity and stay schema version 1; v10 writes 2 and its
/// editions are refused with any other version.
#[test]
fn identities_only_in_the_v10_profile() {
    let project = Project::new();
    let old = project.0.join("v9");
    generate_with_profile(EXTRACTOR_V9, &project.0, &Project::config(), &old).unwrap();
    let catalog = Catalog::load(&old).unwrap();
    assert_eq!(catalog.manifest().schema_version, 1);
    assert!(catalog.symbols().values().all(|s| s.identity.is_none() && !s.order_dependent));
    let text = fs::read_to_string(old.join("symbols.jsonl")).unwrap();
    assert!(!text.contains("identity") && !text.contains("order_dependent"));
    let graph = serde_json::to_string(&v2::Graph::build(&catalog)).unwrap();
    assert!(!graph.contains("\"identity\"") && !graph.contains("\"occurrence\":{") && !graph.contains("inside_lambda") && !graph.contains("order_dependent"));

    let current = project.edition("v10");
    // Step 4 (RD-131): the current profile is the v11, schema version 3.
    assert_eq!(current.manifest().schema_version, 3);
    let copy = project.0.join("v10-as-1");
    copy_dir(&project.0.join("v10"), &copy);
    let manifest = copy.join("manifest.json");
    let text = fs::read_to_string(&manifest).unwrap().replace("\"schema_version\": 3", "\"schema_version\": 1");
    fs::write(&manifest, text).unwrap();
    assert!(Catalog::load(&copy).is_err());
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &to.join(entry.file_name()));
        } else {
            fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
        }
    }
}
