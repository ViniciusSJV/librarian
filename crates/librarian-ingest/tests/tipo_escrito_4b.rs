//! Step 4b (RD-76): the written type of the receiver, in Rust, read by six patterns, each name by the
//! scope of the file where it is written (D8): P1 a type from outside with a trait of the project, P2 a
//! struct field of another file, P3 an array's element, P4 a literal generic argument, P5 `let x =
//! r.m(..)` bound by a full link, P6 a method's return in the middle of the path. And the reason
//! `RECEIVER_TYPE_NOT_WRITTEN` (D5, D10). One test per pattern and per limit.
use librarian_ingest::{
    generate,
    graph::v2::{self, CallLink},
    Catalog, Config,
};
use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

const LIB: &str = "pub mod equivalente;\npub mod tupla;\npub mod raio;\npub mod matriz;\npub mod caixa;\npub mod pontos;\npub mod casos;\n";

const EQUIVALENTE: &str = "use crate::tupla::Tupla;

pub trait Equivale<T> {
    fn equivale(&self, outro: T) -> bool;
}

impl Equivale<f64> for f64 {
    fn equivale(&self, outro: f64) -> bool {
        (*self - outro).abs() < 0.001
    }
}

impl Equivale<Tupla> for Tupla {
    fn equivale(&self, outro: Tupla) -> bool {
        self.x.equivale(outro.x)
    }
}

pub trait Arredonda {
    fn floor(&self) -> f64;
}

impl Arredonda for f64 {
    fn floor(&self) -> f64 {
        0.0
    }
}
";

const TUPLA: &str = "use std::ops;

pub struct Tupla {
    pub x: f64,
    pub y: f64,
}

impl Tupla {
    pub fn fecha(&self) -> f64 {
        self.x
    }

    pub fn normaliza(&self) -> Tupla {
        Tupla { x: self.x, y: self.y }
    }

    pub fn unica(&self) -> Tupla {
        Tupla { x: self.x, y: self.y }
    }
}

impl ops::Sub for Tupla {
    type Output = Tupla;

    fn sub(self, outro: Tupla) -> Tupla {
        Tupla { x: self.x - outro.x, y: self.y - outro.y }
    }
}
";

const RAIO: &str = "use crate::matriz::Matriz;
use crate::tupla::Tupla;

pub struct Raio {
    pub origem: Tupla,
    pub dir: Tupla,
}

pub struct CaixaBoa {
    pub t: Tupla,
}

pub struct Mundo {
    pub n: usize,
}

pub struct Lista {
    pub n: usize,
}

pub struct Outra {
    pub n: usize,
}

impl Raio {
    pub fn fecha(&self) -> f64 {
        0.0
    }

    pub fn normaliza(&self) -> Raio {
        Raio { origem: self.origem.normaliza(), dir: self.dir.normaliza() }
    }

    pub fn transforma(&self) -> Matriz<4> {
        Matriz { dados: [[0.0; 4]; 4] }
    }
}

impl Mundo {
    pub fn intersecta(&self, r: Raio) -> Lista {
        Lista { n: self.n }
    }
}

impl Lista {
    pub fn acerto(&self) -> f64 {
        0.0
    }
}

impl Outra {
    pub fn acerto(&self) -> f64 {
        1.0
    }
}
";

const MATRIZ: &str = "use crate::equivalente::Equivale;

pub struct Matriz<const D: usize> {
    pub dados: [[f64; D]; D],
}

impl<const D: usize> Matriz<D> {
    pub fn linhas(&self) -> usize {
        D
    }
}

impl Matriz<2> {
    pub fn det(&self) -> f64 {
        0.0
    }

    pub fn zero(&self) -> bool {
        self.dados[0][1].equivale(0.0)
    }
}

impl Matriz<3> {
    pub fn sub(&self) -> Matriz<2> {
        Matriz { dados: [[0.0; 2]; 2] }
    }

    pub fn det(&self) -> f64 {
        0.0
    }
}

impl Matriz<4> {
    pub fn sub(&self) -> Matriz<3> {
        Matriz { dados: [[0.0; 3]; 3] }
    }

