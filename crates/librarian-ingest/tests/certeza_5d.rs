//! Step 5d, "harden the certainty" (RD-188 to RD-192, RD-195, RD-197): what the scope knows goes out of the project
//! with or without a same-named declaration (the option C); a receiver with a call or an index is not decided
//! by its first name; a return types a receiver only from a full link; the written type of a receiver counts
//! only as the scope lets it; a name no scope binds goes out only when a builtin or of the prelude. One test
//! per case, and the limits that stay.
use librarian_ingest::{generate, graph::v2, Catalog, Config};
use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

const PY_CASOS: &str = "import json
import os
import apprise
from threading import Thread
from django.shortcuts import redirect
from django.utils.timezone import now
from django.core import mail
from django.core.signing import TimestampSigner
from fora.util import ajuda

Data = dict[str, str]


def nome_importado():
    redirect(\"/\")


def builtin(x):
    return len(x)


def nome_que_ninguem_define(x):
    ajudante(x)
    uso()


def receptor_importado(x):
    return json.dumps(x)


def receptor_com_atributo():
    return os.path.join(\"a\", \"b\")


def receptor_com_chamada():
    return now().replace(microsecond=0)


def receptor_com_chamada_e_candidata():
    return TimestampSigner().sign(\"a\")


def receptor_com_indice():
    return mail.outbox[1].subject.startswith(\"x\")


def pacote_fora_das_pastas():
    ajuda()


class Trabalho(Thread):
    def __init__(self):
        Thread.__init__(self)


class Assinador:
    def sign(self, valor):
        return valor


class Peca:
    def uso(self):
        return 1


class Outra:
    def uso(self):
        return 2


class Molde:
    def faz(self) -> Peca:
        return Peca()


class MoldeA:
    def faz2(self) -> Peca:
        return Peca()


class MoldeB:
    def faz2(self) -> Peca:
        return Peca()


def retorno_de_linha_cheia():
    m = Molde()
    x = m.faz()
    x.uso()


def retorno_de_unique(m):
    x = m.faz()
    x.uso()


def retorno_de_homonimos(m):
    x = m.faz2()
    x.uso()


def tipo_de_fora_de_mesmo_nome():
    a = apprise.Apprise()
    a.adiciona(1)


def alias_local(data: Data):
    data.codifica()


def variavel(apps):
    Project = apps.get_model(\"accounts\", \"Project\")
    project = Project()
    project.grava()
";

/// Classes of the project with the names that `casos.py` takes from elsewhere (RD-191).
const PY_OUTRO: &str = "class Apprise:
    def adiciona(self, x):
        return x


class Data:
    def codifica(self):
        return b\"\"


class Project:
    def grava(self):
        return None
";

/// Nine `__init__` besides `Trabalho.__init__`: above the limit of 8 candidates.
fn py_muitos() -> String {
    (0..9).map(|i| format!("class Muitos{i}:\n    def __init__(self):\n        self.n = {i}\n\n\n")).collect()
}

const RS_LIB: &str = "pub mod coisas;\npub mod casos;\npub mod fora;\n";

const RS_COISAS: &str = "pub struct Coisa;

impl Coisa {
    pub fn usa(&self) -> u8 {
        1
    }
}

pub struct Outra;

impl Outra {
    pub fn usa(&self) -> u8 {
        2
    }
}

pub fn cria() -> Coisa {
    Coisa
}

pub mod a {
    use super::Coisa;

    pub fn cria2() -> Coisa {
        Coisa
    }
}

pub mod b {
    use super::Coisa;

    pub fn cria2() -> Coisa {
        Coisa
    }
}

pub struct Ponto;

impl Ponto {
    pub fn new() -> Ponto {
        Ponto
    }

    pub fn mede(&self) -> f64 {
        0.0
    }
}
";

const RS_CASOS: &str = "use std::mem::swap;

pub fn preludio() -> Option<u8> {
    Some(1)
}

pub fn use_de_outra_crate() {
    let (mut a, mut b) = (1, 2);
    swap(&mut a, &mut b);
}

pub fn rs_nome_que_ninguem_define() {
    gerado();
}

pub fn rs_retorno_de_unique() -> u8 {
    let x = outra::cria();
    x.usa()
}

pub fn rs_retorno_de_homonimos() -> u8 {
    let y = outra::cria2();
    y.usa()
}

pub fn vec_novo() -> Vec<u8> {
    Vec::new()
}
";

/// `Ponto` here is another crate's, with the name of the project's `Ponto` (RD-191).
const RS_FORA: &str = "use outra::Ponto;

pub fn rs_tipo_de_fora(p: Ponto) -> f64 {
    p.mede()
}

pub fn rs_t_f_de_fora() -> Ponto {
    Ponto::new()
}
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
    let root = std::env::temp_dir().join(format!("certeza5d-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst)));
    let _ = fs::remove_dir_all(&root);
    let muitos = py_muitos();
    for (path, text) in [
        ("src/lib.rs", RS_LIB),
        ("src/coisas.rs", RS_COISAS),
        ("src/casos.rs", RS_CASOS),
        ("src/fora.rs", RS_FORA),
        ("pkg/__init__.py", ""),
        ("pkg/casos.py", PY_CASOS),
        ("pkg/outro.py", PY_OUTRO),
        ("pkg/muitos.py", muitos.as_str()),
        // A package of the project outside the analysed folders (`inputs`): the limit of RD-188.
        ("fora/__init__.py", ""),
        ("fora/util.py", "def ajuda():\n    return None\n"),
    ] {
        let file = root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    let project = Project(root);
    let path = project.0.join("edition");
    let config = Config { package_roots: vec![], project: "certeza5d".into(), inputs: vec!["src".into(), "pkg".into()] };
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

/// What `/api/calls` answers for a call of `caller`, by its text, in one line: `out:<basis>`,
/// `gap:<reason>`, or `<certainty>:<resolution>:<basis>[:<reason>]` with the targets.
fn answer(s: &Setup, caller: &str, text: &str) -> String {
    let calls = s.graph.calls_from(&symbol(&s.graph, caller), 1, 50, &s.syntax, &BTreeMap::new()).unwrap();
    let mut found: Vec<String> = vec![];
    found.extend(calls.out_of_project.iter().filter(|o| o.text == text).map(|o| format!("out:{}", o.basis)));
    found.extend(calls.unresolved.iter().filter(|u| u.text == text).map(|u| format!("gap:{}", u.reason)));
    let links: Vec<_> = calls.links.iter().filter(|l| l.text == text).collect();
    if let Some(l) = links.first() {
        let mut targets: Vec<&str> = links.iter().map(|l| s.graph.nodes[&l.to].label.as_str()).collect();
        targets.sort();
        let reason = l.reason.as_deref().map(|r| format!(":{r}")).unwrap_or_default();
        found.push(format!("{}:{}:{}{reason} {}", l.certainty, l.resolution, l.basis, targets.join(" | ")));
    }
    assert_eq!(found.len(), 1, "{caller}: {text}: {found:?}");
    found.remove(0)
}

#[test]
fn option_c_what_the_scope_binds_outside_goes_out_without_a_same_named_declaration() {
    let s = setup();
    // A name imported from outside, a builtin (Python).
    assert_eq!(answer(&s, "nome_importado", "redirect"), "out:import");
    assert_eq!(answer(&s, "builtin", "len"), "out:scope");
    // The prelude and a `use` of another crate (Rust).
    assert_eq!(answer(&s, "preludio", "Some"), "out:scope");
    assert_eq!(answer(&s, "use_de_outra_crate", "swap"), "out:import");
    // A receiver imported from outside with no same-named declaration, and one above the limit (9 + 1 `__init__`).
    assert_eq!(answer(&s, "receptor_importado", "json.dumps(x)"), "out:import");
    assert_eq!(answer(&s, "Trabalho.__init__", "Thread.__init__(self)"), "out:import");
}

#[test]
fn a_name_no_scope_binds_goes_out_only_when_a_builtin_or_of_the_prelude() {
    let s = setup();
    // Step 5d (RD-197): a name no scope binds that is no builtin is no fact: a gap, as the G3 asks.
    assert_eq!(answer(&s, "nome_que_ninguem_define", "ajudante"), "gap:NO_CANDIDATE_IN_PROJECT");
    // Also with same-named methods in the project (`Peca.uso`, `Outra.uso`): the scope binds no `uso`.
    assert_eq!(answer(&s, "nome_que_ninguem_define", "uso"), "gap:NO_CANDIDATE_IN_PROJECT");
    // Rust: a name that is not of the prelude (an item a macro could make) stays a gap too.
    assert_eq!(answer(&s, "rs_nome_que_ninguem_define", "gerado"), "gap:NO_CANDIDATE_IN_PROJECT");
}

#[test]
fn limit_a_package_of_the_project_outside_the_analysed_folders_is_from_outside() {
    let s = setup();
    // The limit of RD-188, shown and not fixed: `fora/` is the project's, but not in `inputs`, so the rule does
    // not find `fora.util` and says "from outside". A full link out of the project, a false one. Since step 5e
    // (RD-201) the rule knows two roots of the project: the first folder of an analysed path (R1: `src`, `pkg`
    // here, not `fora`) and a root the person declared (R2, the `package_roots` of the configuration). `fora` is
    // neither; declared, the call is a gap (`polar_5e.rs`, the R2 test).
    assert_eq!(answer(&s, "pacote_fora_das_pastas", "ajuda"), "out:import");
}

#[test]
fn a_receiver_with_a_call_or_an_index_is_not_decided_by_its_first_name() {
    let s = setup();
    // RD-189: `now` is imported from outside, but what `now()` returns is not written: the usual rule decides.
    assert_eq!(answer(&s, "receptor_com_chamada", "now().replace(microsecond=0)"), "gap:NO_CANDIDATE_IN_PROJECT");
    // With one same-named method in the project, it is dashed, never out of the project by the first name.
    assert_eq!(
        answer(&s, "receptor_com_chamada_e_candidata", "TimestampSigner().sign(\"a\")"),
        "dashed:unique:name:SINGLE_SAME_NAME_CANDIDATE Assinador.sign"
    );
    assert_eq!(answer(&s, "receptor_com_indice", "mail.outbox[1].subject.startswith(\"x\")"), "gap:NO_CANDIDATE_IN_PROJECT");
    // A receiver with attributes only is still its first name's: out of the project.
    assert_eq!(answer(&s, "receptor_com_atributo", "os.path.join(\"a\", \"b\")"), "out:import");
}

#[test]
fn a_return_types_the_receiver_only_from_a_full_link_python() {
    let s = setup();
    // RD-190. The binding call is a full link (`m = Molde()`, by the type): the return types `x`.
    assert_eq!(answer(&s, "retorno_de_linha_cheia", "x.uso()"), "full:type:type Peca.uso");
    // Bound by the name alone (`unique`) and by homonyms: no type, the usual rule (two `uso`).
    assert_eq!(answer(&s, "retorno_de_unique", "x.uso()"), "dashed:homonym:name:SAME_NAME_CANDIDATES Outra.uso | Peca.uso");
    assert_eq!(answer(&s, "retorno_de_homonimos", "x.uso()"), "dashed:homonym:name:SAME_NAME_CANDIDATES Outra.uso | Peca.uso");
}

#[test]
fn a_return_types_the_receiver_only_from_a_full_link_rust() {
    let s = setup();
    // RD-190 (the 4b's lock, RD-137, for every call): `outra::cria()` reaches the project's `cria` by the name
    // alone, `outra::cria2()` two homonyms; neither types `x`.
    assert_eq!(answer(&s, "rs_retorno_de_unique", "outra::cria"), "dashed:unique:name:SINGLE_SAME_NAME_CANDIDATE cria");
    assert_eq!(answer(&s, "rs_retorno_de_unique", "x.usa()"), "dashed:homonym:name:SAME_NAME_CANDIDATES impl Coisa::usa | impl Outra::usa");
    assert_eq!(answer(&s, "rs_retorno_de_homonimos", "y.usa()"), "dashed:homonym:name:SAME_NAME_CANDIDATES impl Coisa::usa | impl Outra::usa");
}

#[test]
fn a_type_from_outside_with_the_name_of_a_type_of_the_project_is_not_that_type_rust() {
    let s = setup();
    // RD-191: `use outra::Ponto;`. The parameter's written type and `T::f` are another crate's `Ponto`, not the
    // project's: no full link to `impl Ponto`, only the name alone.
    assert_eq!(answer(&s, "rs_tipo_de_fora", "p.mede()"), "dashed:unique:name:SINGLE_SAME_NAME_CANDIDATE impl Ponto::mede");
    assert_eq!(answer(&s, "rs_t_f_de_fora", "Ponto::new"), "dashed:unique:name:SINGLE_SAME_NAME_CANDIDATE impl Ponto::new");
}

#[test]
fn a_type_from_outside_that_no_type_of_the_project_has_still_rules_out_rust() {
    let s = setup();
    // RD-195: `Vec` is from outside and no type of the project has its name: it stays the receiver's type and
    // rules out the project's only `new` (`impl Ponto::new`). The answer does not change with the step 5d.
    assert_eq!(answer(&s, "vec_novo", "Vec::new"), "out:type");
}

#[test]
fn a_written_type_counts_only_as_the_scope_binds_it_to_the_class_python() {
    let s = setup();
    // RD-191: the scope does not bind the name to the class of `pkg/outro.py`: an import from outside
    // (`apprise.Apprise()`), a local alias (`Data = dict[..]`), a variable (`Project = apps.get_model(..)`).
    // Only the name is left: dashed, never a full link by the type.
    assert_eq!(answer(&s, "tipo_de_fora_de_mesmo_nome", "a.adiciona(1)"), "dashed:unique:name:SINGLE_SAME_NAME_CANDIDATE Apprise.adiciona");
    assert_eq!(answer(&s, "alias_local", "data.codifica()"), "dashed:unique:name:SINGLE_SAME_NAME_CANDIDATE Data.codifica");
    assert_eq!(answer(&s, "variavel", "project.grava()"), "dashed:unique:name:SINGLE_SAME_NAME_CANDIDATE Project.grava");
}
