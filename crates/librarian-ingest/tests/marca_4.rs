//! Step 4 (RD-16, RD-121 to RD-131): the test mark by place, with its criterion (profile v11); the
//! module symbol that owns what no declaration holds; the certainty of each call (full, dashed with a
//! reason, or out of the project); what "what does it call?" and "who uses it?" follow until step 7.
use librarian_ingest::{
    generate, generate_with_profile,
    graph::{uses::UseIndex, v2},
    Catalog, Config, EXTRACTOR_V10,
};
use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Project(PathBuf);

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Project {
    fn new(files: &[(&str, &str)]) -> Self {
        let root = std::env::temp_dir().join(format!("marca4-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst)));
        for (path, text) in files {
            let file = root.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        Project(root)
    }

    fn config(input: &str) -> Config {
        Config { package_roots: vec![], project: "marca4".into(), inputs: vec![input.into()] }
    }

    fn edition(&self, input: &str) -> Catalog {
        let path = self.0.join("edition");
        generate(&self.0, &Self::config(input), &path).unwrap();
        Catalog::load(&path).unwrap()
    }
}

const PYTHON: &[(&str, &str)] = &[
    ("pkg/__init__.py", ""),
    (
        "pkg/curl.py",
        "import pycurl\nimport time\n\n\ndef get(url):\n    c = pycurl.Curl()\n    c.setopt(1, url)\n    time.time()\n    return helper(url)\n\n\ndef helper(url):\n    return url\n",
    ),
    ("pkg/coisa.py", "class Coisa:\n    def so_aqui(self):\n        return self.interno()\n\n    def interno(self):\n        return 1\n\n    def time(self):\n        return 2\n"),
    ("pkg/uso.py", "from pkg.coisa import Coisa\n\n\ndef entrada(o):\n    return o.so_aqui()\n\n\ndef topo():\n    return entrada(Coisa())\n\n\ndef usa_get():\n    from pkg.curl import get\n    return get(\"u\")\n"),
    ("pkg/urls.py", "from pkg.curl import helper\n\nhelper(\"x\")\n"),
    ("pkg/tests/test_curl.py", "class FakeCurl:\n    def setopt(self, k, v):\n        return self.registra(k)\n\n    def registra(self, k):\n        return k\n"),
    ("pkg/tests/apoio.py", "def ajuda():\n    return 1\n"),
    ("pkg/conftest.py", "def fixture_x():\n    return 1\n"),
    ("pkg/test_nomes.py", "class TestAlgo:\n    def caso(self):\n        return 1\n"),
];

fn node<'g>(graph: &'g v2::Graph, label: &str) -> &'g v2::Node {
    let found: Vec<_> = graph.nodes.values().filter(|n| n.category == "symbol" && n.label == label).collect();
    assert_eq!(found.len(), 1, "{label}");
    found[0]
}

fn criterion(catalog: &Catalog, qualified: &str) -> Option<String> {
    let found: Vec<_> = catalog.symbols().values().filter(|s| s.qualified_name == qualified).collect();
    assert_eq!(found.len(), 1, "{qualified}");
    assert_eq!(found[0].is_test, found[0].test_criterion.is_some(), "{qualified}");
    found[0].test_criterion.clone()
}

#[test]
fn python_test_code_is_marked_by_place_with_its_criterion() {
    let project = Project::new(PYTHON);
    let catalog = project.edition("pkg");
    let c = |q: &str| criterion(&catalog, q);
    // The file: `test_*.py`, `conftest.py`; what a marked class holds gets its criterion.
    assert_eq!(c("FakeCurl").as_deref(), Some("file"));
    assert_eq!(c("FakeCurl.setopt").as_deref(), Some("file"));
    assert_eq!(c("fixture_x").as_deref(), Some("file"));
    // The folder: `tests/` without a test file name.
    assert_eq!(c("ajuda").as_deref(), Some("folder"));
    // The name, as before; it comes first, and the class's methods inherit it.
    assert_eq!(c("TestAlgo").as_deref(), Some("name"));
    assert_eq!(c("TestAlgo.caso").as_deref(), Some("name"));
    // Production code: no mark.
    assert_eq!(c("Coisa.so_aqui"), None);
    assert_eq!(c("get"), None);
}

#[test]
fn rust_cfg_test_marks_what_it_holds_and_only_when_it_requires_a_test_build() {
    let project = Project::new(&[(
        "src/lib.rs",
        "pub fn producao() {}\n\n#[cfg(test)]\nmod tests {\n    fn ajuda() {}\n\n    #[test]\n    fn caso() {\n        ajuda();\n    }\n}\n\n#[cfg(all(test, feature = \"x\"))]\nmod com_feature {\n    fn f() {}\n}\n\n#[cfg(any(test, feature = \"x\"))]\nmod qualquer {\n    fn g() {}\n}\n\n#[cfg(not(test))]\nmod fora {\n    fn h() {}\n}\n",
    )]);
    let catalog = project.edition("src");
    let c = |q: &str| criterion(&catalog, q);
    assert_eq!(c("tests").as_deref(), Some("attribute"));
    assert_eq!(c("tests::ajuda").as_deref(), Some("attribute"));
    assert_eq!(c("tests::caso").as_deref(), Some("attribute"));
    assert_eq!(c("com_feature").as_deref(), Some("attribute"));
    assert_eq!(c("com_feature::f").as_deref(), Some("attribute"));
    // `any(test, ..)` and `not(test)` do not require a test build.
    assert_eq!(c("qualquer"), None);
    assert_eq!(c("qualquer::g"), None);
    assert_eq!(c("fora::h"), None);
    assert_eq!(c("producao"), None);
}

#[test]
fn the_v10_profile_is_unchanged() {
    let project = Project::new(PYTHON);
    let path = project.0.join("v10");
    generate_with_profile(EXTRACTOR_V10, &project.0, &Project::config("pkg"), &path).unwrap();
    let catalog = Catalog::load(&path).unwrap();
    assert_eq!(catalog.manifest().schema_version, 2);
    let text = fs::read_to_string(path.join("symbols.jsonl")).unwrap();
    assert!(!text.contains("test_criterion") && !text.contains("\"kind\":\"module\""));
    // Marked by name only, as before: the double is not.
    assert!(!catalog.symbols().values().find(|s| s.qualified_name == "FakeCurl").unwrap().is_test);
    let graph = serde_json::to_string(&v2::Graph::build(&catalog)).unwrap();
    assert!(!graph.contains("test_criterion"));
}

#[test]
fn a_call_no_declaration_holds_belongs_to_the_module() {
    let project = Project::new(PYTHON);
    let catalog = project.edition("pkg");
    let graph = v2::Graph::build(&catalog);
    let syntax = catalog.call_syntax();
    let module = node(&graph, "pkg.urls");
    assert_eq!(module.kind, "module");
    assert_eq!(module.identity.as_deref(), Some("`pkg.urls`/"));
    // Only a file with such an occurrence has one.
    assert!(!graph.nodes.values().any(|n| n.kind == "module" && n.label == "pkg.coisa"));
    // Never a container: the declarations of the file keep no parent.
    assert!(!graph.edges.iter().any(|e| e.kind == "contains" && e.from == module.id));
    // Its call, owned by the module and settled by the import.
    let calls = graph.calls_from(&module.id, 1, 50, &syntax, &BTreeMap::new()).unwrap();
    // A plain call is written by its name.
    let link = calls.links.iter().find(|l| l.text == "helper").unwrap();
    assert_eq!((link.resolution.as_str(), link.certainty), ("import", "full"));
    assert_eq!(graph.nodes[&link.occurrence].occurrence.as_ref().unwrap().owner, "`pkg.urls`/");
}

#[test]
fn each_call_says_its_certainty_and_the_walk_follows_by_rd_129() {
    let project = Project::new(PYTHON);
    let catalog = project.edition("pkg");
    let graph = v2::Graph::build(&catalog);
    let syntax = catalog.call_syntax();
    // Production code reaching a test double: dashed, `TEST_ONLY_CANDIDATE`, never followed.
    let get = node(&graph, "get").id.clone();
    let calls = graph.calls_from(&get, 2, 50, &syntax, &BTreeMap::new()).unwrap();
    let setopt = calls.links.iter().find(|l| l.text == "c.setopt(1, url)").unwrap();
    assert_eq!((setopt.resolution.as_str(), setopt.certainty, setopt.reason.as_deref(), setopt.out_of_project_possible), ("unique", "dashed", Some("TEST_ONLY_CANDIDATE"), Some(true)));
    assert!(!calls.links.iter().any(|l| l.text == "self.registra(k)"), "the double is not walked into");
    // Ruled out by the import, with a same-named method of the project: out of the project.
    let out = calls.out_of_project.iter().find(|o| o.text == "time.time()").unwrap();
    assert_eq!((out.certainty, out.basis.as_str(), out.ruled_out.len()), ("full", "import", 1));
    assert!(!calls.links.iter().any(|l| l.text == "time.time()") && !calls.unresolved.iter().any(|u| u.text == "time.time()"));
    // No same-named declaration at all: step 5d (RD-188), the import still sends it out of the project.
    let curl = calls.out_of_project.iter().find(|o| o.text == "pycurl.Curl()").unwrap();
    assert_eq!((curl.certainty, curl.basis.as_str(), curl.ruled_out.len()), ("full", "import", 0));
    assert!(!calls.unresolved.iter().any(|u| u.text == "pycurl.Curl()"));
    // Confirmed by the scope: full.
    let helper = calls.links.iter().find(|l| l.text == "helper").unwrap();
    assert_eq!((helper.resolution.as_str(), helper.certainty, helper.reason.as_deref()), ("scope", "full", None));
    // By the written name alone: dashed, `SINGLE_SAME_NAME_CANDIDATE`, and followed until step 7.
    let entrada = node(&graph, "entrada").id.clone();
    let calls = graph.calls_from(&entrada, 2, 50, &syntax, &BTreeMap::new()).unwrap();
    let so_aqui = calls.links.iter().find(|l| l.text == "o.so_aqui()").unwrap();
    assert_eq!((so_aqui.resolution.as_str(), so_aqui.certainty, so_aqui.reason.as_deref()), ("unique", "dashed", Some("SINGLE_SAME_NAME_CANDIDATE")));
    assert!(calls.links.iter().any(|l| l.text == "self.interno()"), "followed until step 7 (RD-129)");
}

#[test]
fn who_uses_it_sees_a_dashed_link_as_a_possible_use() {
    let project = Project::new(PYTHON);
    let catalog = project.edition("pkg");
    let graph = v2::Graph::build(&catalog);
    let index = UseIndex::build(&graph, &catalog.call_syntax());
    // By the name alone: possible, and the walk goes on through it until step 7.
    let uses = index.used_by(&graph, &node(&graph, "Coisa.so_aqui").id, 2, 50).unwrap();
    let direct = uses.links.iter().find(|u| u.text == "o.so_aqui()").unwrap();
    assert_eq!((direct.kind, direct.certainty, direct.reason), ("possible", Some("dashed"), Some("SINGLE_SAME_NAME_CANDIDATE")));
    assert!(uses.nodes.iter().any(|n| n.label == "topo"));
    // Test only: possible, and the walk stops there.
    let uses = index.used_by(&graph, &node(&graph, "FakeCurl.setopt").id, 2, 50).unwrap();
    assert!(uses.links.iter().any(|u| u.text == "c.setopt(1, url)" && u.kind == "possible" && u.reason == Some("TEST_ONLY_CANDIDATE")));
    assert!(!uses.nodes.iter().any(|n| n.label == "usa_get"));
}