    pub fn inversa(&self) -> Self {
        Matriz { dados: self.dados }
    }
}

pub struct Grade {
    pub n: usize,
}

impl Grade {
    pub fn linhas(&self) -> usize {
        self.n
    }
}
";

/// A `Tupla` of another crate, by a `use`; and a field whose type is a generic parameter named as a
/// struct of the project.
const CAIXA: &str = "use outra::Tupla;

pub struct Caixa {
    pub t: Tupla,
}

pub struct Item {
    pub n: usize,
}

impl Item {
    pub fn fecha(&self) -> f64 {
        0.0
    }
}

pub struct Generica<Item> {
    pub inner: Item,
}
";

/// Two types of the project with the same name, in two modules (the limit that stays, D8).
const PONTOS: &str = "pub mod a {
    pub struct Ponto {
        pub n: usize,
    }

    impl Ponto {
        pub fn mede(&self) -> f64 {
            1.0
        }
    }
}

pub mod b {
    pub struct Ponto {
        pub n: usize,
    }

    impl Ponto {
        pub fn mede(&self) -> f64 {
            2.0
        }
    }
}

use a::Ponto;

pub struct Linha {
    pub p: Ponto,
}
";

const CASOS: &str = "use crate::caixa::{Caixa, Generica};
use crate::equivalente::{Arredonda, Equivale};
use crate::matriz::Matriz;
use crate::pontos::Linha;
use crate::raio::{CaixaBoa, Mundo, Raio};
use crate::tupla::Tupla;

pub fn p1_p2(r: Raio) -> bool {
    r.dir.y.equivale(0.0)
}

pub fn p3(m: Matriz<2>) -> bool {
    m.dados[0][1].equivale(0.0)
}

pub fn p4(m4: Matriz<4>) -> Matriz<3> {
    m4.sub()
}

pub fn p4_generico(m4: Matriz<4>) -> usize {
    m4.linhas()
}

pub fn p5(mundo: Mundo, r: Raio) -> f64 {
    let xs = mundo.intersecta(r);
    xs.acerto()
}

pub fn p5_unique() -> f64 {
    let sem = fora::cria();
    let t = sem.unica();
    t.fecha()
}

pub fn p6(r: Raio) -> Matriz<4> {
    r.transforma().inversa()
}

pub fn p6_dois(m4: Matriz<4>) -> f64 {
    m4.sub().det()
}

pub fn limite_p1(x: f64) -> f64 {
    x.floor()
}

pub fn de_fora(c: Caixa) -> f64 {
    c.t.fecha()
}

pub fn de_dentro(c: CaixaBoa) -> f64 {
    c.t.fecha()
}

pub fn generico(g: Generica<Tupla>) -> f64 {
    g.inner.fecha()
}

pub fn mesmo_nome(l: Linha) -> f64 {
    l.p.mede()
}

pub fn operador_do_projeto(para: Tupla, de: Tupla) -> Tupla {
    (para - de).normaliza()
}

pub fn operador_de_fora(x: f64) -> bool {
    (x % 2.0).equivale(0.0)
}

pub fn chamada_de_fora() -> f64 {
    let v = fora::cria();
    v.fecha()
}
";

const PYTHON: &str = "import json


class A:
    def get(self, k):
        return k


class B:
    def get(self, k):
        return k


