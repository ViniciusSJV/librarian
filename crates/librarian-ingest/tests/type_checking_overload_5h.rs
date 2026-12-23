//! Step 5h (RD-233, items 1 and 3; RD-282 to RD-284, RD-288, RD-289): what a call reaches is the body that runs.
//! A declaration under `if TYPE_CHECKING:` and an `@overload` signature (of `typing` or `typing_extensions`, by
//! where the decorator comes from) never run: they are no candidate of a call. Without another candidate, the
//! call is a gap, `NO_CANDIDATE_IN_PROJECT`, whose detail says which declarations left: `type_checking_only`,
//! with `runtime_bindings` (where the name is bound when the code runs), or `overload_only`. The graph keeps the
//! edges, and the type references keep the class.
//!
//! The tests named `guard_` pass with the rule switched off too: they fix where it must not apply. The ones named
//! `limit_` fix an answer that is a known limit.
use librarian_ingest::{
    generate,
    graph::{uses::UseIndex, v2},
    Catalog, Config,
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

struct Setup {
    _project: Project,
    graph: v2::Graph,
    syntax: v2::CallSyntax,
}

fn project(files: &[(&str, &str)]) -> Setup {
    let root = std::env::temp_dir().join(format!("overload5h-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst)));
    let _ = fs::remove_dir_all(&root);
    for (path, text) in [("app/__init__.py", "")].iter().chain(files) {
        let file = root.join("project").join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    let project = Project(root);
    let edition = project.0.join("edition");
    let config = Config { project: "overload5h".into(), inputs: vec!["app".into()], package_roots: vec![] };
    generate(&project.0.join("project"), &config, &edition).unwrap();
    let catalog = Catalog::load(&edition).unwrap();
    let graph = v2::Graph::build(&catalog);
    let syntax = catalog.call_syntax();
    Setup { _project: project, graph, syntax }
}

fn symbol(graph: &v2::Graph, label: &str) -> String {
    let found: Vec<_> = graph.nodes.values().filter(|n| n.category == "symbol" && n.label == label).collect();
    assert_eq!(found.len(), 1, "{label}");
    found[0].id.clone()
}

/// Where a declaration is: `app/m.py:4`.
fn place(s: &Setup, id: &str) -> String {
    let e = s.graph.edges.iter().find(|e| e.kind == "declares" && e.to == id).unwrap();
    format!("{}:{}", e.evidence.path, e.evidence.start_line)
}

/// What `/api/calls` answers for a call of `caller`, by its text, in one line: `out:<basis>`,
/// `gap:<reason> [<detail>=<places>]…`, or `<certainty>:<resolution>[:<reason>] <targets>`, by place, sorted.
fn answer(s: &Setup, caller: &str, text: &str) -> String {
    let calls = s.graph.calls_from(&symbol(&s.graph, caller), 1, 50, &s.syntax, &BTreeMap::new()).unwrap();
    // A method call is written with its arguments.
    let is = |written: &str| written == text || written.strip_prefix(text).is_some_and(|rest| rest.starts_with('('));
    let mut found: Vec<String> = calls.out_of_project.iter().filter(|o| is(&o.text)).map(|o| format!("out:{}", o.basis)).collect();
    for u in calls.unresolved.iter().filter(|u| is(&u.text)) {
        let mut line = format!("gap:{}", u.reason);
        for n in calls.notices.iter().filter(|n| n["details"]["occurrence"] == u.occurrence.as_str() && n["id"] == u.reason.as_str()) {
            for d in ["type_checking_only", "runtime_bindings", "overload_only"] {
                if let Some(places) = n["details"][d].as_array() {
                    line += &format!(" [{d}={}]", places.iter().map(|p| p.as_str().unwrap()).collect::<Vec<_>>().join(","));
                }
            }
        }
        found.push(line);
    }
    let links: Vec<_> = calls.links.iter().filter(|l| is(&l.text)).collect();
    if let Some(l) = links.first() {
        let mut targets: Vec<String> = links.iter().map(|l| place(s, &l.to)).collect();
        targets.sort();
        let reason = l.reason.as_deref().map(|r| format!(":{r}")).unwrap_or_default();
        found.push(format!("{}:{}{reason} {}", l.certainty, l.resolution, targets.join(" ")));
    }
    assert_eq!(found.len(), 1, "{caller}: {text}: {found:?}");
    found.remove(0)
}

const USES_C: &str = "from app.m import C\n\n\ndef u():\n    return C()\n";

// ---- `TYPE_CHECKING` ----

#[test]
fn a_class_only_under_type_checking_is_a_gap_with_the_two_lines() {
    let m = "from typing import TYPE_CHECKING, Annotated\n\nif TYPE_CHECKING:\n    class C(str):\n        pass\nelse:\n    C = Annotated[str, 1]\n";
    let s = project(&[("app/m.py", m), ("app/uso.py", USES_C)]);
    assert_eq!(answer(&s, "u", "C"), "gap:NO_CANDIDATE_IN_PROJECT [type_checking_only=app/m.py:4] [runtime_bindings=app/m.py:7]");
}

#[test]
fn the_same_under_typing_dot_type_checking_and_without_an_else() {
    let m = "import typing\n\nif typing.TYPE_CHECKING:\n    class C(str):\n        pass\nelse:\n    C = typing.Annotated[str, 1]\n";
    let s = project(&[("app/m.py", m), ("app/uso.py", USES_C)]);
    assert_eq!(answer(&s, "u", "C"), "gap:NO_CANDIDATE_IN_PROJECT [type_checking_only=app/m.py:4] [runtime_bindings=app/m.py:7]");
    let s = project(&[("app/m.py", "import typing\n\nif typing.TYPE_CHECKING:\n    class C(str):\n        pass\n"), ("app/uso.py", USES_C)]);
    assert_eq!(answer(&s, "u", "C"), "gap:NO_CANDIDATE_IN_PROJECT [type_checking_only=app/m.py:4]");
}

#[test]
fn the_class_of_the_else_is_the_one() {
    let m = "from typing import TYPE_CHECKING\n\nif TYPE_CHECKING:\n    class C(str):\n        pass\nelse:\n    class C(int):\n        pass\n";
    let s = project(&[("app/m.py", m), ("app/uso.py", USES_C), ("app/mod.py", "from app import m\n\n\ndef v():\n    return m.C()\n")]);
    assert_eq!(answer(&s, "u", "C"), "full:import app/m.py:7");
    // By the module's name the graph gives two candidates: dashed without the rule.
    assert_eq!(answer(&s, "v", "m.C"), "full:import app/m.py:7");
}

#[test]
fn guard_a_type_reference_keeps_the_class() {
    let m = "from typing import TYPE_CHECKING\n\nif TYPE_CHECKING:\n    class C(str):\n        pass\nelse:\n    C = str\n";
    let s = project(&[("app/m.py", m), ("app/uso.py", "from app.m import C\n\n\ndef u(x: C) -> None:\n    return None\n")]);
    let class = s.graph.nodes.values().find(|n| n.label == "C" && n.kind == "class").unwrap().id.clone();
    let uses = UseIndex::build(&s.graph, &s.syntax).used_by(&s.graph, &class, 1, 50).unwrap();
    assert!(uses.links.iter().any(|l| l.occurrence_kind == "type_reference" && l.to == class), "{:?}", uses.links);
}

#[test]
fn guard_the_alias_of_type_checking_is_not_read() {
    let m = "from typing import TYPE_CHECKING as TC, Annotated\n\nif TC:\n    class C(str):\n        pass\nelse:\n    C = Annotated[str, 1]\n";
    let s = project(&[("app/m.py", m), ("app/uso.py", USES_C)]);
    assert_eq!(answer(&s, "u", "C"), "dashed:unique:SINGLE_SAME_NAME_CANDIDATE app/m.py:4");
}

#[test]
fn guard_not_type_checking_is_not_read() {
    let m = "from typing import TYPE_CHECKING, Annotated\n\nif not TYPE_CHECKING:\n    C = Annotated[str, 1]\nelse:\n    class C(str):\n        pass\n";
    let s = project(&[("app/m.py", m), ("app/uso.py", USES_C)]);
    assert_eq!(answer(&s, "u", "C"), "dashed:unique:SINGLE_SAME_NAME_CANDIDATE app/m.py:6");
}

/// Case (b): the import is under `TYPE_CHECKING`, the class is not.
#[test]
fn guard_b_an_import_under_type_checking_leaves_the_class_alone() {
    let uso = "from typing import TYPE_CHECKING\n\nif TYPE_CHECKING:\n    from app.m import C\n\n\ndef u():\n    from app.m import C\n    return C()\n";
    let s = project(&[("app/m.py", "class C:\n    pass\n"), ("app/uso.py", uso)]);
    assert_eq!(answer(&s, "u", "C"), "full:import app/m.py:1");
}

/// Case (c): the import names the class of `app/a.py`, which never runs, so another module's class of the name is
/// no candidate (P2b, RD-296; until then it stayed dashed). The limit left: a receiver written with the name.
#[test]
fn c_another_module_s_class_of_the_name_is_no_candidate_of_the_import() {
    let a = "from typing import TYPE_CHECKING, Annotated\n\nif TYPE_CHECKING:\n    class C(str):\n        def m(self):\n            return 1\nelse:\n    C = Annotated[str, 1]\n";
    let b = "class C:\n    def m(self):\n        return 2\n";
    let uso = "from app.a import C\n\n\ndef u():\n    return C()\n\n\ndef v(x: C):\n    return x.m()\n";
    let s = project(&[("app/a.py", a), ("app/b.py", b), ("app/uso.py", uso)]);
    assert_eq!(answer(&s, "u", "C"), "gap:NO_CANDIDATE_IN_PROJECT [type_checking_only=app/a.py:4] [runtime_bindings=app/a.py:8]");
    // A receiver written with the name: still dashed, never full: the limit that stays.
    assert_eq!(answer(&s, "v", "x.m"), "dashed:unique:SINGLE_SAME_NAME_CANDIDATE app/b.py:2");
}

/// Case (d): in a class body, the method under `TYPE_CHECKING` does not run: the base's does.
#[test]
fn d_a_method_under_type_checking_in_a_class_leaves_the_base_s() {
    let m = "from typing import TYPE_CHECKING\n\n\nclass Base:\n    def m(self):\n        return 1\n\n\nclass K(Base):\n    if TYPE_CHECKING:\n        def m(self) -> int: ...\n\n\ndef u(x: K):\n    return x.m()\n\n\ndef v():\n    return K().m()\n";
    let s = project(&[("app/m.py", m)]);
    assert_eq!(answer(&s, "u", "x.m"), "full:type app/m.py:5");
    assert_eq!(answer(&s, "v", "K().m"), "full:type app/m.py:5");
}

#[test]
fn d_a_method_under_type_checking_with_a_value_in_the_else_does_not_reach_the_base_s() {
    let m = "from typing import TYPE_CHECKING\n\n\nclass Base:\n    def m(self):\n        return 1\n\n\nclass K(Base):\n    if TYPE_CHECKING:\n        def m(self) -> int: ...\n    else:\n        m = print\n\n\ndef u(x: K):\n    return x.m()\n";
    let s = project(&[("app/m.py", m)]);
    assert_eq!(answer(&s, "u", "x.m"), "gap:NO_CANDIDATE_IN_PROJECT [type_checking_only=app/m.py:11] [runtime_bindings=app/m.py:13]");
}

/// The rule of the step 5e (`known_ancestor`) gives a full link to an ancestor's method over a name the class
/// binds otherwise (`m = print`), which is not this step's; what this step takes out must not open that door.
#[test]
fn what_leaves_never_gives_the_base_s_method_over_another_binding() {
    let head = "from typing import TYPE_CHECKING, overload\n\n\nclass Base:\n    def m(self, x=0):\n        return 1\n\n\nclass K(Base):\n";
    let signatures = "    @overload\n    def m(self, x: int) -> int: ...\n\n    @overload\n    def m(self, x: str) -> str: ...\n\n";
    let tail = "\n\ndef u(x: K):\n    return x.m()\n\n\ndef v():\n    x = K()\n    return x.m()\n";
    let checked = "    if TYPE_CHECKING:\n        def m(self, x=0) -> int: ...\n";
    for (body, gap) in [
        (format!("{checked}    else:\n        m = print\n"), "[type_checking_only=app/m.py:11] [runtime_bindings=app/m.py:13]"),
        (format!("{checked}\n    m = print\n"), "[type_checking_only=app/m.py:11] [runtime_bindings=app/m.py:13]"),
        (format!("{checked}\n    def __init__(self):\n        self.m = print\n"), "[type_checking_only=app/m.py:11]"),
        (format!("{checked}\n    def __getattr__(self, name):\n        return print\n"), "[type_checking_only=app/m.py:11]"),
        (format!("{signatures}    m = print\n"), "[overload_only=app/m.py:10,app/m.py:13]"),
        (format!("{signatures}    from os import getcwd as m\n"), "[overload_only=app/m.py:10,app/m.py:13]"),
    ] {
        let s = project(&[("app/m.py", &format!("{head}{body}{tail}"))]);
        for caller in ["u", "v"] {
            assert_eq!(answer(&s, caller, "x.m"), format!("gap:NO_CANDIDATE_IN_PROJECT {gap}"), "{body}");
        }
    }
}

#[test]
fn d_a_method_only_under_type_checking_does_not_go_out_of_the_project() {
    let m = "from typing import TYPE_CHECKING\n\n\nclass K:\n    if TYPE_CHECKING:\n        def m(self) -> int: ...\n\n\nclass Other:\n    def m(self):\n        return 1\n\n\ndef u(x: K):\n    return x.m()\n";
    let s = project(&[("app/m.py", m)]);
    assert_eq!(answer(&s, "u", "x.m"), "gap:NO_CANDIDATE_IN_PROJECT [type_checking_only=app/m.py:6]");
}

/// Case (e): what a class under `TYPE_CHECKING` contains is under it too.
#[test]
fn e_the_method_of_a_class_under_type_checking_is_no_candidate() {
    let m = "from typing import TYPE_CHECKING\n\nif TYPE_CHECKING:\n    class C:\n        def m(self) -> int: ...\n";
    let uso = "def u(x):\n    return x.m()\n";
    let s = project(&[("app/m.py", m), ("app/uso.py", uso)]);
    assert_eq!(answer(&s, "u", "x.m"), "gap:NO_CANDIDATE_IN_PROJECT [type_checking_only=app/m.py:5]");
    let s = project(&[("app/m.py", m), ("app/uso.py", uso), ("app/b.py", "class D:\n    def m(self):\n        return 1\n")]);
    assert_eq!(answer(&s, "u", "x.m"), "dashed:unique:SINGLE_SAME_NAME_CANDIDATE app/b.py:2");
}

// ---- `@overload` ----

const F: &str = "@overload\ndef f(x: int) -> int: ...\n\n\n@overload\ndef f(x: str) -> str: ...\n\n\ndef f(x):\n    return x\n";

#[test]
fn a_function_with_overload_reaches_the_body() {
    let m = format!("from typing import overload\n\n\n{F}\n\ndef u():\n    return f(1)\n");
    let s = project(&[("app/m.py", &m), ("app/uso.py", "from app import m\n\n\ndef v():\n    return m.f(1)\n")]);
    // Already so by the scope, before this step.
    assert_eq!(answer(&s, "u", "f"), "full:scope app/m.py:12");
    assert_eq!(answer(&s, "v", "m.f"), "full:import app/m.py:12");
}

#[test]
fn the_body_with_another_decorator() {
    let m = "from typing import overload\n\n\nclass C:\n    @overload\n    @classmethod\n    def f(cls, x: int) -> int: ...\n\n    @overload\n    @classmethod\n    def f(cls, x: str) -> str: ...\n\n    @classmethod\n    def f(cls, x):\n        return x\n\n\ndef u():\n    return C.f(1)\n";
    let s = project(&[("app/m.py", m)]);
    assert_eq!(answer(&s, "u", "C.f"), "full:type app/m.py:13");
}

const BASE: &str = "from typing import overload\n\n\nclass Base:\n    @overload\n    def m(self, x: int) -> int: ...\n\n    @overload\n    def m(self, x: str) -> str: ...\n\n    def m(self, x):\n        return x\n\n\n";

#[test]
fn an_inherited_method_with_overload_reaches_the_body_of_the_base() {
    let m = format!("{BASE}class Sub(Base):\n    pass\n\n\ndef u(x: Sub):\n    return x.m(1)\n");
    let s = project(&[("app/m.py", &m)]);
    assert_eq!(answer(&s, "u", "x.m"), "full:type app/m.py:11");
}

#[test]
fn a_singleton_s_method_with_overload_also_above_the_limit() {
    let svc = format!("{BASE}s = Base()\n");
    let uso = "from app.svc import s\n\n\ndef u():\n    return s.m(1)\n";
    let s = project(&[("app/svc.py", &svc), ("app/uso.py", uso)]);
    assert_eq!(answer(&s, "u", "s.m"), "full:type app/svc.py:11");
    let many: String = (0..9).map(|i| format!("class H{i}:\n    def m(self):\n        return {i}\n\n\n")).collect();
    let s = project(&[("app/svc.py", &svc), ("app/uso.py", uso), ("app/many.py", &many)]);
    assert_eq!(answer(&s, "u", "s.m"), "full:type app/svc.py:11");
}

#[test]
fn the_decorator_by_the_module_and_by_typing_extensions() {
    for (import, decorator) in [("import typing", "typing.overload"), ("import typing as t", "t.overload"), ("import typing_extensions as te", "te.overload"), ("from typing_extensions import overload", "overload")] {
        let m = format!("{import}\n\n\n{}", F.replace("@overload", &format!("@{decorator}")));
        let s = project(&[("app/m.py", &m), ("app/uso.py", "from app import m\n\n\ndef v():\n    return m.f(1)\n")]);
        assert_eq!(answer(&s, "v", "m.f"), "full:import app/m.py:12", "{import}");
    }
}

const SIGNATURES: &str = "from typing import overload\n\n\n@overload\ndef f(x: int) -> int: ...\n\n\n@overload\ndef f(x: str) -> str: ...\n";

#[test]
fn only_signatures_are_a_gap_with_their_lines() {
    let m = format!("{SIGNATURES}\n\ndef w():\n    return f(1)\n");
    let s = project(&[("app/m.py", &m), ("app/uso.py", "from app import m\nfrom app.m import f\n\n\ndef u():\n    return m.f(1)\n\n\ndef v():\n    return f(1)\n")]);
    let gap = "gap:NO_CANDIDATE_IN_PROJECT [overload_only=app/m.py:4,app/m.py:8]";
    assert_eq!(answer(&s, "u", "m.f"), gap);
    // By the scope, the last signature was a full link.
    assert_eq!(answer(&s, "v", "f"), gap);
    assert_eq!(answer(&s, "w", "f"), gap);
}

/// Case (a): the class has only signatures: they run (and raise), not the base's body.
#[test]
fn a_only_signatures_in_the_subclass_never_reach_the_base_s_body() {
    let base = "from typing import overload\n\n\nclass Base:\n    def m(self, x):\n        return x\n\n\n";
    let sub = "class Sub(Base):\n    @overload\n    def m(self, x: int) -> int: ...\n\n    @overload\n    def m(self, x: str) -> str: ...\n\n\n";
    let uses = "def u(x: Sub):\n    return x.m(1)\n\n\ndef v():\n    x = Sub()\n    return x.m(1)\n\n\nclass Below(Sub):\n    def w(self):\n        return super().m(1)\n\n\ndef z(x: Below):\n    return x.m(1)\n";
    let gap = "gap:NO_CANDIDATE_IN_PROJECT [overload_only=app/m.py:10,app/m.py:13]";
    let m = format!("{base}{sub}{uses}");
    let many: String = (0..9).map(|i| format!("class H{i}:\n    def m(self):\n        return {i}\n\n\n")).collect();
    for files in [vec![("app/m.py", m.as_str())], vec![("app/m.py", m.as_str()), ("app/many.py", many.as_str())]] {
        let s = project(&files);
        for (caller, text) in [("u", "x.m"), ("v", "x.m"), ("Below.w", "super().m"), ("z", "x.m")] {
            assert_eq!(answer(&s, caller, text), gap, "{caller}");
        }
    }
    // Under a condition too: the class does not say what runs otherwise.
    let sub = "class Sub(Base):\n    if overload:\n        @overload\n        def m(self, x: int) -> int: ...\n\n\n";
    let s = project(&[("app/m.py", &format!("{base}{sub}def u(x: Sub):\n    return x.m(1)\n"))]);
    assert_eq!(answer(&s, "u", "x.m"), "gap:NO_CANDIDATE_IN_PROJECT [overload_only=app/m.py:11]");
}

#[test]
fn a_a_receiver_of_the_base_with_a_subclass_of_only_signatures_is_dashed() {
    let m = "from typing import overload\n\n\nclass Base:\n    def m(self, x):\n        return x\n\n\nclass Sub(Base):\n    @overload\n    def m(self, x: int) -> int: ...\n\n\ndef u(x: Base):\n    return x.m(1)\n";
    let s = project(&[("app/m.py", m)]);
    assert_eq!(answer(&s, "u", "x.m"), "dashed:homonym:DISPATCH_BODIES app/m.py:5");
}

#[test]
fn abstract_signatures_leave_the_subclass_s_body() {
    let m = "from abc import ABC, abstractmethod\nfrom typing import overload\n\n\nclass Base(ABC):\n    @overload\n    @abstractmethod\n    def m(self, x: int) -> int: ...\n\n    @overload\n    @abstractmethod\n    def m(self, x: str) -> str: ...\n\n\nclass Impl(Base):\n    def m(self, x):\n        return x\n\n\ndef u(x: Base):\n    return x.m(1)\n";
    let s = project(&[("app/m.py", m)]);
    assert_eq!(answer(&s, "u", "x.m"), "dashed:homonym:DISPATCH_BODIES app/m.py:16");
}

#[test]
fn an_init_with_overload_runs_the_body_and_only_signatures_run_nothing() {
    let m = "from typing import overload\n\n\nclass Base:\n    def __init__(self, x):\n        self.x = x\n\n\nclass C(Base):\n    @overload\n    def __init__(self, x: int) -> None: ...\n\n    @overload\n    def __init__(self, x: str) -> None: ...\n\n    def __init__(self, x):\n        self.x = x\n\n\nclass D(Base):\n    @overload\n    def __init__(self, x: int) -> None: ...\n\n\ndef u():\n    return C(1)\n\n\ndef v():\n    return D(1)\n";
    let s = project(&[("app/m.py", m)]);
    let runs = |caller: &str| {
        let calls = s.graph.calls_from(&symbol(&s.graph, caller), 1, 50, &s.syntax, &BTreeMap::new()).unwrap();
        calls.links[0].runs.as_deref().map(|r| place(&s, r))
    };
    assert_eq!(runs("u").as_deref(), Some("app/m.py:16"));
    assert_eq!(runs("v"), None);
}

#[test]
fn a_protocol_gives_no_link_and_the_list_loses_the_signatures() {
    let m = "from typing import Protocol, overload\n\n\nclass P(Protocol):\n    @overload\n    def m(self, x: int) -> int: ...\n\n    @overload\n    def m(self, x: str) -> str: ...\n\n    def m(self, x): ...\n\n\nclass Impl(P):\n    def m(self, x):\n        return x\n\n\ndef u(x: P):\n    return x.m(1)\n";
    let s = project(&[("app/m.py", m)]);
    assert_eq!(answer(&s, "u", "x.m"), "dashed:homonym:SAME_NAME_CANDIDATES app/m.py:11 app/m.py:15");
}

/// An `import *` after the import of `overload` (the local settings of a Django project) keeps the call as it is:
/// it may bind `f` again, and the body would be a false full link (as RD-263 does for a singleton).
#[test]
fn guard_an_import_star_after_the_signatures_keeps_the_call_dashed() {
    let m = format!("from typing import overload\n\n\n{F}\n\nfrom app.local import *\n");
    let s = project(&[("app/m.py", &m), ("app/local.py", "f = print\n"), ("app/uso.py", "from app import m\n\n\ndef v():\n    return m.f(1)\n")]);
    assert_eq!(answer(&s, "v", "m.f"), "dashed:homonym:SAME_NAME_CANDIDATES app/m.py:12 app/m.py:4 app/m.py:8");
}

#[test]
fn guard_a_decorator_of_the_project_called_overload_does_not_count() {
    let m = format!("from app.dispatch import overload\n\n\n{F}");
    let s = project(&[("app/dispatch.py", "def overload(g):\n    return g\n"), ("app/m.py", &m), ("app/uso.py", "from app import m\n\n\ndef v():\n    return m.f(1)\n")]);
    assert_eq!(answer(&s, "v", "m.f"), "dashed:homonym:SAME_NAME_CANDIDATES app/m.py:12 app/m.py:4 app/m.py:8");
}

/// Case (f): the file's own `overload` is the one that decorates, though it also imports the other. It passes
/// with the rule off, and fails if the decorator is read by the name alone.
#[test]
fn guard_f_the_file_s_own_overload_over_the_imported_one() {
    let m = format!("from typing import overload\n\n\ndef overload(g):\n    return g\n\n\n{F}");
    let s = project(&[("app/m.py", &m), ("app/uso.py", "from app import m\n\n\ndef v():\n    return m.f(1)\n")]);
    assert_eq!(answer(&s, "v", "m.f"), "dashed:homonym:SAME_NAME_CANDIDATES app/m.py:12 app/m.py:16 app/m.py:8");
}

#[test]
fn guard_overload_imported_under_another_name_is_not_read() {
    let m = format!("from typing import overload as ov\n\n\n{}", F.replace("@overload", "@ov"));
    let s = project(&[("app/m.py", &m), ("app/uso.py", "from app import m\n\n\ndef v():\n    return m.f(1)\n")]);
    assert_eq!(answer(&s, "v", "m.f"), "dashed:homonym:SAME_NAME_CANDIDATES app/m.py:12 app/m.py:4 app/m.py:8");
}

// ---- P2b (RD-294): what replaces the ancestor's method on the way to it ----

const BASE_M: &str = "class Base:\n    def m(self):\n        return 1\n\n\n";
const GAP: &str = "gap:NO_CANDIDATE_IN_PROJECT";
const BY_NAME: &str = "dashed:unique:SINGLE_SAME_NAME_CANDIDATE app/m.py:2";

/// `classes`, whose last one is `K` and goes on with these methods, and every way to reach `m` on a `K`.
fn reached(classes: &str) -> Vec<(&'static str, String)> {
    let m = format!(
        "{classes}\n    def inside(self):\n        return self.m()\n\n    def above(self):\n        return super().m()\n\n\ns = K()\n\n\ndef typed(x: K):\n    return x.m()\n\n\ndef named():\n    return K.m()\n\n\ndef built():\n    return K().m()\n"
    );
    let s = project(&[("app/m.py", &m), ("app/uso.py", "from app.m import s\n\n\ndef single():\n    return s.m()\n")]);
    [("typed", "x.m"), ("K.inside", "self.m"), ("named", "K.m"), ("built", "K().m"), ("single", "s.m"), ("K.above", "super().m")]
        .into_iter()
        .map(|(caller, text)| (caller, answer(&s, caller, text)))
        .collect()
}

/// The class body always binds the name to something else: the ancestor's method never runs, and is no candidate.
#[test]
fn a_name_the_class_always_binds_again_is_a_gap_by_every_receiver() {
    let k = |body: &str| format!("{BASE_M}class K(Base):\n{body}");
    for classes in [
        k("    m = print\n"),
        k("    m = print()\n"),
        k("    m: object = print\n"),
        k("    from os import getcwd as m\n"),
        format!("{BASE_M}class Middle(Base):\n    m = print\n\n\nclass K(Middle):\n    pass\n"),
    ] {
        for (caller, got) in reached(&classes) {
            match caller {
                // `super()` skips K, not a class between K and Base.
                "K.above" => assert_eq!(got, if classes.contains("Middle") { GAP } else { "full:type app/m.py:2" }, "{classes}"),
                // The rule of the singleton does not take a class that binds the name again: only the name is left.
                "single" => assert_eq!(got, BY_NAME, "{classes}"),
                _ => assert_eq!(got, GAP, "{caller}: {classes}"),
            }
        }
    }
}

/// It may bind it, or binds it to what the rule does not read: the ancestor's method may run, never a full link.
#[test]
fn a_name_the_class_may_bind_again_is_dashed_by_every_receiver() {
    for body in [
        "    if Base:\n        m = print\n    else:\n        m = len\n",
        "    if Base:\n        m = print\n",
        "    def __init__(self):\n        self.m = print\n",
        "    m = Base.m\n",
    ] {
        for (caller, got) in reached(&format!("{BASE_M}class K(Base):\n{body}")) {
            assert_eq!(got, if caller == "K.above" { "full:type app/m.py:2" } else { BY_NAME }, "{caller}: {body}");
        }
    }
}

/// `class K(b.K)`: the ancestor has the receiver's own name.
#[test]
fn an_ancestor_of_the_same_name_is_not_taken_for_the_receiver_s_class() {
    let m = "from app import b\n\n\nclass K(b.K):\n    m = print\n\n\ndef u(x: K):\n    return x.m()\n";
    let s = project(&[("app/m.py", m), ("app/b.py", "class K:\n    def m(self):\n        return 1\n")]);
    assert_eq!(answer(&s, "u", "x.m"), GAP);
}

#[test]
fn guard_the_ancestor_s_method_stays_full_when_nothing_on_the_way_replaces_it() {
    let sister = "class Sister(Base):\n    m = print\n\n\n";
    for classes in [
        format!("{BASE_M}class K(Base):\n    pass\n"),
        // Not on the way: a sister, and a class above the target's.
        format!("{BASE_M}{sister}class K(Base):\n    pass\n"),
        "class Base(object):\n    def m(self):\n        return 1\n\n\nclass K(Base):\n    pass\n".into(),
    ] {
        for (caller, got) in reached(&classes) {
            assert_eq!(got, "full:type app/m.py:2", "{caller}: {classes}");
        }
    }
    let above = "class Top:\n    m = print\n\n\nclass Base(Top):\n    def m(self):\n        return 1\n\n\nclass K(Base):\n    pass\n";
    for (caller, got) in reached(above) {
        assert_eq!(got, "full:type app/m.py:6", "{caller}");
    }
}

/// `m: T` alone binds nothing; `__getattr__` answers only for what is not found; under `TYPE_CHECKING` nothing runs.
#[test]
fn guard_what_does_not_replace_the_method_keeps_the_full_link() {
    for (head, body) in [("", "    m: Callable\n"), ("", "    def __getattr__(self, name):\n        return print\n"), ("from typing import TYPE_CHECKING\n", "    if TYPE_CHECKING:\n        m = print\n")] {
        let classes = format!("{BASE_M}{head}class K(Base):\n{body}");
        for (caller, got) in reached(&classes) {
            // By the class's name and by the singleton, the name alone, as before.
            assert_eq!(got, if matches!(caller, "named" | "single") { BY_NAME } else { "full:type app/m.py:2" }, "{caller}: {classes}");
        }
    }
}

// ---- P2b (RD-296): an import that names what never runs ----

const CHECKED_C: &str = "from typing import TYPE_CHECKING\n\nif TYPE_CHECKING:\n    class C:\n        pass\n";
const USES: [(&str, &str); 2] = [
    ("app/uso.py", "import app.a\nfrom app import a\nfrom app.a import C\nfrom app.a import C as D\n\n\ndef u():\n    return C()\n\n\ndef d():\n    return D()\n\n\ndef p():\n    return a.C()\n\n\ndef q():\n    return app.a.C()\n"),
    ("app/re.py", "from app import C\n\n\ndef r():\n    return C()\n"),
];
const BY: [(&str, &str); 5] = [("u", "C"), ("d", "D"), ("p", "a.C"), ("q", "app.a.C"), ("r", "C")];

#[test]
fn an_import_of_what_never_runs_is_a_gap_and_never_another_file_s_of_the_name() {
    let functions = "from typing import overload\n\n\n@overload\ndef C(x: int) -> int: ...\n";
    for (a, b, gap) in [
        (format!("{CHECKED_C}else:\n    C = make()\n"), "class C:\n    pass\n", "[type_checking_only=app/a.py:4] [runtime_bindings=app/a.py:7]"),
        (CHECKED_C.to_owned(), "class C:\n    pass\n", "[type_checking_only=app/a.py:4]"),
        (CHECKED_C.replace("class C:\n        pass", "def C(): ..."), "def C():\n    return 1\n", "[type_checking_only=app/a.py:4]"),
        (functions.to_owned(), "def C(x):\n    return x\n", "[overload_only=app/a.py:4]"),
    ] {
        let s = project(&[("app/__init__.py", "from app.a import C\n"), ("app/a.py", &a), ("app/b.py", b), USES[0], USES[1]]);
        for (caller, text) in BY {
            assert_eq!(answer(&s, caller, text), format!("{GAP} {gap}"), "{caller}: {a}");
        }
    }
}

#[test]
fn guard_the_class_of_the_else_and_the_one_it_imports_stay_full() {
    let b = ("app/b.py", "class C:\n    pass\n");
    let own = format!("{CHECKED_C}else:\n    class C:\n        pass\n");
    let s = project(&[("app/__init__.py", "from app.a import C\n"), ("app/a.py", &own), b, USES[0], USES[1]]);
    for (caller, text) in BY.into_iter().filter(|(c, _)| !matches!(*c, "p" | "q")) {
        assert_eq!(answer(&s, caller, text), "full:import app/a.py:7", "{caller}");
    }
    // What the `else` brings from the other file is the class that runs: by an import, or by an alias of it.
    for (other, bring) in [("C", "from app.b import C"), ("C", "from app.b import C as C"), ("Other", "from app.b import Other as C"), ("C", "import app.b\n    C = app.b.C")] {
        let brought = format!("{CHECKED_C}else:\n    {bring}\n");
        let b = format!("class {other}:\n    pass\n");
        let s = project(&[("app/__init__.py", "from app.a import C\n"), ("app/a.py", &brought), ("app/b.py", &b), USES[0], USES[1]]);
        for (caller, text) in [("u", "C"), ("d", "D"), ("r", "C")] {
            assert_eq!(answer(&s, caller, text), "full:import app/b.py:1", "{caller}: {bring}");
        }
    }
}

/// An `import *` in the module may bring the class of another file, which runs: dashed, as before.
#[test]
fn guard_an_import_star_in_the_module_may_bring_the_other_class() {
    let a = format!("{CHECKED_C}\nfrom app.b import *\n");
    let s = project(&[("app/a.py", &a), ("app/b.py", "class C:\n    pass\n"), ("app/uso.py", USES_C.replace("app.m", "app.a").as_str())]);
    assert_eq!(answer(&s, "u", "C"), "dashed:unique:SINGLE_SAME_NAME_CANDIDATE app/b.py:1");
}
