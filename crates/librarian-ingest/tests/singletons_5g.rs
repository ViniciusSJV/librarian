//! Step 5g (RD-252 to RD-257): the singletons of a module of the project. A name the module binds once, at its
//! own level, by `Class(...)` (a class of the project) is exactly of that class: the call through it is a full
//! link, basis `type`, to the method the class or a project ancestor has by the linearization (C3), with no
//! dispatch to subclasses, unless the construction may change. It reaches the call by the forms the scope reads:
//! the name in its own file, `from m import name [as h]` (in the module or in a function), up to three re-exports,
//! `mod.name.m()`. It is not a singleton when a production file writes it from outside its module (the "final"
//! checked, RD-253); a test's writes and patches do not change the answer (RD-254). And a gap to a module whose
//! file was not read says so (`module_not_read`, RD-257).
//!
//! Each case that guards (the rule must not apply) has a control in the same test: the same project without the
//! condition that blocks gives the full link. Without it, the test would pass with the rule switched off.
use librarian_ingest::{generate, generate_with_profile, graph::v2, Catalog, Config, EXTRACTOR_V11};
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

struct Setup {
    _project: Project,
    graph: v2::Graph,
    syntax: v2::CallSyntax,
}

/// The service module most cases import: `s = C()`, with `C` a subclass of `Base`, a subclass `D` that
/// overrides `f`, and `g`, a method of `C` with a homonym in another class (so that, without the rule, the call
/// is dashed).
const SVC: &str = "class Base:
    def f(self):
        return 1


class C(Base):
    def f(self):
        return 2

    def g(self):
        return 3


class D(C):
    def f(self):
        return 4


s = C()
";

/// The homonyms of `g` and `f` out of the hierarchy, in a module of their own.
const OTHER: &str = "class Other:
    def f(self):
        return 5

    def g(self):
        return 6
";