def py_de_fora(s):
    doc = json.loads(s)
    return doc.get(\"a\")


def py_sem_tipo(o):
    return o.get(\"a\")
";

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

fn setup() -> Setup {
    let root = std::env::temp_dir().join(format!("tipo4b-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst)));
    let _ = fs::remove_dir_all(&root);
    for (path, text) in [
        ("src/lib.rs", LIB),
        ("src/equivalente.rs", EQUIVALENTE),
        ("src/tupla.rs", TUPLA),
        ("src/raio.rs", RAIO),
        ("src/matriz.rs", MATRIZ),
        ("src/caixa.rs", CAIXA),
        ("src/pontos.rs", PONTOS),
        ("src/casos.rs", CASOS),
        ("pkg/__init__.py", ""),
        ("pkg/casos.py", PYTHON),
    ] {
        let file = root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    let project = Project(root);
    let path = project.0.join("edition");
    let config = Config { package_roots: vec![], project: "tipo4b".into(), inputs: vec!["src".into(), "pkg".into()] };
    generate(&project.0, &config, &path).unwrap();
    let catalog = Catalog::load(&path).unwrap();
    let graph = v2::Graph::build(&catalog);
    let syntax = catalog.call_syntax();
    Setup { _project: project, graph, syntax }
}

fn symbol(graph: &v2::Graph, label: &str) -> String {
    let found: Vec<_> = graph.nodes.values().filter(|n| n.category == "symbol" && n.label == label).collect();
    assert_eq!(found.len(), 1, "{label}");
    found[0].id.clone()
}

/// The links `/api/calls` gives a call of `caller`, by its text.
fn links(s: &Setup, caller: &str, text: &str) -> Vec<CallLink> {
    let calls = s.graph.calls_from(&symbol(&s.graph, caller), 1, 50, &s.syntax, &BTreeMap::new()).unwrap();
    calls.links.into_iter().filter(|l| l.text == text).collect()
}

/// One full link by the type, to `target`.
fn full(s: &Setup, caller: &str, text: &str, target: &str) {
    let found = links(s, caller, text);
    let shown: Vec<_> = found.iter().map(|l| (s.graph.nodes[&l.to].label.as_str(), l.resolution.as_str(), l.certainty, l.basis.as_str())).collect();
    assert_eq!(shown, vec![(target, "type", "full", "type")], "{caller}: {text}");
}

/// Dashed among several candidates, with a reason; the labels of the candidates.
fn dashed(s: &Setup, caller: &str, text: &str, reason: &str) -> Vec<String> {
    let found = links(s, caller, text);
    assert!(found.len() > 1, "{caller}: {text}: {found:?}");
    assert!(found.iter().all(|l| l.certainty == "dashed" && l.resolution == "homonym" && l.reason.as_deref() == Some(reason)), "{caller}: {text}: {found:?}");
    let mut labels: Vec<String> = found.iter().map(|l| s.graph.nodes[&l.to].label.clone()).collect();
    labels.sort();
    labels
}

#[test]
fn p1_p2_a_field_of_another_file_and_a_type_from_outside_with_a_trait_of_the_project() {
    let s = setup();
    // `r: Raio` -> `dir: Tupla` (raio.rs) -> `y: f64` (tupla.rs) -> `impl Equivale<f64> for f64`.
    full(&s, "p1_p2", "r.dir.y.equivale(0.0)", "impl Equivale<f64> for f64::equivale");
    // `self.x` with `Tupla` declared in another file.
    full(&s, "impl Equivale<Tupla> for Tupla::equivale", "self.x.equivale(outro.x)", "impl Equivale<f64> for f64::equivale");
    // A field whose struct imports a `Tupla` of the project: the project's.
    full(&s, "de_dentro", "c.t.fecha()", "impl Tupla::fecha");
}

#[test]
fn p3_an_arrays_element() {
    let s = setup();
    full(&s, "p3", "m.dados[0][1].equivale(0.0)", "impl Equivale<f64> for f64::equivale");
    full(&s, "impl Matriz<2>::zero", "self.dados[0][1].equivale(0.0)", "impl Equivale<f64> for f64::equivale");
}

#[test]
fn p4_a_literal_argument_chooses_the_impl_and_a_generic_impl_fits_any() {
    let s = setup();
    full(&s, "p4", "m4.sub()", "impl Matriz<4>::sub");
    // `impl<const D: usize> Matriz<D>` fits `Matriz<4>`: its `linhas`, not `Grade::linhas`.
    let found = links(&s, "p4_generico", "m4.linhas()");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!((found[0].certainty, found[0].basis.as_str()), ("full", "type"));
    assert!(s.graph.nodes[&found[0].to].label.starts_with("impl Matriz<D>"), "{}", s.graph.nodes[&found[0].to].label);
}

#[test]
fn p5_a_method_call_binds_by_a_full_link_only() {
    let s = setup();
    // `mundo.intersecta(r)` by the type of `mundo`: `-> Lista`.
    full(&s, "p5", "xs.acerto()", "impl Lista::acerto");
    // `sem.unica()` is linked by the name alone (`unique`): `t` gets no type, and the call stays dashed.
    let candidates = dashed(&s, "p5_unique", "t.fecha()", "SAME_NAME_CANDIDATES");
    assert_eq!(candidates, ["impl Item::fecha", "impl Raio::fecha", "impl Tupla::fecha"]);
}

#[test]
fn p6_a_methods_return_in_the_path_and_not_with_two_impls() {
    let s = setup();
    // `transforma` of `Raio`, `-> Matriz<4>`; `inversa` is linked by the type, not by the name alone.
    full(&s, "p6", "r.transforma().inversa()", "impl Matriz<4>::inversa");
    // `sub` is in two impls of `Matriz`: the path stops, and `det` stays dashed.
    let candidates = dashed(&s, "p6_dois", "m4.sub().det()", "SAME_NAME_CANDIDATES");
    assert_eq!(candidates, ["impl Matriz<2>::det", "impl Matriz<3>::det"]);
}

#[test]
fn the_scope_decides_a_type_of_another_crate_is_not_the_projects() {
    let s = setup();
    // `use outra::Tupla;` in caixa.rs: `c.t` is not the project's `Tupla`.
    let found = links(&s, "de_fora", "c.t.fecha()");
    assert!(found.len() > 1 && found.iter().all(|l| l.certainty == "dashed"), "{found:?}");
}

#[test]
fn a_field_of_a_generic_type_is_not_read() {
    let s = setup();
    // `inner: Item` with `Item` a parameter of `Generica<Item>`, not the struct `Item` of the project.
    let found = links(&s, "generico", "g.inner.fecha()");
    assert!(found.len() > 1 && found.iter().all(|l| l.certainty == "dashed"), "{found:?}");
}

#[test]
fn limit_two_types_of_the_project_with_one_name_stay_dashed() {
    let s = setup();
    // The limit that stays (D8): the scope gives `a::Ponto`, but the method is chosen among the impls by
    // the type's name, and `b::Ponto` has one too. The call is not settled: dashed, never a false link.
    let found = links(&s, "mesmo_nome", "l.p.mede()");
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found.iter().all(|l| l.certainty == "dashed"), "{found:?}");
}

#[test]
fn limit_p1_a_method_of_the_type_itself_is_not_known() {
    let s = setup();
    // The limit of P1 (D3): in Rust, `f64::floor` (a method of the type itself, of the std) wins over
    // the trait's `floor`; the rule does not know the std's methods and links the trait's. Written here
    // so that a change to it is seen; no such case in the two measured projects (only `Equivalence`).
    full(&s, "limite_p1", "x.floor()", "impl Arredonda for f64::floor");
}

#[test]
fn the_reason_says_the_type_comes_from_outside_only_when_the_code_shows_it() {
    let s = setup();
    // An operator the project does not implement (`%`, D10).
    dashed(&s, "operador_de_fora", "(x % 2.0).equivale(0.0)", "RECEIVER_TYPE_NOT_WRITTEN");
    // Bound to a call that has no candidate in the project.
    dashed(&s, "chamada_de_fora", "v.fecha()", "RECEIVER_TYPE_NOT_WRITTEN");
    // An operator the project implements (`impl ops::Sub for Tupla`): its type is written in the project.
    dashed(&s, "operador_do_projeto", "(para - de).normaliza()", "SAME_NAME_CANDIDATES");
    // Python: bound to a call of another module (`json.loads`); a parameter says nothing.
    dashed(&s, "py_de_fora", "doc.get(\"a\")", "RECEIVER_TYPE_NOT_WRITTEN");
    dashed(&s, "py_sem_tipo", "o.get(\"a\")", "SAME_NAME_CANDIDATES");
}
