//! Step 5i, the correction (RD-300, RD-304 to RD-307, RD-314, RD-315, RD-317 to RD-319, RD-321): a full link of
//! Python to a method holds only if the name is still that method when the call runs, in the body of its class and
//! on the object. When it may be something else, the link is dashed; when the method never runs, the next one
//! answers, or the call is a gap.
//!
//! The tests named `guard_` pass without the correction too: they fix what must stay. The ones named `limit_` fix
//! an answer that is a known limit.
//!
//! At the end, the rule (RD-285, RD-310 to RD-312, RD-320, RD-324): in `X.make()`, a `classmethod` that returns
//! `Self` gives an `X` or a subclass of it. There, the ones named `guard_` pass without the rule.
use librarian_ingest::{generate, graph::v2, Catalog, Config};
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
    let root = std::env::temp_dir().join(format!("from5i-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst)));
    let _ = fs::remove_dir_all(&root);
    for (path, text) in [("app/__init__.py", "")].iter().chain(files) {
        let file = root.join("project").join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    let project = Project(root);
    let edition = project.0.join("edition");
    let config = Config { project: "from5i".into(), inputs: vec!["app".into()], package_roots: vec![] };
    generate(&project.0.join("project"), &config, &edition).unwrap();
    let catalog = Catalog::load(&edition).unwrap();
    let graph = v2::Graph::build(&catalog);
    let syntax = catalog.call_syntax();
    Setup { _project: project, graph, syntax }
}

/// What `/api/calls` answers for a call of `caller`, by its text: `gap:<reason>`, `out:<basis>`, `full <target>` or
/// `<reason> <targets>` for a dashed one, by label, sorted.
fn answer(s: &Setup, caller: &str, text: &str) -> String {
    let found: Vec<_> = s.graph.nodes.values().filter(|n| n.category == "symbol" && n.label == caller).collect();
    assert_eq!(found.len(), 1, "{caller}");
    let calls = s.graph.calls_from(&found[0].id, 1, 90, &s.syntax, &BTreeMap::new()).unwrap();
    let is = |written: &str| written.strip_prefix(text).is_some_and(|rest| rest.starts_with('('));
    let mut out: Vec<String> = calls.out_of_project.iter().filter(|o| is(&o.text)).map(|o| format!("out:{}", o.basis)).collect();
    out.extend(calls.unresolved.iter().filter(|u| is(&u.text)).map(|u| format!("gap:{}", u.reason)));
    let links: Vec<_> = calls.links.iter().filter(|l| is(&l.text)).collect();
    if let Some(l) = links.first() {
        let mut targets: Vec<&str> = links.iter().map(|l| s.graph.nodes[&l.to].label.as_str()).collect();
        targets.sort();
        let how = l.reason.as_deref().unwrap_or("full");
        assert_eq!(how == "full", l.certainty == "full");
        out.push(format!("{how} {}", targets.join(" ")));
    }
    assert_eq!(out.len(), 1, "{caller}: {text}: {out:?}");
    out.remove(0)
}

const GAP: &str = "gap:NO_CANDIDATE_IN_PROJECT";
const K: &str = "full K.m";
const MAY_K: &str = "SINGLE_SAME_NAME_CANDIDATE K.m";
const BASE: &str = "full Base.m";
const MAY_BASE: &str = "SINGLE_SAME_NAME_CANDIDATE Base.m";
const BASE_OR_K: &str = "SAME_NAME_CANDIDATES Base.m K.m";

const BASE_M: &str = "class Base:\n    def m(self):\n        return 1\n\n\n";
const DEF_M: &str = "    def m(self):\n        return 1\n";
const HEAD: &str = "import dataclasses\nimport functools\nfrom abc import ABC, ABCMeta\nfrom dataclasses import InitVar, dataclass, field\nfrom functools import cache, cached_property, lru_cache\nfrom typing import Any, Callable, ClassVar, Generic, Protocol, TypeVar\nfrom attr import define\nfrom pydantic import BaseModel\n\nT = TypeVar(\"T\")\n\n\ndef change(f):\n    return print\n\n\n";

/// `classes`, whose last one is `K`, and every way to reach `m` on it.
fn with_calls(classes: &str) -> Setup {
    let m = format!(
        "{HEAD}{classes}\n    def inside(self):\n        return self.m()\n\n    @classmethod\n    def by_cls(cls):\n        return cls.m()\n\n\nclass Child(K):\n    def above(self):\n        return super().m()\n\n\ndef typed(x: K):\n    return x.m()\n\n\ndef built():\n    return K().m()\n\n\ndef named():\n    return K.m()\n"
    );
    project(&[("app/m.py", &m), ("app/tools.py", "def cache(f):\n    return print\n\n\ndef staticmethod(f):\n    return print\n")])
}

/// The answer on an object (`x.m()`, `self.m()`, `K().m()`), by the class's name (`K.m()`), and through the class or
/// `super()` (`cls.m()`, `super().m()`).
fn check(classes: &str, object: &str, named: &str, class: &str) {
    let s = with_calls(classes);
    for (caller, text, expected) in
        [("typed", "x.m", object), ("K.inside", "self.m", object), ("built", "K().m", object), ("named", "K.m", named), ("K.by_cls", "cls.m", class), ("Child.above", "super().m", class)]
    {
        assert_eq!(answer(&s, caller, text), expected, "{caller}: {classes}");
    }
}

/// The same answer by every receiver but the class's name, which goes on by the name alone when more than one class
/// has the method (`limit_by_the_class_s_name_the_deleted_method_stays_in_the_list`).
fn check_all(classes: &str, expected: &str) {
    let s = with_calls(classes);
    for (caller, text) in [("typed", "x.m"), ("K.inside", "self.m"), ("built", "K().m"), ("K.by_cls", "cls.m"), ("Child.above", "super().m")] {
        assert_eq!(answer(&s, caller, text), expected, "{caller}: {classes}");
    }
}

fn k(body: &str) -> String {
    format!("class K:\n{body}")
}

/// `K(Base)`, with `m` in the `Base`.
fn over(body: &str) -> String {
    format!("{BASE_M}class K(Base):\n{body}")
}

// ---- The name bound again in the body of the class (RD-300) ----

#[test]
fn a_method_bound_to_something_else_after_the_def_is_a_gap_by_every_receiver() {
    for again in ["    m = print\n", "    m = print()\n", "    m: object = print\n", "    from os import getcwd as m\n"] {
        check(&k(&format!("{DEF_M}{again}")), GAP, GAP, GAP);
    }
    check(&format!("class Base:\n{DEF_M}    m = print\n\n\nclass K(Base):\n    pass\n"), GAP, GAP, GAP);
}

#[test]
fn a_method_that_may_be_bound_again_is_dashed() {
    for again in ["    if change:\n        m = print\n", "    try:\n        m = print\n    except Exception:\n        pass\n"] {
        check(&k(&format!("{DEF_M}{again}")), MAY_K, MAY_K, MAY_K);
    }
}

#[test]
fn guard_a_value_before_the_def_changes_nothing() {
    check(&k(&format!("    m = None\n\n{DEF_M}")), K, MAY_K, K);
}

#[test]
fn a_value_before_a_def_under_a_condition_is_dashed() {
    check(&k("    m = None\n    if change:\n        def m(self):\n            return 1\n"), MAY_K, MAY_K, MAY_K);
}

#[test]
fn guard_a_property_with_its_setter_keeps_the_two_defs() {
    let s = with_calls(&k("    @property\n    def m(self):\n        return print\n\n    @m.setter\n    def m(self, value):\n        pass\n"));
    assert_eq!(answer(&s, "typed", "x.m"), "SAME_NAME_CANDIDATES K.m K.m");
}

// ---- The wrapper (RD-304) ----

#[test]
fn guard_the_wrappers_of_the_list_keep_the_full_link() {
    for wrapped in ["property(m)", "staticmethod(m)", "classmethod(m)", "cache(m)", "functools.cache(m)", "lru_cache(m)", "lru_cache(maxsize=None)(m)", "cached_property(m)"] {
        check(&k(&format!("{DEF_M}    m = {wrapped}\n")), K, MAY_K, K);
    }
}

#[test]
fn another_function_over_the_method_is_dashed() {
    check(&k(&format!("{DEF_M}    m = change(m)\n")), MAY_K, MAY_K, MAY_K);
}

#[test]
fn a_wrapper_of_something_else_is_not_a_wrapper_of_the_method() {
    for wrapped in ["property(change, m)", "lru_cache(change)(m)"] {
        check(&k(&format!("{DEF_M}    m = {wrapped}\n")), MAY_K, MAY_K, MAY_K);
    }
}

#[test]
fn a_wrapper_is_known_by_where_it_comes_from() {
    for bring in ["def cache(f):\n    return print\n\n\n", "from app.tools import cache\n\n\n", "from app.tools import *\n\n\n"] {
        check(&format!("{bring}{}", k(&format!("{DEF_M}    m = cache(m)\n"))), MAY_K, MAY_K, MAY_K);
    }
}

// ---- The name written on the object, or on the class by a method (RD-300) ----

const INIT: &str = "    def __init__(self):\n        self.m = print\n\n";

#[test]
fn an_attribute_of_the_object_hides_the_method() {
    check(&k(&format!("{INIT}{DEF_M}")), MAY_K, K, K);
    check(&format!("class Top:\n{INIT}\nclass K(Top):\n{DEF_M}"), MAY_K, K, K);
}

#[test]
fn an_attribute_written_by_a_tuple_a_loop_or_under_a_condition_hides_it_too() {
    for write in ["self.m, self.n = print, 1", "for self.m in [print]:\n            pass", "with change(1) as self.m:\n            pass", "if change:\n            self.m = print"] {
        check(&k(&format!("    def write(self):\n        {write}\n\n{DEF_M}")), MAY_K, K, K);
    }
}

#[test]
fn guard_the_object_s_own_method_under_a_cache_keeps_the_full_link() {
    for wrapped in ["cache(self.m)", "lru_cache(maxsize=None)(self.m)"] {
        check(&k(&format!("    def __init__(self):\n        self.m = {wrapped}\n\n{DEF_M}")), K, K, K);
    }
}

#[test]
fn a_property_on_the_object_does_not_run_the_method() {
    check(&k(&format!("    def __init__(self):\n        self.m = property(self.m)\n\n{DEF_M}")), MAY_K, K, K);
}

#[test]
fn guard_the_class_and_super_do_not_go_through_the_object() {
    let s = with_calls(&k(&format!("{INIT}{DEF_M}")));
    for (caller, text) in [("named", "K.m"), ("K.by_cls", "cls.m"), ("Child.above", "super().m")] {
        assert_eq!(answer(&s, caller, text), K, "{caller}");
    }
}

#[test]
fn guard_a_property_is_not_hidden_by_the_object() {
    check(&k(&format!("{INIT}    @property\n{DEF_M}")), K, K, K);
}

#[test]
fn guard_an_attribute_only_annotated_writes_nothing() {
    check(&k(&format!("    def __init__(self):\n        self.m: Any\n\n{DEF_M}")), K, K, K);
}

#[test]
fn a_cached_property_is_hidden_by_the_object() {
    check(&k(&format!("{INIT}    @cached_property\n{DEF_M}")), MAY_K, K, K);
}

#[test]
fn a_staticmethod_is_hidden_by_the_object() {
    check(&k(&format!("{INIT}    @staticmethod\n{DEF_M}")), MAY_K, K, K);
}

#[test]
fn a_classmethod_is_hidden_by_the_object() {
    check(&k(&format!("{INIT}    @classmethod\n{DEF_M}")), MAY_K, K, K);
}

#[test]
fn a_method_under_another_descriptor_is_hidden_by_the_object() {
    for (bring, decorator) in [
        ("from sqlalchemy.orm import declared_attr\n\n\n", "declared_attr"),
        ("from sqlalchemy.ext.hybrid import hybrid_property\n\n\n", "hybrid_property"),
        ("class Of:\n    def __init__(self, f):\n        self.f = f\n\n    def __get__(self, o, t=None):\n        return self.f\n\n\n", "Of"),
    ] {
        check(&format!("{bring}{}", k(&format!("{INIT}    @{decorator}\n{DEF_M}"))), MAY_K, K, K);
    }
}

#[test]
fn an_attribute_written_on_the_class_is_dashed_by_every_receiver() {
    let write = "    @classmethod\n    def bind(cls):\n        cls.m = print\n\n";
    check(&k(&format!("{write}{DEF_M}")), MAY_K, MAY_K, MAY_K);
    check(&format!("class Top:\n{write}\nclass K(Top):\n{DEF_M}"), MAY_K, MAY_K, MAY_K);
}

// ---- The annotated field (RD-305, RD-317, RD-321) ----

/// `K(Base)` that only annotates `m`: by the class's name, the name alone, as before.
fn field(classes: &str, object: &str) {
    let s = with_calls(classes);
    for (caller, text) in [("typed", "x.m"), ("K.inside", "self.m"), ("built", "K().m")] {
        assert_eq!(answer(&s, caller, text), object, "{caller}: {classes}");
    }
}

const META: &str = "class Meta(type):\n    pass\n\n\n";

#[test]
fn a_field_that_something_may_write_is_dashed() {
    field(&format!("{BASE_M}@dataclass\nclass K(Base):\n    m: Any\n"), MAY_BASE);
    field(&format!("{BASE_M}class K(Base, BaseModel):\n    m: Any\n"), MAY_BASE);
    field(&format!("{BASE_M}{META}class K(Base, metaclass=Meta):\n    m: Any\n"), MAY_BASE);
}

#[test]
fn the_three_forms_of_the_dataclass_decorator() {
    for decorator in ["@dataclass", "@dataclass(frozen=True)", "@dataclasses.dataclass"] {
        field(&format!("{BASE_M}{decorator}\nclass K(Base):\n    m: Any\n"), MAY_BASE);
    }
}

#[test]
fn a_dataclass_of_the_project_is_any_decorator() {
    field(&format!("def dataclass(c):\n    return c\n\n\n{BASE_M}@dataclass\nclass K(Base):\n    m: Any\n"), MAY_BASE);
}

#[test]
fn guard_a_field_with_a_value_is_a_gap_on_the_object() {
    for value in ["print", "field(default_factory=lambda: print)", "field(default=print)"] {
        field(&format!("{BASE_M}@dataclass\nclass K(Base):\n    m: Any = {value}\n"), GAP);
    }
}

#[test]
fn a_plain_child_of_a_dataclass_with_the_field() {
    field(&format!("{BASE_M}@dataclass\nclass Mid(Base):\n    m: Any\n\n\nclass K(Mid):\n    pass\n"), MAY_BASE);
}

#[test]
fn a_method_under_a_dataclass_that_has_the_field() {
    for value in ["", " = None"] {
        check(&format!("@dataclass\nclass Mid:\n    m: Any{value}\n\n\nclass K(Mid):\n{DEF_M}"), MAY_K, K, K);
    }
}

#[test]
fn guard_a_class_variable_is_no_field() {
    for head in ["@dataclass\nclass K(Base):", "class K(Base, BaseModel):", "class K(Base, metaclass=ABCMeta):", "@change\nclass K(Base):"] {
        for annotation in ["ClassVar[Any]", "\"ClassVar[Any]\""] {
            field(&format!("{BASE_M}{head}\n    m: {annotation}\n"), BASE);
        }
    }
}

#[test]
fn guard_an_init_var_of_a_dataclass_is_not_written() {
    for annotation in ["InitVar[Any]", "dataclasses.InitVar[Any]"] {
        field(&format!("{BASE_M}@dataclass\nclass K(Base):\n    m: {annotation}\n"), BASE);
    }
}

#[test]
fn an_init_var_with_another_decorator_is_dashed() {
    field(&format!("{BASE_M}@define\nclass K(Base):\n    m: InitVar[Any]\n"), MAY_BASE);
}

#[test]
fn an_init_var_with_a_metaclass_is_dashed() {
    field(&format!("{BASE_M}{META}@dataclass\nclass K(Base, metaclass=Meta):\n    m: InitVar[Any]\n"), MAY_BASE);
}

#[test]
fn an_init_var_with_a_base_from_outside_is_dashed() {
    field(&format!("{BASE_M}@dataclass\nclass K(Base, BaseModel):\n    m: InitVar[Any]\n"), MAY_BASE);
}

#[test]
fn guard_a_dataclass_without_init_writes_nothing() {
    field(&format!("{BASE_M}@dataclass(init=False)\nclass K(Base):\n    m: Any\n"), BASE);
}

const NO_INIT: &str = "@dataclass(init=False)\nclass Mid(Base):\n    m: Any\n\n\n";

#[test]
fn guard_a_plain_child_of_a_dataclass_without_init() {
    field(&format!("{BASE_M}{NO_INIT}class K(Mid):\n    pass\n"), BASE);
}

#[test]
fn a_dataclass_without_init_and_a_base_from_outside_is_dashed() {
    field(&format!("{BASE_M}@dataclass(init=False)\nclass K(Base, BaseModel):\n    m: Any\n"), MAY_BASE);
}

#[test]
fn a_dataclass_without_init_and_a_metaclass_is_dashed() {
    field(&format!("{BASE_M}{META}@dataclass(init=False)\nclass K(Base, metaclass=Meta):\n    m: Any\n"), MAY_BASE);
}

#[test]
fn a_dataclass_without_init_and_another_decorator_is_dashed() {
    field(&format!("{BASE_M}@define\n@dataclass(init=False)\nclass K(Base):\n    m: Any\n"), MAY_BASE);
}

#[test]
fn a_receiver_with_a_base_from_outside_over_a_dataclass_without_init_is_dashed() {
    field(&format!("{BASE_M}{NO_INIT}class K(Mid, BaseModel):\n    pass\n"), MAY_BASE);
}

#[test]
fn a_receiver_with_a_metaclass_over_a_dataclass_without_init_is_dashed() {
    field(&format!("{BASE_M}{META}{NO_INIT}class K(Mid, metaclass=Meta):\n    pass\n"), MAY_BASE);
}

#[test]
fn a_receiver_with_another_decorator_over_a_dataclass_without_init_is_dashed() {
    field(&format!("{BASE_M}{NO_INIT}@define\nclass K(Mid):\n    pass\n"), MAY_BASE);
}

#[test]
fn a_dataclass_under_a_dataclass_without_init_writes_its_field() {
    field(&format!("{BASE_M}{NO_INIT}@dataclass\nclass K(Mid):\n    pass\n"), MAY_BASE);
}

#[test]
fn guard_a_dataclass_does_not_write_what_a_plain_class_annotates() {
    field(&format!("{BASE_M}class Mid(Base):\n    m: Any\n\n\n@dataclass\nclass K(Mid):\n    pass\n"), BASE);
}

#[test]
fn guard_generic_protocol_and_abc_are_no_base_from_outside() {
    for base in ["Generic[T]", "Protocol", "ABC"] {
        field(&format!("{BASE_M}class K(Base, {base}):\n    m: Any\n"), BASE);
        field(&format!("{BASE_M}class Mid(Base):\n    m: Any\n\n\n@dataclass\nclass K(Mid, {base}):\n    pass\n"), BASE);
        field(&format!("{BASE_M}@dataclass(init=False)\nclass K(Base, {base}):\n    m: Any\n"), BASE);
        field(&format!("{BASE_M}@dataclass\nclass K(Base, {base}):\n    m: InitVar[Any]\n"), BASE);
    }
}

#[test]
fn a_plain_class_annotates_and_only_the_receiver_has_a_base_from_outside() {
    field(&format!("{BASE_M}class Mid(Base):\n    m: Any\n\n\nclass K(Mid, BaseModel):\n    pass\n"), MAY_BASE);
}

// ---- The nested class (RD-306) ----

#[test]
fn the_last_class_of_another_one_is_read_by_its_own_body() {
    let nested = |outer: &str, inner: &str| format!("from typing import Any\n\n\n{BASE_M}class Outer:\n{outer}    class In(Base):\n        {inner}\n\n        def use(self):\n            return self.m()\n");
    // The false full link: the body of `In` was taken for the one of `Outer`, that ends at the same place.
    let s = project(&[("app/m.py", &nested("", "m = print"))]);
    assert_eq!(answer(&s, "Outer.In.use", "self.m"), GAP);
    // And the other way: the `m` of `Outer` is not the one of `In`.
    let s = project(&[("app/m.py", &nested("    m = print\n\n", "m: Any"))]);
    assert_eq!(answer(&s, "Outer.In.use", "self.m"), BASE);
}

// ---- The gaps where the method of the base may run (RD-307) ----

#[test]
fn the_method_of_the_base_under_a_wrapper_may_run() {
    check(&over("    m = cache(Base.m)\n"), MAY_BASE, MAY_BASE, MAY_BASE);
}

#[test]
fn a_field_out_of_the_init_leaves_the_method_of_the_base() {
    check(&format!("{BASE_M}@dataclass\nclass K(Base):\n    m: Any = field(init=False)\n"), MAY_BASE, MAY_BASE, MAY_BASE);
}

#[test]
fn a_field_with_a_factory_leaves_the_method_of_the_base_in_the_class() {
    check(&format!("{BASE_M}@dataclass\nclass K(Base):\n    m: Any = field(default_factory=lambda: print)\n"), GAP, MAY_BASE, MAY_BASE);
}

// ---- `del m` (RD-318) ----

/// `n` classes that have nothing to do with `K`, each with its own `m`.
fn others(n: usize) -> String {
    (0..n).map(|i| format!("class N{i}:\n{DEF_M}\n\n")).collect()
}

#[test]
fn a_deleted_method_leaves_the_one_of_the_base() {
    for n in [0, 1, 40] {
        check_all(&format!("{}{}", others(n), over(&format!("{DEF_M}    del m\n"))), BASE);
    }
}

const DEL_IF: &str = "    if change:\n        del m\n";

#[test]
fn a_method_that_may_be_deleted_is_dashed_with_the_one_of_the_base() {
    for (n, del) in [0, 1, 40].into_iter().flat_map(|n| {
        [DEL_IF, "    try:\n        change()\n        del m\n    except ValueError:\n        pass\n", "    try:\n        change()\n    except ValueError:\n        del m\n"].map(|d| (n, d))
    }) {
        check_all(&format!("{}{}", others(n), over(&format!("{DEF_M}{del}"))), BASE_OR_K);
    }
}

/// `Top.m`, and a `Base(Top)` that deletes its own under a condition.
fn twice() -> String {
    format!("class Top:\n{DEF_M}\n\nclass Base(Top):\n{DEF_M}{DEL_IF}\n\n")
}

#[test]
fn a_base_that_may_delete_its_own_too_goes_on_to_the_next() {
    let all = "SAME_NAME_CANDIDATES Base.m K.m Top.m";
    check_all(&format!("{}class K(Base):\n{DEF_M}{DEL_IF}", twice()), all);
    let left = "SAME_NAME_CANDIDATES Base.m Top.m";
    check_all(&format!("{}class K(Base):\n{DEF_M}    del m\n", twice()), left);
}

/// `Y(K)` overrides `m`: the bodies of the dispatch, asked the same.
fn overridden(body: &str) -> Setup {
    let m = format!("{HEAD}{BASE_M}class K(Base):\n{body}\n    def inside(self):\n        return self.m()\n\n\nclass Y(K):\n{DEF_M}\n\ndef typed(x: K):\n    return x.m()\n");
    project(&[("app/m.py", &m)])
}

#[test]
fn a_subclass_over_a_deleted_method() {
    for (del, bodies) in [("    del m\n", "DISPATCH_BODIES Base.m Y.m"), (DEL_IF, "DISPATCH_BODIES Base.m K.m Y.m")] {
        let s = overridden(&format!("{DEF_M}{del}"));
        assert_eq!(answer(&s, "typed", "x.m"), bodies);
        assert_eq!(answer(&s, "K.inside", "self.m"), bodies);
    }
}

#[test]
fn a_deleted_method_without_another_is_a_gap() {
    check(&k(&format!("{DEF_M}    del m\n")), GAP, GAP, GAP);
}

#[test]
fn the_method_after_the_deleted_one_passes_the_same_check() {
    check_all(&format!("class Base:\n{DEF_M}    m = print\n\n\nclass K(Base):\n{DEF_M}    del m\n"), GAP);
    let s = with_calls(&format!("class Base:\n{INIT}{DEF_M}\n\nclass K(Base):\n{DEF_M}    del m\n"));
    assert_eq!(answer(&s, "typed", "x.m"), "SAME_NAME_CANDIDATES Base.m");
}

#[test]
fn a_base_from_outside_before_the_next_one_is_dashed() {
    let only = "SAME_NAME_CANDIDATES Base.m";
    check_all(&format!("{BASE_M}class K(BaseModel, Base):\n{DEF_M}    del m\n"), only);
}

#[test]
fn a_mixed_subclass_with_another_method_after_the_deleted_one() {
    let m = format!("{BASE_M}class K(Base):\n{DEF_M}    del m\n\n\nclass Mixin(Base):\n{DEF_M}\n\nclass Y(K, Mixin):\n    pass\n\n\ndef typed(x: K):\n    return x.m()\n");
    assert_eq!(answer(&project(&[("app/m.py", &m)]), "typed", "x.m"), "DISPATCH_BODIES Base.m Mixin.m");
}

/// `K.m()`, by the name alone: dashed with the deleted one too, as before.
#[test]
fn limit_by_the_class_s_name_the_deleted_method_stays_in_the_list() {
    assert_eq!(answer(&with_calls(&over(&format!("{DEF_M}    del m\n"))), "named", "K.m"), BASE_OR_K);
}

// ---- `def m` under a condition (RD-314) ----

const DEF_IF: &str = "    if change:\n        def m(self):\n            return 1\n";
const DEF_TRY: &str = "    try:\n        import missing\n\n        def m(self):\n            return 1\n    except ImportError:\n        pass\n";

#[test]
fn a_def_under_a_condition_is_dashed_with_the_one_of_the_base() {
    for n in [0, 1, 40] {
        for body in [DEF_IF, DEF_TRY] {
            check_all(&format!("{}{}", others(n), over(body)), BASE_OR_K);
        }
    }
    for body in [DEF_IF, DEF_TRY] {
        assert_eq!(answer(&overridden(body), "typed", "x.m"), "DISPATCH_BODIES Base.m K.m Y.m");
    }
}

#[test]
fn guard_a_def_under_a_condition_without_another_stays_full() {
    // By the class's name, the name alone, as before.
    check(&k(DEF_IF), K, MAY_K, K);
}

// ---- The coroutine without an `await` (RD-315) ----

#[test]
fn a_coroutine_is_not_what_its_return_says() {
    let m = "class X:\n    def close(self):\n        return 1\n\n\nasync def make() -> X:\n    return X()\n\n\ndef plain() -> X:\n    return X()\n\n\ndef by_name():\n    x = make()\n    return x.close()\n\n\ndef direct():\n    return make().close()\n\n\ndef settled():\n    return plain().close()\n";
    let s = project(&[("app/m.py", m)]);
    assert_eq!(answer(&s, "by_name", "x.close"), "SINGLE_SAME_NAME_CANDIDATE X.close");
    assert_eq!(answer(&s, "direct", "make().close"), "SINGLE_SAME_NAME_CANDIDATE X.close");
    assert_eq!(answer(&s, "settled", "plain().close"), "full X.close");
}

// ---- The mixed class (RD-319) ----

/// `X` and `Mixin`, each with its `m`, then `classes`, and the call on an `x: X`.
fn mixed(classes: &str) -> String {
    let m = format!("{HEAD}from collections import UserList\n\n\ndef make():\n    return object\n\n\nclass X:\n{DEF_M}\n\nclass Mixin:\n{DEF_M}\n\n{classes}\n\ndef typed(x: X):\n    return x.m()\n");
    answer(&project(&[("app/m.py", &m)]), "typed", "x.m")
}

const BOTH: &str = "DISPATCH_BODIES Mixin.m X.m";

#[test]
fn a_mixin_after_a_base_from_outside_answers() {
    assert_eq!(mixed("class Y(UserList, Mixin, X):\n    pass\n"), BOTH);
}

#[test]
fn a_mixin_that_a_mixin_inherits_after_a_base_from_outside_answers() {
    assert_eq!(mixed("class Mixin2(UserList, Mixin):\n    pass\n\n\nclass Y(Mixin2, X):\n    pass\n"), BOTH);
}

#[test]
fn a_mixin_after_a_generic_class_answers() {
    assert_eq!(mixed("class G(Generic[T]):\n    pass\n\n\nclass Y(G[int], Mixin, X):\n    pass\n"), BOTH);
}

#[test]
fn a_mixin_after_a_base_without_a_name_answers() {
    assert_eq!(mixed("class Y(make(), Mixin, X):\n    pass\n"), BOTH);
}

#[test]
fn a_base_without_a_name_before_the_class_leaves_no_full_link() {
    assert_eq!(mixed("class Y(make(), X):\n    pass\n"), "DISPATCH_BODIES X.m");
}

#[test]
fn a_mixin_that_only_writes_the_attribute_leaves_no_full_link() {
    let m = format!("class X:\n{DEF_M}\n\nclass Mixin:\n{INIT}\nclass Y(Mixin, X):\n    pass\n\n\ndef typed(x: X):\n    return x.m()\n");
    assert_eq!(answer(&project(&[("app/m.py", &m)]), "typed", "x.m"), "DISPATCH_BODIES X.m");
}

#[test]
fn guard_a_mixin_before_the_class_answers_and_one_after_it_does_not() {
    assert_eq!(mixed("class Y(Mixin, X):\n    pass\n"), BOTH);
    assert_eq!(mixed("class Y(X, Mixin):\n    pass\n"), "full X.m");
}

#[test]
fn limit_a_class_from_outside_with_its_own_method_does_not_count() {
    let m = "from collections import UserList\n\n\nclass X:\n    def clear(self):\n        return 1\n\n\nclass Y(UserList, X):\n    pass\n\n\ndef typed(x: X):\n    return x.clear()\n";
    assert_eq!(answer(&project(&[("app/m.py", m)]), "typed", "x.clear"), "full X.clear");
}

#[test]
fn limit_a_class_written_in_a_function_is_not_a_subclass() {
    assert_eq!(mixed("def build():\n    class Y(Mixin, X):\n        pass\n\n    return Y\n"), "full X.m");
}

#[test]
fn limit_a_class_written_in_the_two_branches_of_an_if_is_not_a_subclass() {
    assert_eq!(mixed("if change:\n    class Y(Mixin, X):\n        pass\nelse:\n    class Y(X):\n        pass\n"), "full X.m");
}

#[test]
fn limit_a_class_made_by_type_is_not_a_subclass() {
    assert_eq!(mixed("Y = type(\"Y\", (Mixin, X), {})\n"), "full X.m");
}

// ---- The `__init__` a class inherits (RD-322) ----

const PLAIN_K: &str = "class K(Low):\n    pass\n";
/// `Mid`, that only annotates `m` and makes no `__init__`, without a base.
const NO_BASE: &str = "@dataclass(init=False)\nclass Mid:\n    m: Any\n\n\n";

#[test]
fn the_init_a_plain_class_inherits_writes_the_field() {
    field(&format!("{BASE_M}{NO_INIT}@dataclass\nclass Low(Mid):\n    pass\n\n\n{PLAIN_K}"), MAY_BASE);
    field(&format!("{BASE_M}{NO_INIT}@dataclass\nclass Lower(Mid):\n    pass\n\n\nclass Low(Lower):\n    pass\n\n\n{PLAIN_K}"), MAY_BASE);
}

/// The price of not reading its body: one that does not call `super()` runs the method of the base.
#[test]
fn an_init_by_hand_over_the_inherited_one_is_dashed() {
    for body in ["super().__init__(v)", "pass"] {
        field(&format!("{BASE_M}{NO_INIT}@dataclass\nclass Low(Mid):\n    pass\n\n\nclass K(Low):\n    def __init__(self, v):\n        {body}\n"), MAY_BASE);
    }
}

#[test]
fn another_decorator_between_the_field_and_the_receiver_is_dashed() {
    field(&format!("{BASE_M}{NO_INIT}@define\nclass Low(Mid):\n    pass\n\n\n{PLAIN_K}"), MAY_BASE);
    field(&format!("{BASE_M}class Mid(Base):\n    m: Any\n\n\n@change\nclass Low(Mid):\n    pass\n\n\n{PLAIN_K}"), MAY_BASE);
}

#[test]
fn guard_a_dataclass_beside_the_field_does_not_write_it() {
    field(&format!("{BASE_M}{NO_INIT}@dataclass\nclass Low(Base):\n    n: Any\n\n\nclass K(Low, Mid):\n    pass\n"), BASE);
}

#[test]
fn guard_a_dataclass_without_init_between_them_does_not_write_it() {
    field(&format!("{BASE_M}{NO_INIT}@dataclass(init=False)\nclass Low(Mid):\n    pass\n\n\n{PLAIN_K}"), BASE);
}

#[test]
fn limit_an_init_called_by_its_class_s_name_is_not_seen() {
    let own = "class K(Side, Low):\n    def __init__(self, v):\n        Low.__init__(self, v)\n";
    field(&format!("{BASE_M}{NO_INIT}@dataclass\nclass Side(Base):\n    n: Any\n\n\n@dataclass\nclass Low(Mid):\n    pass\n\n\n{own}"), BASE);
}

// ---- The slot with the name of the method (RD-322) ----

const BASE_PROPERTY: &str = "class Base:\n    @property\n    def m(self):\n        return print\n\n\n";

/// No full link on the object, by `cls` or by `super()`.
fn slot(classes: &str) {
    let s = with_calls(classes);
    for (caller, text) in [("typed", "x.m"), ("K.inside", "self.m"), ("built", "K().m"), ("K.by_cls", "cls.m"), ("Child.above", "super().m")] {
        assert_eq!(answer(&s, caller, text), MAY_BASE, "{caller}: {classes}");
    }
}

#[test]
fn a_dataclass_with_slots_hides_the_method() {
    slot(&format!("{BASE_M}@dataclass(init=False, slots=True)\nclass K(Base):\n    m: Any\n"));
    slot(&format!("{BASE_M}{NO_INIT}@dataclass(init=False, slots=True)\nclass K(Mid):\n    pass\n"));
}

#[test]
fn a_dataclass_with_slots_between_them_hides_the_method() {
    slot(&format!("{BASE_M}{NO_INIT}@dataclass(init=False, slots=True)\nclass Low(Mid):\n    pass\n\n\n{PLAIN_K}"));
}

#[test]
fn a_slot_hides_a_property() {
    slot(&format!("{BASE_PROPERTY}@dataclass(slots=True)\nclass K(Base):\n    m: Any\n"));
    slot(&format!("{BASE_PROPERTY}class K(Base):\n    __slots__ = (\"m\",)\n"));
}

#[test]
fn a_dataclass_with_slots_drops_the_method_of_its_own_body() {
    check_all(&format!("{NO_BASE}@dataclass(init=False, slots=True)\nclass K(Mid):\n{DEF_M}"), MAY_K);
}

#[test]
fn a_name_in_slots_by_hand_hides_the_method() {
    for value in ["(\"m\",)", "[\"n\", \"m\"]", "\"m\"", "\"n m\".split()", "{\"m\": \"text\"}", "(\"n\",) + (\"m\",)"] {
        slot(&over(&format!("    __slots__ = {value}\n")));
    }
    slot(&over("    __slots__ = (\"n\",)\n    __slots__ += (\"m\",)\n"));
    slot(&over("    __slots__: tuple = (\"m\",)\n    m: Any\n"));
}

#[test]
fn a_name_in_slots_by_hand_between_them_hides_the_method() {
    slot(&format!("{BASE_M}class Low(Base):\n    __slots__ = (\"m\",)\n\n\n{PLAIN_K}"));
}

#[test]
fn guard_slots_without_the_name_change_nothing() {
    field(&format!("{BASE_M}@dataclass(slots=True)\nclass K(Base):\n    n: Any\n"), BASE);
    field(&format!("{BASE_M}@dataclass(init=False, slots=False)\nclass K(Base):\n    m: Any\n"), BASE);
    field(&over("    __slots__ = (\"n\",)\n"), BASE);
    field(&over("    __slots__ = {\"n\": \"m\"}\n"), BASE);
}

#[test]
fn guard_what_is_no_field_makes_no_slot() {
    for annotation in ["ClassVar[Any]", "InitVar[Any]"] {
        field(&format!("{BASE_M}@dataclass(slots=True)\nclass K(Base):\n    m: {annotation}\n"), BASE);
    }
    field(&format!("{BASE_M}class Mid(Base):\n    m: Any\n\n\n@dataclass(slots=True)\nclass K(Mid):\n    pass\n"), BASE);
}

#[test]
fn guard_a_method_below_the_slot_runs() {
    check_all(&format!("class Low:\n    __slots__ = (\"m\",)\n\n\nclass K(Low):\n{DEF_M}"), K);
}

#[test]
fn limit_slots_without_the_name_written_are_not_read() {
    field(&over("    __slots__ = change(print)\n"), BASE);
}

// ---- A class that only annotates, and a subclass that binds the name (RD-322) ----

/// `x: K`, where `K` is not the last class.
fn below(classes: &str) -> String {
    let m = format!("{HEAD}{classes}\n\ndef typed(x: K):\n    return x.m()\n");
    answer(&project(&[("app/m.py", &m)]), "typed", "x.m")
}

const ONLY_ANNOTATES: &str = "class K(Base):\n    m: Any\n\n\n";
const BELOW_BASE: &str = "DISPATCH_BODIES Base.m";

#[test]
fn a_subclass_that_binds_what_the_class_annotates_leaves_no_full_link() {
    for body in ["m = print", "def __init__(self):\n        self.m = print", "__slots__ = (\"m\",)"] {
        assert_eq!(below(&format!("{BASE_M}{ONLY_ANNOTATES}class S(K):\n    {body}\n")), BELOW_BASE, "{body}");
    }
    assert_eq!(below(&format!("{BASE_M}{ONLY_ANNOTATES}@dataclass\nclass S(K):\n    m: Any\n")), BELOW_BASE);
}

#[test]
fn a_subclass_that_writes_the_field_leaves_no_full_link() {
    let no_init = NO_INIT.replace("Mid", "K");
    for decorator in ["@dataclass", "@dataclass(init=False, slots=True)", "@define"] {
        assert_eq!(below(&format!("{BASE_M}{no_init}{decorator}\nclass S(K):\n    pass\n")), BELOW_BASE, "{decorator}");
    }
    assert_eq!(below(&format!("{BASE_M}{ONLY_ANNOTATES}class S(K, BaseModel):\n    pass\n")), BELOW_BASE);
    let own = format!("{NO_BASE}class K(Mid):\n{DEF_M}\n\n@dataclass\nclass S(K):\n    pass\n");
    assert_eq!(below(&own), "DISPATCH_BODIES K.m");
}

#[test]
fn a_slot_of_a_subclass_leaves_no_full_link() {
    assert_eq!(below(&format!("{BASE_M}class K(Base):\n    pass\n\n\nclass S(K):\n    __slots__ = (\"m\",)\n")), BELOW_BASE);
}

#[test]
fn guard_a_subclass_that_binds_nothing_keeps_the_full_link() {
    assert_eq!(below(&format!("{BASE_M}{ONLY_ANNOTATES}class S(K):\n    n = print\n")), BASE);
    assert_eq!(below(&format!("{BASE_M}{}class S(K):\n    pass\n", NO_INIT.replace("Mid", "K"))), BASE);
}

/// `polar/models/order_item.py:84`: the method is only in a subclass of the written type, and the check says nothing.
#[test]
fn guard_a_method_only_in_a_subclass_is_as_before() {
    let s = "class K:\n    m: Any\n\n\nclass S(K):\n    def m(self):\n        return 1\n";
    assert_eq!(below(s), "full S.m");
}

// ---- The two gaps where the method may run (RD-322, condition 1) ----

#[test]
fn the_target_of_a_for_may_not_be_bound() {
    for target in ["m", "n, m", "(n, [m, *o])", "*m, n"] {
        check(&k(&format!("{DEF_M}\n    for {target} in ():\n        pass\n")), MAY_K, MAY_K, MAY_K);
    }
    check(&over("    for m in ():\n        pass\n"), MAY_BASE, MAY_BASE, MAY_BASE);
}

#[test]
fn guard_a_def_after_the_for_runs() {
    check(&k(&format!("    for m in ():\n        pass\n\n{DEF_M}")), K, MAY_K, K);
}

#[test]
fn the_method_kept_under_another_name_may_be_back() {
    for back in ["_orig = m\n    m = change(_orig)", "_orig = m\n    m = print\n    m = _orig", "_a = m\n    _b = _a\n    m = change(_b)", "_orig = m\n    m = lambda self: _orig(self)", "_orig = m\n    del m\n    m = _orig"] {
        check(&k(&format!("{DEF_M}\n    {back}\n")), MAY_K, MAY_K, MAY_K);
    }
    check(&over("    _orig = Base.m\n    m = change(_orig)\n"), MAY_BASE, MAY_BASE, MAY_BASE);
}

#[test]
fn guard_the_method_only_kept_under_another_name_is_full() {
    check(&k(&format!("{DEF_M}\n    _orig = m\n")), K, K, K);
}

#[test]
fn limit_a_name_kept_by_a_tuple_is_not_followed() {
    check(&k(&format!("{DEF_M}\n    _orig, n = m, 1\n    m = change(_orig)\n")), GAP, GAP, GAP);
}

// ---- The other limits written in P1b ----

#[test]
fn guard_a_name_bound_by_a_walrus_is_a_gap() {
    check(&k(&format!("{DEF_M}\n    n = [m := print]\n")), GAP, GAP, GAP);
    check(&k(&format!("{DEF_M}\n    if (m := print):\n        pass\n")), GAP, GAP, GAP);
}

/// What the value of a `:=` reads is not looked at: a gap, where `m = change(m)` is dashed.
#[test]
fn limit_a_method_wrapped_by_a_walrus_is_a_gap() {
    check(&k(&format!("{DEF_M}\n    n = [m := change(m)]\n")), GAP, GAP, GAP);
}

/// The `self` of a class written in a method is another one, and the certain full link is lost.
#[test]
fn limit_a_class_in_a_method_writes_as_the_outer_one() {
    let nested = "\n    def make(self):\n        class In:\n            def __init__(self):\n                self.m = print\n\n        return In\n";
    check(&k(&format!("{DEF_M}{nested}")), MAY_K, K, K);
}

/// `self.m` in a subclass does not change what `cls.m()` runs, and the full link is lost all the same.
#[test]
fn limit_an_attribute_of_a_subclass_s_object_counts_by_cls() {
    let m = format!("class K:\n{DEF_M}\n    @classmethod\n    def by_cls(cls):\n        return cls.m()\n\n\nclass S(K):\n{INIT}");
    assert_eq!(answer(&project(&[("app/m.py", &m)]), "K.by_cls", "cls.m"), "DISPATCH_BODIES K.m");
}

// ---- The rule of `from_session` (RD-285, RD-310 to RD-312, RD-320) ----

const RULE_HEAD: &str = "import typing\nimport typing_extensions\nfrom abc import ABC, ABCMeta\nfrom collections import UserList\nfrom typing import Generic, Iterator, Self, TypeVar, overload\nfrom pydantic import BaseModel\n\nT = TypeVar(\"T\")\n\n\ndef change(f):\n    return print\n\n\n";
/// The body does more than `return cls(..)`.
const MAKE: &str = "    @classmethod\n    def make(cls) -> Self:\n        new = cls()\n        return new\n\n";
const X_M: &str = "class X(Base):\n    def m(self):\n        return 2\n\n\n";
const Y_M: &str = "class Y(X):\n    def m(self):\n        return 3\n\n\n";
const BY_X: &str = "    x = X.make()\n    return x.m()\n";
/// The answer when the rule does not apply and the return says the class that writes the method.
const BY_WRITER: &str = "DISPATCH_BODIES Base.m X.m";
/// And when the return says nothing: by the name alone.
const BY_NAME: &str = "SAME_NAME_CANDIDATES Base.m X.m";

/// `Base`, with `make` and its own `m`; then `classes`; and `use`, with `body`.
fn from_make(base: &str, make: &str, classes: &str, body: &str) -> Setup {
    let m = format!("{RULE_HEAD}{base}\n{make}{DEF_M}\n\n{classes}def use(q=1):\n{body}");
    project(&[("app/m.py", &m)])
}

/// What `x.m()` answers in `use`.
fn made(base: &str, make: &str, classes: &str, body: &str) -> String {
    answer(&from_make(base, make, classes, body), "use", "x.m")
}

#[test]
fn a_classmethod_that_returns_self_gives_the_class_it_is_called_on() {
    assert_eq!(made("class Base:", MAKE, X_M, BY_X), "full X.m");
}

#[test]
fn the_direct_call_a_field_and_an_alias_give_the_class_too() {
    assert_eq!(answer(&from_make("class Base:", MAKE, X_M, "    return X.make().m()\n"), "use", "X.make().m"), "full X.m");
    let holder = "class C:\n    def __init__(self):\n        self.x = X.make()\n\n    def run(self):\n        return self.x.m()\n\n\n";
    assert_eq!(answer(&from_make("class Base:", MAKE, &format!("{X_M}{holder}"), "    return C()\n"), "C.run", "self.x.m"), "full X.m");
    assert_eq!(made("class Base:", MAKE, &format!("{X_M}R = X\n\n\n"), "    x = R.make()\n    return x.m()\n"), "full X.m");
}

#[test]
fn self_in_each_way_to_write_it() {
    for written in ["typing.Self", "typing_extensions.Self", "\"Self\"", "Self | None", "None | Self"] {
        assert_eq!(made("class Base:", &MAKE.replace("-> Self", &format!("-> {written}")), X_M, BY_X), "full X.m", "{written}");
    }
}

/// RD-324: the forms of `typing` that hold one type are read as that type.
#[test]
fn self_in_an_optional_a_union_or_an_annotated() {
    for written in ["Optional[Self]", "Union[Self, None]", "Annotated[Self, \"made\"]"] {
        let make = MAKE.replace("-> Self", &format!("-> {written}"));
        assert_eq!(made("from typing import Annotated, Optional, Union\n\n\nclass Base:", &make, X_M, BY_X), "full X.m", "{written}");
    }
}

/// RD-324: `Self` imported from two places has no single origin, and the rule does not apply.
#[test]
fn guard_a_self_imported_from_two_places_is_as_before() {
    let head = "try:\n    from typing import Self\nexcept ImportError:\n    from typing_extensions import Self\n\n\n";
    let m = format!("{head}class Base:\n{MAKE}{DEF_M}\n\n{X_M}def use():\n{BY_X}");
    assert_eq!(answer(&project(&[("app/m.py", &m)]), "use", "x.m"), BY_WRITER);
}

#[test]
fn the_overload_signatures_do_not_count() {
    let signatures = "    @overload\n    @classmethod\n    def make(cls) -> Self: ...\n\n    @overload\n    @classmethod\n    def make(cls, n: int) -> Self: ...\n\n";
    let body = MAKE.replace("(cls)", "(cls, n=None)");
    assert_eq!(made("class Base:", &format!("{signatures}{body}"), X_M, BY_X), "full X.m");
}

#[test]
fn a_subclass_that_overrides_the_method_is_dashed_without_the_writer_s_class() {
    assert_eq!(made("class Base:", MAKE, &format!("{X_M}{Y_M}"), BY_X), "DISPATCH_BODIES X.m Y.m");
}

/// RD-310: `return cls()` would give exactly an `X`; the body is not read.
#[test]
fn a_body_that_only_builds_the_class_is_not_read() {
    let only = "    @classmethod\n    def make(cls) -> Self:\n        return cls()\n\n";
    assert_eq!(made("class Base:", only, &format!("{X_M}{Y_M}"), BY_X), "DISPATCH_BODIES X.m Y.m");
}

/// RD-155: two classes named `X`, each call in its own.
#[test]
fn two_classes_of_the_same_name_are_told_apart() {
    let root = format!("from typing import Self\n\n\nclass Base:\n{MAKE}{DEF_M}");
    let own = format!("from app.root import Base\n\n\n{X_M}");
    let used = "from app.a import X as A\nfrom app.b import X as B\n\n\ndef one():\n    x = A.make()\n    return x.m()\n\n\ndef two():\n    x = B.make()\n    return x.m()\n";
    let s = project(&[("app/root.py", &root), ("app/a.py", &own), ("app/b.py", &own), ("app/m.py", used)]);
    for (caller, file) in [("one", "app/a.py"), ("two", "app/b.py")] {
        assert_eq!(answer(&s, caller, "x.m"), "full X.m");
        let id = &s.graph.nodes.values().find(|n| n.category == "symbol" && n.label == caller).unwrap().id;
        let calls = s.graph.calls_from(id, 1, 90, &s.syntax, &BTreeMap::new()).unwrap();
        let to = &calls.links.iter().find(|l| l.text.starts_with("x.m")).unwrap().to;
        let declared = s.graph.edges.iter().find(|e| e.kind == "declares" && e.to == *to).unwrap();
        assert_eq!(declared.evidence.path, file);
    }
}

/// RD-312, condition 1: `ABC` is no metaclass written in the project.
#[test]
fn an_abc_is_no_metaclass() {
    assert_eq!(made("class Base(ABC):", MAKE, X_M, BY_X), "full X.m");
    assert_eq!(made("class Base:", MAKE, &X_M.replace("(Base)", "(Base, ABC)"), BY_X), "full X.m");
}

/// RD-320: a base from outside does not take the rule away.
#[test]
fn a_class_of_a_library_as_a_base_does_not_count() {
    assert_eq!(made("class Base(BaseModel):", MAKE, X_M, BY_X), "full X.m");
}

/// RD-312: another class may be under the name.
#[test]
fn guard_a_decorator_or_a_metaclass_on_the_class_or_on_a_base_is_as_before() {
    for base in ["@change\nclass Base:", "class Base(metaclass=ABCMeta):"] {
        assert_eq!(made(base, MAKE, X_M, BY_X), BY_WRITER, "{base}");
    }
    for class in [format!("@change\n{X_M}"), X_M.replace("(Base)", "(Base, metaclass=ABCMeta)")] {
        assert_eq!(made("class Base:", MAKE, &class, BY_X), BY_WRITER, "{class}");
    }
}

/// A base the rule cannot name may have a decorator or a metaclass.
#[test]
fn guard_a_base_without_a_name_is_as_before() {
    assert_eq!(made("class Base:", MAKE, &X_M.replace("(Base)", "(Base, change(print))"), BY_X), BY_WRITER);
}

#[test]
fn guard_a_child_that_makes_another_type_gives_that_type() {
    let child = "class Other:\n    def m(self):\n        return 4\n\n\nclass Z(X):\n    @classmethod\n    def make(cls) -> Other:\n        return Other()\n\n\n";
    assert_eq!(made("class Base:", MAKE, &format!("{X_M}{child}"), "    x = Z.make()\n    return x.m()\n"), "full Other.m");
}

#[test]
fn guard_a_make_bound_to_something_else_on_the_way_is_dashed() {
    let class = X_M.replace("class X(Base):\n", "class X(Base):\n    make = change(print)\n\n");
    assert_eq!(made("class Base:", MAKE, &class, BY_X), "RECEIVER_TYPE_NOT_WRITTEN Base.m X.m");
}

#[test]
fn guard_only_the_name_of_a_class_gives_the_class() {
    let inside = |method: &str| X_M.replace("class X(Base):\n", &format!("class X(Base):\n{method}\n"));
    let by_cls = inside("    @classmethod\n    def through(cls):\n        x = cls.make()\n        return x.m()\n");
    let by_super = inside("    @classmethod\n    def through(cls):\n        x = super().make()\n        return x.m()\n");
    let by_self = inside("    def through(self):\n        x = self.make()\n        return x.m()\n");
    for (class, expected) in [(by_cls, BY_WRITER), (by_super, BY_NAME), (by_self, BY_WRITER)] {
        assert_eq!(answer(&from_make("class Base:", MAKE, &class, "    return X\n"), "X.through", "x.m"), expected, "{class}");
    }
    let by_object = "    o = X()\n    x = o.make()\n    return x.m()\n";
    assert_eq!(made("class Base:", MAKE, X_M, by_object), BY_WRITER);
    let plain = "    def make(self) -> Self:\n        return self\n\n";
    assert_eq!(made("class Base:", plain, X_M, by_object), BY_WRITER);
    assert_eq!(made("class Base:", plain, X_M, "    x = X.make(X())\n    return x.m()\n"), BY_WRITER);
}

#[test]
fn guard_a_self_or_a_classmethod_of_the_project_and_other_decorators_are_as_before() {
    let own_self = "Self = change\n\n\nclass Base:";
    assert_eq!(made(own_self, MAKE, X_M, BY_X), BY_WRITER);
    let own_classmethod = "def classmethod(f):\n    return staticmethod(print)\n\n\nclass Base:";
    assert_eq!(made(own_classmethod, MAKE, X_M, BY_X), BY_WRITER);
    for make in [
        MAKE.replace("    @classmethod\n", "    @change\n    @classmethod\n"),
        MAKE.replace("    @classmethod\n", "    @classmethod\n    @change\n"),
        MAKE.replace("@classmethod", "@staticmethod").replace("(cls)", "(cls=print)"),
    ] {
        assert_eq!(made("class Base:", &make, X_M, BY_X), BY_WRITER, "{make}");
    }
}

#[test]
fn guard_a_collection_of_self_and_a_coroutine_are_as_before() {
    for written in ["list[Self]", "Iterator[Self]"] {
        assert_eq!(made("class Base:", &MAKE.replace("-> Self", &format!("-> {written}")), X_M, BY_X), BY_NAME, "{written}");
    }
    assert_eq!(made("class Base:", &MAKE.replace("def make", "async def make"), X_M, BY_X), BY_NAME);
}

#[test]
fn guard_a_variable_bound_to_two_classes_is_dashed() {
    let w = "class W(Base):\n    def m(self):\n        return 5\n\n\n";
    let body = "    if q:\n        x = X.make()\n    else:\n        x = W.make()\n    return x.m()\n";
    let found = made("class Base:", MAKE, &format!("{X_M}{w}"), body);
    assert!(!found.starts_with("full") && found.ends_with("Base.m W.m X.m"), "{found}");
}

// ---- The mixed class (RD-319), by `x = X.make()`, with `make` in a class above ----

/// `Root`, with `make`; `X(Root)` and `Mixin`, each with its `m`; then `classes`.
fn mixed_made(classes: &str) -> String {
    let m = format!("{RULE_HEAD}def make():\n    return object\n\n\nclass Root:\n{MAKE}\nclass X(Root):\n{DEF_M}\n\nclass Mixin:\n{DEF_M}\n\n{classes}\n\ndef use():\n{BY_X}");
    answer(&project(&[("app/m.py", &m)]), "use", "x.m")
}

#[test]
fn a_mixed_subclass_answers_for_what_make_gives() {
    for classes in [
        "class Y(UserList, Mixin, X):\n    pass\n",
        "class Mixin2(UserList, Mixin):\n    pass\n\n\nclass Y(Mixin2, X):\n    pass\n",
        "class G(Generic[T]):\n    pass\n\n\nclass Y(G[int], Mixin, X):\n    pass\n",
        "class Y(make(), Mixin, X):\n    pass\n",
        "class Y(Mixin, X):\n    pass\n",
    ] {
        assert_eq!(mixed_made(classes), BOTH, "{classes}");
    }
    assert_eq!(mixed_made("class Y(make(), X):\n    pass\n"), "DISPATCH_BODIES X.m");
    assert_eq!(mixed_made("class Y(X, Mixin):\n    pass\n"), "full X.m");
}

#[test]
fn a_mixin_that_only_writes_the_attribute_answers_for_what_make_gives() {
    let m = format!("{RULE_HEAD}class Root:\n{MAKE}\nclass X(Root):\n{DEF_M}\n\nclass Mixin:\n{INIT}\nclass Y(Mixin, X):\n    pass\n\n\ndef use():\n{BY_X}");
    assert_eq!(answer(&project(&[("app/m.py", &m)]), "use", "x.m"), "DISPATCH_BODIES X.m");
}

/// RD-319, condition 1: here the rule makes the answer worse, from a dashed link to a full one that may be false.
#[test]
fn limit_a_mixed_subclass_the_rule_does_not_read_leaves_a_full_link() {
    for classes in [
        "def build():\n    class Y(Mixin, X):\n        pass\n\n    return Y\n",
        "if change:\n    class Y(Mixin, X):\n        pass\nelse:\n    class Y(X):\n        pass\n",
        "Y = type(\"Y\", (Mixin, X), {})\n",
    ] {
        assert_eq!(mixed_made(classes), "full X.m", "{classes}");
    }
    let clear = format!("{RULE_HEAD}class Root:\n{MAKE}\nclass X(Root):\n    def clear(self):\n        return 1\n\n\nclass Y(UserList, X):\n    pass\n\n\ndef use():\n    x = X.make()\n    return x.clear()\n");
    assert_eq!(answer(&project(&[("app/m.py", &clear)]), "use", "x.clear"), "full X.clear");
}
