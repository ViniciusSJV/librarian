//! Step 5i, the correction (RD-300, RD-304 to RD-307, RD-314, RD-315, RD-317 to RD-319, RD-321): a full link of
//! Python to a method holds only if the name is still that method when the call runs, in the body of its class and
//! on the object. When it may be something else, the link is dashed; when the method never runs, the next one
//! answers, or the call is a gap.
//!
//! The tests named `guard_` pass without the correction too: they fix what must stay. The ones named `limit_` fix
//! an answer that is a known limit.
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
