//! Step 5b (RD-148; D1 to D7 of the Parada 1): what `/api/calls` and `/api/used-by` declare besides their
//! links: the catalog notices (`notices`) and the seals of each node and link. Nothing recorded changes: the
//! notices come from the graph and from the facts each extractor reads at load.
use librarian_ingest::{
    generate,
    graph::{uses::UseIndex, v2},
    Catalog, Config,
};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Setup {
    root: PathBuf,
    graph: v2::Graph,
    syntax: v2::CallSyntax,
    index: UseIndex,
}

impl Drop for Setup {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn setup(files: &[(&str, &str)]) -> Setup {
    let root = std::env::temp_dir().join(format!("declaracoes5b-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst)));
    for (name, text) in files {
        let path = root.join("pkg").join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let edition = root.join("edition");
    generate(&root, &Config { package_roots: vec![], project: "declaracoes5b".into(), inputs: vec!["pkg".into()] }, &edition).unwrap();
    let catalog = Catalog::load(&edition).unwrap();
    let graph = v2::Graph::build(&catalog);
    let syntax = catalog.call_syntax();
    let index = UseIndex::build(&graph, &syntax);
    Setup { root, graph, syntax, index }
}

/// The one symbol whose label ends with `name` (after `.` or `::`).
fn id(s: &Setup, name: &str) -> String {
    let found: Vec<_> = s.graph.nodes.values().filter(|n| n.category == "symbol" && n.label.rsplit(['.', ':']).next() == Some(name)).collect();
    assert_eq!(found.len(), 1, "{name}: {:?}", found.iter().map(|n| &n.label).collect::<Vec<_>>());
    found[0].id.clone()
}

fn calls(s: &Setup, name: &str, depth: usize, max_nodes: usize) -> Value {
    serde_json::to_value(s.graph.calls_from(&id(s, name), depth, max_nodes, &s.syntax, &BTreeMap::new()).unwrap()).unwrap()
}

fn used_by(s: &Setup, name: &str, max_nodes: usize) -> Value {
    serde_json::to_value(s.index.used_by(&s.graph, &id(s, name), 1, max_nodes).unwrap()).unwrap()
}

/// The notices of an answer with this id, as given.
fn notices<'a>(answer: &'a Value, notice: &str) -> Vec<&'a Value> {
    answer["notices"].as_array().unwrap().iter().filter(|n| n["id"] == notice).collect()
}

fn label(s: &Setup, id: &Value) -> String {
    s.graph.nodes[id.as_str().unwrap()].label.clone()
}

const RUST: &str = r#"pub fn alvo() -> i32 { 1 }

macro_rules! dobra { ($e:expr) => { $e * 2 } }

pub fn chama() -> i32 {
    let v = vec![alvo(), 2];
    println!("pronto");
    let x = dobra!(3);
    assert_eq!(alvo(), 1);
    x + v.len() as i32
}
"#;

#[test]
fn macro_in_calls_declares_each_invocation_that_may_hide_a_call() {
    let s = setup(&[("lib.rs", RUST)]);
    let answer = calls(&s, "chama", 1, 120);
    let found: Vec<(String, Value)> = notices(&answer, "MACRO_NOT_EXPANDED").iter().map(|n| (n["details"]["macro"].as_str().unwrap().to_owned(), n["details"]["calls"].clone())).collect();
    // `println!` writes no call and is not the project's: not declared. `dobra!` is the project's.
    assert_eq!(found, vec![("vec".into(), json!(["alvo"])), ("dobra".into(), json!([])), ("assert_eq".into(), json!(["alvo"]))]);
    let first = notices(&answer, "MACRO_NOT_EXPANDED")[0];
    assert_eq!((first["kind"].as_str(), first["details"]["path"].as_str(), first["details"]["line"].as_u64()), (Some("gap"), Some("pkg/lib.rs"), Some(6)));
    assert_eq!(label(&s, &first["details"]["from"]), s.graph.nodes[&id(&s, "chama")].label);
    assert_eq!(first["message"], "Macro contents are not expanded; calls inside them are not seen.");
    // The calls inside are not links: nothing is read as a call from a macro.
    assert!(answer["links"].as_array().unwrap().is_empty(), "{}", answer["links"]);
}

#[test]
fn macro_in_used_by_declares_the_invocations_that_write_the_seed_as_a_call() {
    let s = setup(&[("lib.rs", RUST)]);
    let answer = used_by(&s, "alvo", 120);
    let found: Vec<(String, String, u64)> = notices(&answer, "MACRO_NOT_EXPANDED")
        .iter()
        .map(|n| (n["details"]["macro"].as_str().unwrap().to_owned(), n["details"]["name"].as_str().unwrap().to_owned(), n["details"]["line"].as_u64().unwrap()))
        .collect();
    assert_eq!(found, vec![("vec".into(), "alvo".into(), 6), ("assert_eq".into(), "alvo".into(), 9)]);
    assert!(notices(&answer, "MACRO_NOT_EXPANDED").iter().all(|n| label(&s, &n["details"]["from"]) == s.graph.nodes[&id(&s, "chama")].label));
    // "May use it", never a link.
    assert!(answer["links"].as_array().unwrap().is_empty(), "{}", answer["links"]);
    assert!(notices(&used_by(&s, "chama", 120), "MACRO_NOT_EXPANDED").is_empty());
}

/// The same file after a first line the parser takes apart: a shebang (taken out before parsing) or an inner
/// attribute (parsed). The `vec!` is on line 6 of the file in both.
const AFTER_SHEBANG: &str = "#!/usr/bin/env rust-script\n\npub fn alvo() -> i32 { 1 }\n\npub fn chama() -> usize {\n    let v = vec![alvo(), 2];\n    v.len()\n}\n";
const AFTER_INNER_ATTRIBUTE: &str = "#![allow(dead_code)]\n\npub fn alvo() -> i32 { 1 }\n\npub fn chama() -> usize {\n    let v = vec![alvo(), 2];\n    v.len()\n}\n";

#[test]
fn the_line_of_a_macro_is_the_line_in_the_file_after_a_shebang_or_an_inner_attribute() {
    for text in [AFTER_SHEBANG, AFTER_INNER_ATTRIBUTE] {
        let first = text.lines().next().unwrap();
        let s = setup(&[("lib.rs", text)]);
        let at = |answer: &Value| -> Vec<(String, u64)> {
            notices(answer, "MACRO_NOT_EXPANDED").iter().map(|n| (n["details"]["macro"].as_str().unwrap().to_owned(), n["details"]["line"].as_u64().unwrap())).collect()
        };
        assert_eq!(at(&calls(&s, "chama", 1, 120)), vec![("vec".into(), 6)], "{first}");
        assert_eq!(at(&used_by(&s, "alvo", 120)), vec![("vec".into(), 6)], "{first}");
        assert_eq!(text.lines().nth(5).unwrap().trim_start().split('!').next(), Some("let v = vec"), "{first}");
    }
}

const PYTHON: &str = r#"def alvo():
    pass


def outro():
    pass


def chama(obj, nome):
    getattr(obj, "alvo")()
    getattr(obj, "nada")
    hasattr(obj, nome)
    outro()
"#;

#[test]
fn getattr_in_calls_is_a_dynamic_access_beside_its_reason() {
    let s = setup(&[("m.py", PYTHON)]);
    let answer = calls(&s, "chama", 1, 120);
    let found: Vec<(String, Value, u64)> = notices(&answer, "DYNAMIC_ACCESS")
        .iter()
        .map(|n| (n["details"]["function"].as_str().unwrap().to_owned(), n["details"]["name"].clone(), n["details"]["line"].as_u64().unwrap()))
        .collect();
    let mut found = found;
    found.sort_by_key(|f| f.2);
    assert_eq!(found, vec![("getattr".into(), json!("alvo"), 10), ("getattr".into(), json!("nada"), 11), ("hasattr".into(), Value::Null, 12)]);
    // Step 5d (RD-196): on the same occurrence, the call goes out of the project by scope (RD-188), a
    // builtin, and the `DYNAMIC_ACCESS` stays beside it (RD-164); it is no longer a gap.
    for occurrence in notices(&answer, "DYNAMIC_ACCESS").iter().map(|n| &n["details"]["occurrence"]) {
        let entry = answer["out_of_project"].as_array().unwrap().iter().find(|u| u["occurrence"] == *occurrence).unwrap();
        assert_eq!((entry["certainty"].as_str(), entry["basis"].as_str()), (Some("full"), Some("scope")));
        assert!(answer["unresolved"].as_array().unwrap().iter().all(|u| u["occurrence"] != *occurrence));
        assert!(notices(&answer, "NO_CANDIDATE_IN_PROJECT").iter().all(|n| n["details"]["occurrence"] != *occurrence));
    }
}

#[test]
fn getattr_in_used_by_only_when_the_fixed_string_is_the_seed_name() {
    let s = setup(&[("m.py", PYTHON)]);
    let equal = used_by(&s, "alvo", 120);
    let found = notices(&equal, "DYNAMIC_ACCESS");
    assert_eq!(found.len(), 1, "{}", equal["notices"]);
    assert_eq!((found[0]["details"]["function"].as_str(), found[0]["details"]["name"].as_str(), found[0]["details"]["line"].as_u64()), (Some("getattr"), Some("alvo"), Some(10)));
    assert_eq!(label(&s, &found[0]["details"]["from"]), "chama");
    assert!(equal["links"].as_array().unwrap().iter().all(|l| l["text"] != "getattr"), "never a link");
    // A string that names something else, or no fixed string: nothing for `outro`.
    assert!(notices(&used_by(&s, "outro", 120), "DYNAMIC_ACCESS").is_empty());
}

#[test]
fn node_limit_in_calls_and_in_used_by_says_where_to_continue() {
    let s = setup(&[("m.py", "def a():\n    pass\n\n\ndef b():\n    pass\n\n\ndef c():\n    pass\n\n\ndef chama():\n    a()\n    b()\n    c()\n\n\ndef u1():\n    a()\n\n\ndef u2():\n    a()\n\n\ndef u3():\n    a()\n")]);
    // `/api/calls`: room for the seed and one more; b and c are cut, each with its notice and its entry of today.
    let answer = calls(&s, "chama", 1, 2);
    let cut: Vec<String> = notices(&answer, "NODE_LIMIT").iter().map(|n| label(&s, &n["details"]["continue_from"][0])).collect();
    assert_eq!(cut, vec!["b", "c"]);
    assert!(notices(&answer, "NODE_LIMIT").iter().all(|n| n["kind"] == "cut"));
    let entries: Vec<&Value> = answer["unresolved"].as_array().unwrap().iter().filter(|u| u["reason"] == "NODE_LIMIT").collect();
    assert_eq!(entries.iter().map(|u| u["to"].clone()).collect::<Vec<_>>(), notices(&answer, "NODE_LIMIT").iter().map(|n| n["details"]["continue_from"][0].clone()).collect::<Vec<_>>());
    // `/api/used-by`: one notice per node left out of the drawing; before, only `truncated`.
    let used = used_by(&s, "a", 2);
    assert_eq!(used["truncated"], true);
    let left: Vec<String> = notices(&used, "NODE_LIMIT").iter().map(|n| label(&s, &n["details"]["node"])).collect();
    let drawn: Vec<String> = used["nodes"].as_array().unwrap().iter().map(|n| n["label"].as_str().unwrap().to_owned()).collect();
    assert_eq!(left.len(), 3, "{left:?}");
    assert_eq!(drawn.len(), 2);
    assert!(left.iter().all(|l| !drawn.contains(l)));
    assert!(notices(&used, "NODE_LIMIT").iter().all(|n| n["details"]["continue_from"] == json!([n["details"]["node"]])));
    assert!(notices(&used_by(&s, "a", 120), "NODE_LIMIT").is_empty());
}

#[test]
fn the_init_an_instantiation_runs_cut_by_the_node_limit_is_declared() {
    let s = setup(&[("m.py", "class Caixa:\n    def __init__(self):\n        pass\n\n\ndef chama():\n    Caixa()\n")]);
    let answer = calls(&s, "chama", 1, 2);
    // The link to the class is in; what it runs did not fit. Before, only `truncated` said so.
    assert_eq!(answer["truncated"], true);
    assert_eq!(answer["links"].as_array().unwrap().len(), 1);
    assert!(answer["unresolved"].as_array().unwrap().is_empty(), "no entry of today: {}", answer["unresolved"]);
    let cut = notices(&answer, "NODE_LIMIT");
    assert_eq!(cut.len(), 1);
    assert_eq!(cut[0]["details"]["continue_from"], json!([id(&s, "__init__")]));
    assert!(notices(&calls(&s, "chama", 1, 120), "NODE_LIMIT").is_empty());
}

#[test]
fn seals_are_always_present_and_come_from_the_occurrence_and_the_symbol() {
    let s = setup(&[("m.py", "def alvo():\n    pass\n\n\ndef outro():\n    pass\n\n\ndef chama():\n    f = lambda: outro()\n    alvo()\n    alvo()\n    return f\n")]);
    let answer = calls(&s, "chama", 1, 120);
    let seals = |text: &str| -> Vec<Value> {
        answer["links"].as_array().unwrap().iter().filter(|l| l["text"] == text).map(|l| l["seals"].clone()).collect()
    };
    assert_eq!(seals("outro"), vec![json!(["INSIDE_LAMBDA"])]);
    assert_eq!(seals("alvo"), vec![json!(["ORDER_DEPENDENT_IDENTITY"]), json!(["ORDER_DEPENDENT_IDENTITY"])]);
    // Empty is written, never left out (D7), on nodes too.
    assert!(answer["nodes"].as_array().unwrap().iter().all(|n| n["seals"] == json!([])), "{}", answer["nodes"]);
    let used = used_by(&s, "alvo", 120);
    assert!(used["links"].as_array().unwrap().iter().all(|l| l["seals"] == json!(["ORDER_DEPENDENT_IDENTITY"])));
    let used = used_by(&s, "outro", 120);
    assert_eq!(used["links"][0]["seals"], json!(["INSIDE_LAMBDA"]));
    // A symbol whose identity depends on order: a name declared twice in the same place.
    let twice = setup(&[("m.py", "def dup():\n    pass\n\n\ndef dup():\n    pass\n\n\ndef chama():\n    dup()\n")]);
    let ids: Vec<String> = twice.graph.nodes.values().filter(|n| n.category == "symbol" && n.label.ends_with("dup")).map(|n| n.id.clone()).collect();
    assert_eq!(ids.len(), 2);
    for seed in &ids {
        let node = &serde_json::to_value(twice.index.used_by(&twice.graph, seed, 1, 120).unwrap()).unwrap()["nodes"][0];
        assert_eq!(node["seals"], json!(["ORDER_DEPENDENT_IDENTITY"]), "{node}");
    }
}

#[test]
fn above_the_candidate_limit_the_notice_gives_the_count_and_the_candidates() {
    let classes: String = (0..9).map(|i| format!("class C{i}:\n    def roda(self):\n        pass\n\n\n")).collect();
    let s = setup(&[("m.py", &format!("{classes}def chama(x):\n    x.roda()\n"))]);
    let answer = calls(&s, "chama", 1, 120);
    let above = notices(&answer, "ABOVE_CANDIDATE_LIMIT");
    assert_eq!(above.len(), 1, "{}", answer["notices"]);
    assert_eq!(above[0]["details"]["count"], 9);
    let mut candidates: Vec<String> = above[0]["details"]["candidates"].as_array().unwrap().iter().map(|c| label(&s, c)).collect();
    candidates.sort();
    assert_eq!(candidates, (0..9).map(|i| format!("C{i}.roda")).collect::<Vec<_>>());
    // The same call, on the side of one of them.
    let used = serde_json::to_value(s.index.used_by(&s.graph, &s.graph.nodes.values().find(|n| n.label == "C3.roda").unwrap().id, 1, 120).unwrap()).unwrap();
    let above = notices(&used, "ABOVE_CANDIDATE_LIMIT");
    assert_eq!(above.len(), 1);
    assert_eq!((above[0]["details"]["count"].as_u64(), above[0]["details"]["candidates"].as_array().map(Vec::len)), (Some(9), Some(9)));
    assert_eq!(used["above_limit"].as_array().unwrap().len(), 1);
}