/// A project of these files, analysed in the folders given (by default `app` and, when there is one, `tests`),
/// generated with the current profile or the one given.
fn project_with(files: &[(&str, &str)], inputs: &[&str], profile: Option<&str>) -> Setup {
    let root = std::env::temp_dir().join(format!("singletons5g-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst)));
    let _ = fs::remove_dir_all(&root);
    for (path, text) in files {
        let file = root.join("project").join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    let project = Project(root);
    let edition = project.0.join("edition");
    let config = Config { project: "singletons5g".into(), inputs: inputs.iter().map(|i| i.to_string()).collect(), package_roots: vec![] };
    match profile {
        None => generate(&project.0.join("project"), &config, &edition).unwrap(),
        Some(identity) => generate_with_profile(identity, &project.0.join("project"), &config, &edition).unwrap(),
    };
    let catalog = Catalog::load(&edition).unwrap();
    let graph = v2::Graph::build(&catalog);
    let syntax = catalog.call_syntax();
    Setup { _project: project, graph, syntax }
}

/// The project with `app/__init__.py`, `app/svc.py` (SVC) and `app/other.py` (OTHER), plus the files given (a
/// file given with one of these paths replaces it).
fn project(files: &[(&str, &str)]) -> Setup {
    let mut all: BTreeMap<&str, &str> = [("app/__init__.py", ""), ("app/svc.py", SVC), ("app/other.py", OTHER)].into_iter().collect();
    all.extend(files.iter().copied());
    let files: Vec<(&str, &str)> = all.into_iter().collect();
    let tests = files.iter().any(|(p, _)| p.starts_with("tests/"));
    let inputs: &[&str] = if tests { &["app", "tests"] } else { &["app"] };
    project_with(&files, inputs, None)
}

fn symbol(graph: &v2::Graph, label: &str) -> String {
    let found: Vec<_> = graph.nodes.values().filter(|n| n.category == "symbol" && n.label == label).collect();
    assert_eq!(found.len(), 1, "{label}");
    found[0].id.clone()
}

/// What `/api/calls` answers for a call of `caller`, by its text, in one line: `out:<basis>`, `gap:<reason>` (with
/// `[<detail>=<module>]` when the gap's notice names a module), or `<certainty>:<resolution>:<basis>[:<reason>]`
/// with the targets, each by its module and label (`app.svc:C.g`) and sorted.
fn answer(s: &Setup, caller: &str, text: &str) -> String {
    let calls = s.graph.calls_from(&symbol(&s.graph, caller), 1, 50, &s.syntax, &BTreeMap::new()).unwrap();
    let mut found: Vec<String> = vec![];
    found.extend(calls.out_of_project.iter().filter(|o| o.text == text).map(|o| format!("out:{}", o.basis)));
    for u in calls.unresolved.iter().filter(|u| u.text == text) {
        let detail = calls
            .notices
            .iter()
            .filter(|n| n["details"]["occurrence"] == u.occurrence.as_str() && n["id"] == u.reason.as_str())
            .flat_map(|n| {
                ["module_not_analysed", "module_not_read"].into_iter().filter_map(|d| n["details"][d].as_str().map(|m| format!("[{d}={m}]"))).collect::<Vec<_>>()
            })
            .collect::<String>();
        found.push(format!("gap:{}{detail}", u.reason));
    }
    let links: Vec<_> = calls.links.iter().filter(|l| l.text == text).collect();
    if let Some(l) = links.first() {
        let mut targets: Vec<String> = links.iter().map(|l| target(s, &l.to)).collect();
        targets.sort();
        let reason = l.reason.as_deref().map(|r| format!(":{r}")).unwrap_or_default();
        found.push(format!("{}:{}:{}{reason} {}", l.certainty, l.resolution, l.basis, targets.join(" | ")));
    }
    assert_eq!(found.len(), 1, "{caller}: {text}: {found:?}");
    found.remove(0)
}

/// A target by its module and label: `app.svc:C.g`, from its identity (`` `app.svc`/C#g(). ``).
fn target(s: &Setup, id: &str) -> String {
    let node = &s.graph.nodes[id];
    let module = node.identity.as_deref().and_then(|i| i.split('`').nth(1)).unwrap_or("?");
    format!("{module}:{}", node.label)
}

/// The full link the rule gives to `C.g` of `app/svc.py`.
const FULL_G: &str = "full:type:type app.svc:C.g";

// ---------------------------------------------------------------------------------------------------------------
// The forms that reach the singleton (falha com a regra desligada: sim)
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn import_with_as_gives_the_full_link_to_the_class_method() {
    let s = project(&[("app/uso.py", "from app.svc import s as x\n\n\ndef u():\n    return x.g()\n")]);
    assert_eq!(answer(&s, "u", "x.g()"), FULL_G);
}

#[test]
fn every_form_the_scope_reads_gives_the_full_link() {
    let s = project(&[
        // The re-export by `__init__.py`.
        ("app/__init__.py", "from .svc import s\n"),
        (
            "app/uso.py",
            "from app.svc import s\nimport app.svc as mod\nimport app.svc\nfrom app import s as via_init\n\n\n\
def direto():\n    return s.g()\n\n\n\
def dentro():\n    from app.svc import s as y\n    return y.g()\n\n\n\
def pelo_modulo():\n    return mod.s.g()\n\n\n\
def pelo_caminho():\n    return app.svc.s.g()\n\n\n\
def reexportado():\n    return via_init.g()\n",
        ),
    ]);
    assert_eq!(answer(&s, "direto", "s.g()"), FULL_G);
    assert_eq!(answer(&s, "dentro", "y.g()"), FULL_G);
    assert_eq!(answer(&s, "pelo_modulo", "mod.s.g()"), FULL_G);
    assert_eq!(answer(&s, "pelo_caminho", "app.svc.s.g()"), FULL_G);
    assert_eq!(answer(&s, "reexportado", "via_init.g()"), FULL_G);
}

#[test]
fn up_to_three_re_exports_and_not_four() {
    let s = project(&[
        ("app/a1/__init__.py", "from app.svc import s\n"),
        ("app/a2/__init__.py", "from app.a1 import s\n"),
        ("app/a3/__init__.py", "from app.a2 import s\n"),
        ("app/a4/__init__.py", "from app.a3 import s\n"),
        ("app/uso.py", "from app.a3 import s as tres\nfrom app.a4 import s as quatro\n\n\ndef tres_saltos():\n    return tres.g()\n\n\ndef quatro_saltos():\n    return quatro.g()\n"),
    ]);
    assert_eq!(answer(&s, "tres_saltos", "tres.g()"), FULL_G);
    assert!(!answer(&s, "quatro_saltos", "quatro.g()").starts_with("full"));
}

// ---------------------------------------------------------------------------------------------------------------
// The use in its own file: full, as before the step (guard)
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn guard_the_use_in_its_own_file_stays_full() {
    let s = project(&[("app/svc.py", &format!("{SVC}\n\ndef no_arquivo():\n    return s.g()\n"))]);
    assert_eq!(answer(&s, "no_arquivo", "s.g()"), FULL_G);
}

// ---------------------------------------------------------------------------------------------------------------
// The name bound more than once, or under a condition (guard, with its control)
// ---------------------------------------------------------------------------------------------------------------

const USO_R: &str = "from app.r import s\n\n\ndef u():\n    return s.g()\n";

fn r_module(body: &str) -> String {
    format!("from app.svc import C, D\n\n\n{body}")
}

#[test]
fn guard_a_name_bound_in_an_if_a_try_twice_or_in_both_branches_is_not_a_singleton() {
    let cases = [
        ("no if", "if True:\n    s = C()\n"),
        ("no try", "try:\n    s = C()\nexcept Exception:\n    pass\n"),
        ("duas vezes", "s = C()\ns = C()\n"),
        // The `email_sender` (`polar/email/sender.py:246-251`): annotated, then bound in both branches.
        ("anotado e nos dois ramos", "s: C\nif True:\n    s = C()\nelse:\n    s = D()\n"),
        // The same class in both branches (RD-252, (c)): out as well.
        ("a mesma classe nos dois ramos", "if True:\n    s = C()\nelse:\n    s = C()\n"),
        ("e um def", "s = C()\n\n\ndef s():\n    return 1\n"),
        ("e um for", "s = C()\nfor s in []:\n    pass\n"),
        ("e um with", "s = C()\nwith open('x') as s:\n    pass\n"),
        ("e um del", "s = C()\ndel s\n"),
        ("e um import", "s = C()\nfrom app.other import Other as s\n"),
        ("e um global numa funcao", "s = C()\n\n\ndef troca():\n    global s\n    s = D()\n"),
        ("sob TYPE_CHECKING", "from typing import TYPE_CHECKING\nif TYPE_CHECKING:\n    s = C()\n"),
    ];
    for (name, body) in cases {
        let s = project(&[("app/r.py", &r_module(body)), ("app/uso.py", USO_R)]);
        let got = answer(&s, "u", "s.g()");
        // "e um import" binds `s` last to the class `Other`: the rule of a class's name (2.4d-0) gives `Other.g`.
        assert_ne!(got, FULL_G, "{name}: {got}");
    }
    // Control: the same project with the name bound once.
    let s = project(&[("app/r.py", &r_module("s = C()\n")), ("app/uso.py", USO_R)]);
    assert_eq!(answer(&s, "u", "s.g()"), FULL_G);
}

// ---------------------------------------------------------------------------------------------------------------
// The "final" checked (RD-253): a production file that writes the name from outside its module
// ---------------------------------------------------------------------------------------------------------------

const USO: &str = "from app.svc import s\n\n\ndef u():\n    return s.g()\n";

#[test]
fn a_write_from_outside_the_module_in_production_takes_the_name_out() {
    let forms = [
        ("atribuicao", "import app.svc as m\n\n\ndef troca():\n    m.s = None\n"),
        ("aumentada", "import app.svc as m\n\n\ndef troca():\n    m.s += 1\n"),
        ("anotada", "import app.svc as m\nfrom app.svc import C\n\n\ndef troca():\n    m.s: C = C()\n"),
        ("del", "import app.svc as m\n\n\ndef troca():\n    del m.s\n"),
        ("setattr literal", "import app.svc as m\n\n\ndef troca():\n    setattr(m, \"s\", None)\n"),
        ("delattr literal", "import app.svc as m\n\n\ndef troca():\n    delattr(m, \"s\")\n"),
        ("import a.b sem as", "import app.svc\n\n\ndef troca():\n    app.svc.s = None\n"),
        ("from pacote import modulo", "from app import svc\n\n\ndef troca():\n    svc.s = None\n"),
        ("import dentro da funcao", "def troca():\n    import app.svc as m\n    m.s = None\n"),
        ("numa tupla", "import app.svc as m\n\n\ndef troca():\n    m.s, x = None, 1\n"),
        ("no nivel do modulo", "import app.svc as m\nm.s = None\n"),
    ];
    for (name, writer) in forms {
        let s = project(&[("app/uso.py", USO), ("app/mexe.py", writer)]);
        let got = answer(&s, "u", "s.g()");
        assert!(!got.starts_with("full"), "{name}: {got}");
    }
    // Through a re-export: `pkg.s = …` where `pkg/__init__.py` re-exports it.
    let s = project(&[("app/__init__.py", "from .svc import s\n"), ("app/uso.py", USO), ("app/mexe.py", "import app\n\n\ndef troca():\n    app.s = None\n")]);
    assert!(!answer(&s, "u", "s.g()").starts_with("full"));
    // Control: the same project without the write, and with a write that is not to the module (a variable, a
    // module's other name, the module's own file).
    let s = project(&[("app/uso.py", USO)]);
    assert_eq!(answer(&s, "u", "s.g()"), FULL_G);
    let s = project(&[
        ("app/uso.py", USO),
        ("app/mexe.py", "import app.svc as m\n\n\ndef troca(obj):\n    obj.s = None\n    m.outro = None\n    setattr(m, \"s\" + \"\", None)\n"),
        ("app/svc.py", &format!("{SVC}\n\nimport app.svc as eu\neu.s = s\n")),
    ]);
    assert_eq!(answer(&s, "u", "s.g()"), FULL_G);
}

#[test]
fn the_same_write_in_a_test_file_keeps_the_singleton() {
    for (path, _) in [("tests/test_mexe.py", ()), ("app/test_mexe.py", ()), ("app/mexe_test.py", ()), ("app/mexe_tests.py", ()), ("app/conftest.py", ())] {
        let s = project(&[("app/uso.py", USO), (path, "import app.svc as m\n\n\ndef test_troca():\n    m.s = None\n    setattr(m, \"s\", None)\n")]);
        assert_eq!(answer(&s, "u", "s.g()"), FULL_G, "{path}");
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The class: by the singleton's module, exact, by C3
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn the_class_is_the_one_the_singleton_s_module_imports_not_its_homonym() {
    let s = project(&[
        ("app/a.py", "class Svc:\n    def g(self):\n        return 1\n"),
        ("app/b.py", "class Svc:\n    def g(self):\n        return 2\n"),
        ("app/sb.py", "from app.b import Svc\n\nservico = Svc()\n"),
        ("app/uso.py", "from app.sb import servico\n\n\ndef u():\n    return servico.g()\n"),
    ]);
    assert_eq!(answer(&s, "u", "servico.g()"), "full:type:type app.b:Svc.g");
}

#[test]
fn a_subclass_that_overrides_the_method_is_not_dispatched_to() {
    let s = project(&[("app/uso.py", "from app.svc import s\n\n\ndef u():\n    return s.f()\n")]);
    assert_eq!(answer(&s, "u", "s.f()"), "full:type:type app.svc:C.f");
}

#[test]
fn when_the_construction_may_change_the_dispatch_of_today() {
    // `Other.f` is a homonym out of the hierarchy: the dispatch lists `C.f` and `D.f`, the name would list all three.
    for (name, class) in [
        ("__new__", "class C(Base):\n    def __new__(cls):\n        return super().__new__(cls)\n\n    def f(self):\n        return 2\n"),
        ("decorador de classe", "def deco(k):\n    return k\n\n\n@deco\nclass C(Base):\n    def f(self):\n        return 2\n"),
        ("metaclasse", "class Meta(type):\n    pass\n\n\nclass C(Base, metaclass=Meta):\n    def f(self):\n        return 2\n"),
    ] {
        let svc = format!("class Base:\n    def f(self):\n        return 1\n\n\n{class}\n\nclass D(C):\n    def f(self):\n        return 4\n\n\ns = C()\n");
        let s = project(&[("app/svc.py", &svc), ("app/uso.py", "from app.svc import s\n\n\ndef u():\n    return s.f()\n")]);
        let got = answer(&s, "u", "s.f()");
        // Exactly the two bodies the dispatch lists (by the name, `Base.f` and `Other.f` would be there too).
        assert_eq!(got.split_once(' ').map(|(_, t)| t), Some("app.svc:C.f | app.svc:D.f"), "{name}: {got}");
        assert!(!got.starts_with("full"), "{name}: {got}");
    }
}

#[test]
fn multiple_inheritance_by_c3_not_by_the_first_base() {
    // In depth, `M → A → X` finds `X.f`; by C3, `M, A, B, X` finds `B.f`.
    let s = project(&[
        ("app/m.py", "class X:\n    def f(self):\n        return 1\n\n\nclass A(X):\n    pass\n\n\nclass B(X):\n    def f(self):\n        return 2\n\n\nclass M(A, B):\n    pass\n\n\nmulti = M()\n"),
        ("app/uso.py", "from app.m import multi\n\n\ndef u():\n    return multi.f()\n"),
    ]);
    assert_eq!(answer(&s, "u", "multi.f()"), "full:type:type app.m:B.f");
}

// ---------------------------------------------------------------------------------------------------------------
// Guards that stay as before the step, each with its control
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn guard_a_local_variable_of_the_singleton_s_name_hides_it() {
    let s = project(&[(
        "app/uso.py",
        "from app.svc import s\nfrom app.other import Other\n\n\n\
def local():\n    s = Other()\n    return s.g()\n\n\n\
def parametro(s):\n    return s.g()\n\n\n\
def controle():\n    return s.g()\n",
    )]);
    assert_eq!(answer(&s, "local", "s.g()"), "full:type:type app.other:Other.g");
    assert!(!answer(&s, "parametro", "s.g()").starts_with("full"));
    assert_eq!(answer(&s, "controle", "s.g()"), FULL_G);
}

#[test]
fn a_patch_in_a_test_does_not_change_the_answer() {
    let s = project(&[
        ("app/uso.py", USO),
        (
            "tests/test_uso.py",
            "from unittest.mock import patch\nimport app.svc as svc\nfrom app.svc import s\nfrom app.uso import u\n\n\n\
class Falso:\n    def g(self):\n        return 0\n\n\n\
def test_u(mocker, monkeypatch):\n    mocker.patch(\"app.svc.s.g\")\n    monkeypatch.setattr(svc, \"s\", Falso())\n    patch.object(svc, \"s\", Falso())\n    return s.g()\n",
        ),
    ]);
    assert_eq!(answer(&s, "u", "s.g()"), FULL_G);
    assert_eq!(answer(&s, "test_u", "s.g()"), FULL_G);
}

#[test]
fn a_method_with_overload_reaches_the_body() {
    let svc = "from typing import overload\n\n\nclass C:\n    @overload\n    def h(self, x: int) -> int: ...\n\n    @overload\n    def h(self, x: str) -> str: ...\n\n    def h(self, x):\n        return x\n\n    def g(self):\n        return 3\n\n\ns = C()\n";
    let s = project(&[("app/svc.py", svc), ("app/uso.py", "from app.svc import s\n\n\ndef u():\n    return s.h(1)\n\n\ndef controle():\n    return s.g()\n")]);
    // Step 5h (RD-256; spec-05h, item 5): exactly the `def` with the body, the third `h` of the class.
    assert_eq!(answer(&s, "u", "s.h(1)"), "full:type:type app.svc:C.h");
    let calls = s.graph.calls_from(&symbol(&s.graph, "u"), 1, 50, &s.syntax, &BTreeMap::new()).unwrap();
    let declared = s.graph.edges.iter().find(|e| e.kind == "declares" && e.to == calls.links[0].to).unwrap();
    assert_eq!((declared.evidence.path.as_str(), declared.evidence.start_line), ("app/svc.py", 11));
    assert_eq!(answer(&s, "controle", "s.g()"), FULL_G);
}

#[test]
fn guard_a_base_from_outside_before_the_method_stays_as_before() {
    let svc = "from httpx_oauth import OAuth2\n\n\nclass Cliente(OAuth2):\n    def g(self):\n        return 3\n\n\ns = Cliente()\n";
    let s = project(&[
        ("app/svc.py", svc),
        ("app/k.py", "class K:\n    def refresh_token(self):\n        return 1\n"),
        ("app/uso.py", "from app.svc import s\n\n\ndef u():\n    return s.refresh_token()\n\n\ndef controle():\n    return s.g()\n"),
    ]);
    assert_eq!(answer(&s, "u", "s.refresh_token()"), "dashed:unique:name:SINGLE_SAME_NAME_CANDIDATE app.k:K.refresh_token");
    assert_eq!(answer(&s, "controle", "s.g()"), "full:type:type app.svc:Cliente.g");
}

#[test]
fn guard_a_class_from_outside_is_not_a_singleton_of_the_project() {
    let s = project(&[
        ("app/rotas.py", "from fastapi import APIRouter\n\nrouter = APIRouter()\n"),
        ("app/k.py", "class K:\n    def get(self):\n        return 1\n"),
        ("app/uso.py", "from app.rotas import router\nfrom app.svc import s\n\n\ndef u():\n    return router.get()\n\n\ndef controle():\n    return s.g()\n"),
    ]);
    assert!(!answer(&s, "u", "router.get()").starts_with("full"));
    assert_eq!(answer(&s, "controle", "s.g()"), FULL_G);
}

// ---------------------------------------------------------------------------------------------------------------
// The second order (RD-190, RD-253)
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn the_second_order_by_the_written_return_of_the_method() {
    let svc = "class R:\n    def n(self):\n        return 1\n\n\nclass Q:\n    def n(self):\n        return 2\n\n\nclass C:\n    def f(self) -> R:\n        return R()\n\n\nclass Z:\n    def f(self) -> Q:\n        return Q()\n\n\ns = C()\n";
    let s = project(&[("app/svc.py", svc), ("app/uso.py", "from app.svc import s\n\n\ndef u():\n    x = s.f()\n    return x.n()\n")]);
    assert_eq!(answer(&s, "u", "s.f()"), "full:type:type app.svc:C.f");
    assert_eq!(answer(&s, "u", "x.n()"), "full:type:type app.svc:R.n");
}

// ---------------------------------------------------------------------------------------------------------------
// The file not read (RD-257)
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn a_gap_to_a_module_whose_file_was_not_read_says_so() {
    let s = project_with(
        &[
            ("app/__init__.py", ""),
            // Refused by the reader (a t-string, RD-238) and a syntax error.
            ("app/tstr.py", "def h():\n    return 1\n\n\ny = t\"valor {h()}\"\n"),
            ("app/quebrado.py", "def z(:\n    return 1\n"),
            ("app/lido.py", "def ok():\n    return 1\n"),
            // `app.fora.mod` has no file: under `app`, a root of the project (R1), it is `module_not_analysed`.
            (
                "app/uso.py",
                "from app.tstr import h\nimport app.quebrado as q\nimport app.quebrado\nfrom app.fora.mod import w\nfrom app.lido import nada\n\n\n\
def pelo_nome():\n    return h()\n\n\ndef pelo_modulo():\n    return q.z()\n\n\ndef pelo_caminho():\n    return app.quebrado.z()\n\n\n\
def nao_analisado():\n    return w()\n\n\ndef lido_sem_o_nome():\n    return nada()\n",
            ),
        ],
        &["app"],
        None,
    );
    assert_eq!(answer(&s, "pelo_nome", "h"), "gap:NO_CANDIDATE_IN_PROJECT[module_not_read=app.tstr]");
    assert_eq!(answer(&s, "pelo_modulo", "q.z()"), "gap:NO_CANDIDATE_IN_PROJECT[module_not_read=app.quebrado]");
    assert_eq!(answer(&s, "pelo_caminho", "app.quebrado.z()"), "gap:NO_CANDIDATE_IN_PROJECT[module_not_read=app.quebrado]");
    // The module with no file stays as before: `module_not_analysed`.
    assert_eq!(answer(&s, "nao_analisado", "w"), "gap:NO_CANDIDATE_IN_PROJECT[module_not_analysed=app.fora.mod]");
    // A module that was read says nothing more.
    assert_eq!(answer(&s, "lido_sem_o_nome", "nada"), "gap:NO_CANDIDATE_IN_PROJECT");
}

/// Step 5g, P3 (RD-272): through a relative import, the detail names the module by its absolute name, resolved
/// against the calling file (`app.svc`, not `.svc`), as `module_not_analysed` does. Without it, the same `.svc`
/// could be any package's `svc`.
#[test]
fn a_relative_import_to_a_file_not_read_names_the_module_absolutely() {
    let s = project_with(
        &[
            ("app/__init__.py", ""),
            // Both refused by the reader (a t-string, RD-238).
            ("app/svc.py", "class C:\n    def g(self):\n        return 1\n\n\ns = C()\ny = t\"valor {s}\"\n"),
            ("app/tx.py", "def h():\n    return 1\n\n\ny = t\"valor {h()}\"\n"),
            ("app/uso.py", "from .svc import s\nfrom . import svc\n\n\ndef pelo_nome():\n    return s.g()\n\n\ndef pelo_modulo():\n    return svc.s.g()\n"),
            ("app/sub/__init__.py", ""),
            ("app/sub/uso.py", "from .. import tx\nfrom ..tx import h\n\n\ndef de_cima():\n    return tx.h()\n\n\ndef de_cima_pelo_nome():\n    return h()\n"),
        ],
        &["app"],
        None,
    );
    let found = [answer(&s, "pelo_nome", "s.g()"), answer(&s, "pelo_modulo", "svc.s.g()"), answer(&s, "de_cima", "tx.h()"), answer(&s, "de_cima_pelo_nome", "h")];
    assert_eq!(
        found,
        [
            "gap:NO_CANDIDATE_IN_PROJECT[module_not_read=app.svc]",
            "gap:NO_CANDIDATE_IN_PROJECT[module_not_read=app.svc]",
            "gap:NO_CANDIDATE_IN_PROJECT[module_not_read=app.tx]",
            "gap:NO_CANDIDATE_IN_PROJECT[module_not_read=app.tx]",
        ]
    );
}

/// An edition of an older profile (v11, rustpython-parser) is read with its own reader when it is opened: a file
/// that reader does not parse is a file not read there, and the singletons are read as well.
#[test]
fn an_older_edition_says_module_not_read_and_reads_the_singletons() {
    let files = [
        ("app/__init__.py", ""),
        ("app/svc.py", SVC),
        ("app/other.py", OTHER),
        // `except A, B:` (Python 3.14): v11 does not parse it, v12 does.
        ("app/pedido.py", "def paga():\n    try:\n        return 1\n    except ValueError, KeyError:\n        return 2\n"),
        ("app/uso.py", "from app.pedido import paga\nfrom app.svc import s\n\n\ndef u():\n    paga()\n    return s.g()\n"),
    ];
    let old = project_with(&files, &["app"], Some(EXTRACTOR_V11));
    assert_eq!(answer(&old, "u", "paga"), "gap:NO_CANDIDATE_IN_PROJECT[module_not_read=app.pedido]");
    assert_eq!(answer(&old, "u", "s.g()"), FULL_G);
    let new = project_with(&files, &["app"], None);
    assert_eq!(answer(&new, "u", "paga"), "full:import:import app.pedido:paga");
}

// ---------------------------------------------------------------------------------------------------------------
// The cases the table does not have
// ---------------------------------------------------------------------------------------------------------------

/// (a) `from m import s` and, in the same file, `s` bound again: the import is not the only binding.
#[test]
fn extra_a_the_imported_name_bound_again_in_the_same_file() {
    for (name, uso) in [
        ("religado", "from app.svc import s\nfrom app.other import Other\n\ns = Other()\n\n\ndef u():\n    return s.g()\n"),
        ("try ImportError", "try:\n    from app.svc import s\nexcept ImportError:\n    s = None\n\n\ndef u():\n    return s.g()\n"),
        ("religado antes", "from app.other import Other\n\ns = Other()\nfrom app.svc import s\n\n\ndef u():\n    return s.g()\n"),
    ] {
        let s = project(&[("app/uso.py", uso)]);
        let got = answer(&s, "u", "s.g()");
        assert_ne!(got, FULL_G, "{name}");
    }
    // Control.
    let s = project(&[("app/uso.py", USO)]);
    assert_eq!(answer(&s, "u", "s.g()"), FULL_G);
}

/// (b) The name bound again in the `__init__.py` that re-exports it.
#[test]
fn extra_b_the_name_bound_again_in_the_re_exporting_init() {
    let uso = "from app import s\n\n\ndef u():\n    return s.g()\n";
    let s = project(&[("app/__init__.py", "from .svc import s\nfrom .other import Other\n\ns = Other()\n"), ("app/uso.py", uso)]);
    assert_ne!(answer(&s, "u", "s.g()"), FULL_G);
    // Bound in the two branches of an `if`, the singleton's import last: either may run.
    let s = project(&[("app/__init__.py", "import os\n\nif os.environ.get(\"X\"):\n    from .other import Other as s\nelse:\n    from .svc import s\n"), ("app/uso.py", uso)]);
    assert_ne!(answer(&s, "u", "s.g()"), FULL_G);
    // Control.
    let s = project(&[("app/__init__.py", "from .svc import s\n"), ("app/uso.py", uso)]);
    assert_eq!(answer(&s, "u", "s.g()"), FULL_G);
}

/// (c) `from x import *` in the singleton's module: after the binding it may bind the name again; before, not.
#[test]
fn extra_c_a_star_import_after_the_binding_takes_the_name_out() {
    let s = project(&[("app/svc.py", &format!("{SVC}\nfrom app.other import *\n")), ("app/uso.py", USO)]);
    assert!(!answer(&s, "u", "s.g()").starts_with("full"));
    // Control: the star import before the binding.
    let s = project(&[("app/svc.py", &format!("from app.other import *\n\n\n{SVC}")), ("app/uso.py", USO)]);
    assert_eq!(answer(&s, "u", "s.g()"), FULL_G);
}

/// (d) The singleton annotated, `s: Base = C()`: not read as a singleton (as before the step); the question is in
/// the report.
#[test]
fn extra_d_the_annotated_singleton_is_left_as_before() {
    let s = project(&[("app/svc.py", &SVC.replace("s = C()", "s: Base = C()")), ("app/uso.py", USO)]);
    assert!(!answer(&s, "u", "s.g()").starts_with("full"));
    // Control.
    let s = project(&[("app/uso.py", USO)]);
    assert_eq!(answer(&s, "u", "s.g()"), FULL_G);
}

// ---------------------------------------------------------------------------------------------------------------
// The review of the P1 (21/12/2026): A, the class's name bound once (RD-270); B, the guard one step before the
// singleton; C, above the candidate limit (RD-255)
// ---------------------------------------------------------------------------------------------------------------

/// Two classes `C`, each with `g`, in `app/a.py` and `app/b.py`.
const AB: [(&str, &str); 2] = [("app/a.py", "class C:\n    def g(self):\n        return 1\n"), ("app/b.py", "class C:\n    def g(self):\n        return 2\n")];

const USO_SV: &str = "from app.sv import s\n\n\ndef u():\n    return s.g()\n";

fn with_ab(extra: &[(&'static str, &str)]) -> Setup {
    let mut files: Vec<(&str, &str)> = AB.to_vec();
    files.extend(extra.iter().copied());
    files.push(("app/uso.py", USO_SV));
    project(&files)
}

/// A (RD-270): the class's name in the singleton's module bound once, without a condition; the same at each
/// re-export of the class. Each case with its control.
#[test]
fn a_the_class_s_name_bound_twice_or_under_a_condition_is_not_read() {
    let cases: [(&str, Vec<(&str, &str)>); 4] = [
        ("try/except com dois imports", vec![("app/sv.py", "try:\n    from app.a import C\nexcept ImportError:\n    from app.b import C\n\ns = C()\n")]),
        ("class C e C = Outra", vec![("app/sv.py", "from app.other import Other as Outra\n\n\nclass C:\n    def g(self):\n        return 3\n\n\nC = Outra\ns = C()\n")]),
        ("m.C() com m ligado duas vezes", vec![("app/sv.py", "import os\n\nif os.environ.get(\"X\"):\n    import app.a as m\nelse:\n    import app.b as m\n\ns = m.C()\n")]),
        (
            "reexportacao com dois imports",
            vec![("app/pk/__init__.py", "try:\n    from app.a import C\nexcept ImportError:\n    from app.b import C\n"), ("app/sv.py", "from app.pk import C\n\ns = C()\n")],
        ),
    ];
    let wrong: Vec<String> = cases.into_iter().map(|(name, files)| (name, answer(&with_ab(&files), "u", "s.g()"))).filter(|(_, got)| got.starts_with("full")).map(|(name, got)| format!("{name}: {got}")).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    // Controls: the same forms with one binding.
    for (name, files, expected) in [
        ("um import", vec![("app/sv.py", "from app.a import C\n\ns = C()\n")], "full:type:type app.a:C.g"),
        ("class C so", vec![("app/sv.py", "class C:\n    def g(self):\n        return 3\n\n\ns = C()\n")], "full:type:type app.sv:C.g"),
        ("m.C() com um import", vec![("app/sv.py", "import app.b as m\n\ns = m.C()\n")], "full:type:type app.b:C.g"),
        ("reexportacao com um import", vec![("app/pk/__init__.py", "from app.a import C\n"), ("app/sv.py", "from app.pk import C\n\ns = C()\n")], "full:type:type app.a:C.g"),
    ] {
        assert_eq!(answer(&with_ab(&files), "u", "s.g()"), expected, "{name}");
    }
}

/// A (RD-263 and RD-270): a `from x import *` in the singleton's module after the binding of the class's name
/// (or of the head, in `m.C`) and before the singleton may bind the name again: no full link. Controls: the same
/// without the `*`, and the `*` before the class's import, which the import then overrides.
#[test]
fn a_a_star_import_between_the_class_and_the_singleton_takes_the_name_out() {
    let cases = [
        ("o * entre o import de C e o singleton", "from app.a import C\nfrom app.b import *\n\ns = C()\n"),
        ("o * entre a class C e o singleton", "class C:\n    def g(self):\n        return 3\n\n\nfrom app.b import *\n\ns = C()\n"),
        ("o * entre o import de m e m.C()", "import app.a as m\nfrom app.b import *\n\ns = m.C()\n"),
    ];
    let wrong: Vec<String> = cases.iter().map(|(name, sv)| (name, answer(&with_ab(&[("app/sv.py", sv)]), "u", "s.g()"))).filter(|(_, got)| got.starts_with("full")).map(|(name, got)| format!("{name}: {got}")).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    for (name, sv, expected) in [
        ("sem o * (import)", "from app.a import C\n\ns = C()\n", "full:type:type app.a:C.g"),
        ("sem o * (class)", "class C:\n    def g(self):\n        return 3\n\n\ns = C()\n", "full:type:type app.sv:C.g"),
        ("sem o * (m.C)", "import app.a as m\n\ns = m.C()\n", "full:type:type app.a:C.g"),
        ("o * antes do import de C", "from app.b import *\nfrom app.a import C\n\ns = C()\n", "full:type:type app.a:C.g"),
    ] {
        assert_eq!(answer(&with_ab(&[("app/sv.py", sv)]), "u", "s.g()"), expected, "{name}");
    }
}

/// Recorded, not changed (P1 review, A): the written type's rule of before the step reads the last import of the
/// class too. Two imports of `C` in a `try`, and `x = C()` in the same file: a full link to the last one's `g`.
#[test]
fn limit_the_written_type_reads_the_class_s_last_import() {
    let s = with_ab(&[("app/sv.py", "s = 1\n"), ("app/tipo.py", "try:\n    from app.a import C\nexcept ImportError:\n    from app.b import C\n\n\ndef t():\n    x = C()\n    return x.g()\n")]);
    assert_eq!(answer(&s, "t", "x.g()"), "full:type:type app.b:C.g");
}

/// B: a production write to the name in a module that imports the singleton (`consumidor.s = …`) reaches the
/// singleton, with no re-export between them and with three.
#[test]
fn b_a_write_in_a_module_that_imports_the_singleton_reaches_it() {
    let usa = |from: &str| format!("from {from} import s\n\n\ndef usa():\n    return s.g()\n");
    let reexports = [("app/a1/__init__.py", "from app.svc import s\n"), ("app/a2/__init__.py", "from app.a1 import s\n"), ("app/a3/__init__.py", "from app.a2 import s\n")];
    let writer = ("app/mexe.py", "import app.consumidor as c\nfrom app.other import Other\n\n\ndef troca():\n    c.s = Other()\n");
    for (name, from) in [("direto", "app.svc"), ("tres reexportacoes", "app.a3")] {
        let consumidor = usa(from);
        let mut files: Vec<(&str, &str)> = reexports.to_vec();
        files.push(("app/consumidor.py", &consumidor));
        files.push(writer);
        let got = answer(&project(&files), "usa", "s.g()");
        assert!(!got.starts_with("full"), "{name}: {got}");
        // Control: without the write.
        files.pop();
        assert_eq!(answer(&project(&files), "usa", "s.g()"), FULL_G, "{name}");
    }
}

/// C (RD-255): above the candidate limit (8 in the profile), the singleton's class decides: a full link to its
/// method. Control: the same call by a receiver with no type stays a gap above the limit.
#[test]
fn c_above_the_candidate_limit_the_singleton_s_class_decides() {
    let many: String = (1..=9).map(|i| format!("class H{i}:\n    def h(self):\n        return {i}\n\n\n")).collect();
    let svc = format!("{many}class C:\n    def h(self):\n        return 0\n\n\ns = C()\n");
    let s = project(&[("app/svc.py", &svc), ("app/uso.py", "from app.svc import s\n\n\ndef u():\n    return s.h()\n\n\ndef sem_tipo(x):\n    return x.h()\n")]);
    assert_eq!(answer(&s, "u", "s.h()"), "full:type:type app.svc:C.h");
    assert_eq!(answer(&s, "sem_tipo", "x.h()"), "gap:ABOVE_CANDIDATE_LIMIT");
}

/// Limit of the guard, written down and not changed: a module that reaches the writer by a package's re-export
/// (`from app.pkg import svc`, with `app/pkg/__init__.py` importing `svc` from `app`) has no file of its own
/// under `app.pkg.svc`, so the write is not seen and the name stays a singleton. Control: the write by
/// `from app import svc` takes it out.
#[test]
fn limit_a_module_re_exported_by_a_package_hides_the_write() {
    let writer = |from: &str| format!("from {from} import svc\nfrom app.other import Other\n\n\ndef troca():\n    svc.s = Other()\n");
    let pkg = ("app/pkg/__init__.py", "from app import svc\n");
    let hidden = writer("app.pkg");
    assert_eq!(answer(&project(&[pkg, ("app/uso.py", USO), ("app/mexe.py", &hidden)]), "u", "s.g()"), FULL_G);
    let seen = writer("app");
    let got = answer(&project(&[pkg, ("app/uso.py", USO), ("app/mexe.py", &seen)]), "u", "s.g()");
    assert!(!got.starts_with("full"), "{got}");
}

/// Limit of `module_not_read`, written down and not changed: a package that was read and re-exports a name from
/// a file that was not read gives the gap with no detail (the module looked at is the package's). Control: the
/// import straight from the file not read says so.
#[test]
fn limit_a_read_init_re_exporting_from_a_file_not_read_gives_no_detail() {
    let s = project_with(
        &[
            ("app/__init__.py", ""),
            ("app/tstr.py", "def h():\n    return 1\n\n\ny = t\"valor {h()}\"\n"),
            ("app/pac/__init__.py", "from app.tstr import h\n"),
            ("app/uso.py", "from app.pac import h as pelo_pacote\nfrom app.tstr import h\n\n\ndef u():\n    return pelo_pacote()\n\n\ndef direto():\n    return h()\n"),
        ],
        &["app"],
        None,
    );
    assert_eq!(answer(&s, "u", "pelo_pacote"), "gap:NO_CANDIDATE_IN_PROJECT");
    assert_eq!(answer(&s, "direto", "h"), "gap:NO_CANDIDATE_IN_PROJECT[module_not_read=app.tstr]");
}
