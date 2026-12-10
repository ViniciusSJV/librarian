//! Step 5e, the Polar server (RD-201, RD-202, RD-209): a module of the project out of the analysed folders, known by
//! the first folder of an analysed path (R1) or by a root the person declared (R2), is a gap, not a link out; "the one
//! source that ends so" counts only for a root of the project or the `src/<module>/` layout; in Python, with the chain
//! of bases unknown, the type's link only for a method of the receiver's own class. One test per case, and the limits
//! that stay.
use librarian_ingest::{generate, graph::v2, Catalog, Config};
use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// Analysed: `app/core/` and `lib/`. Not analysed: `app/fora/` (R1: `app` is the first folder of an analysed path)
/// and `declarado/` (R2 only when declared).
const PY_USO: &str = "from app.fora.mod import ajuda
import app.fora.mod as m
from app.fora.base import Base
from declarado.util import socorro
import jwt
import pacote


def nome_simples():
    ajuda()


def receptor_modulo():
    m.faz()


class Filha(Base):
    def salva(self):
        return super().grava()


class Token(Base):
    def valido(self):
        return not self.expirou()


class Conta:
    def expirou(self):
        return False


def pacote_declarado():
    socorro()


def jwt_de_fora():
    return jwt.decode(\"x\")


def layout_src():
    return pacote.funcao()
";

/// The order_item case: the written type is the base, and `isinstance` narrows it to a subclass.
const PY_PRECO: &str = "class Preco:
    pass


class PrecoUnidade(Preco):
    def nome_da_unidade(self, n):
        return \"un\"


def rotulo(preco: Preco, n):
    if isinstance(preco, PrecoUnidade):
        return preco.nome_da_unidade(n)
    return \"\"
";

/// The known ancestor (step 5e, D2-1): the base of the project inherits from one from outside (the 17 of
/// `polar/benefit/strategies/`); the diamond, `C(A, U)` with `A(Y)` and `U` in a module of the project out of the
/// analysed folders (D2-3); and its control, the method in the direct base `A2` itself.
const PY_HERANCA: &str = "from typing import Protocol
from app.fora.u import U


class Mae(Protocol):
    def _propriedades(self):
        return 1


class Servico(Mae):
    def usa(self):
        return self._propriedades()


class Y:
    def mm(self):
        return 1


class A(Y):
    pass


class C(A, U):
    def usa_losango(self):
        return self.mm()


class A2(Y):
    def nn(self):
        return 3


class C2(A2, U):
    def usa_controle(self):
        return self.nn()
";

/// The limit of RD-209: the subclass that overrides is out of the analysed folders (`app/fora/repo.py`).
const PY_REPO: &str = "class RepoBase:
    def atualiza(self):
        return 1


def usa(repo: RepoBase):
    return repo.atualiza()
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

fn setup(package_roots: &[&str]) -> Setup {
    let root = std::env::temp_dir().join(format!("polar5e-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst)));
    let _ = fs::remove_dir_all(&root);
    for (path, text) in [
        ("app/__init__.py", ""),
        ("app/core/__init__.py", ""),
        ("app/core/uso.py", PY_USO),
        ("app/core/preco.py", PY_PRECO),
        ("app/core/repo.py", PY_REPO),
        ("app/core/heranca.py", PY_HERANCA),
        // A module of the project with the name of a package from outside (`import jwt`, RD-202).
        ("app/core/jwt.py", "def decode(t):\n    return t\n"),
        // The `src/<module>/` layout stays of the project.
        ("lib/src/pacote/__init__.py", "def funcao():\n    return 1\n"),
        // The SDK's case: a subpackage named as a package from outside, which it imports (RD-202).
        ("lib/src/sdk/__init__.py", ""),
        ("lib/src/sdk/integrations/__init__.py", ""),
        ("lib/src/sdk/integrations/fastapi/__init__.py", "import fastapi\n\n\ndef rota():\n    return fastapi.APIRouter()\n"),
        // Out of the analysed folders: on disk, never read.
        ("app/fora/__init__.py", ""),
        ("app/fora/mod.py", "def ajuda():\n    return None\n\n\ndef faz():\n    return None\n"),
        ("app/fora/base.py", "class Base:\n    def grava(self):\n        return 1\n\n    def expirou(self):\n        return True\n"),
        ("app/fora/u.py", "from app.core.heranca import Y\n\n\nclass U(Y):\n    def mm(self):\n        return 2\n"),
        ("app/fora/repo.py", "from app.core.repo import RepoBase\n\n\nclass RepoX(RepoBase):\n    def atualiza(self):\n        return 2\n"),
        ("declarado/__init__.py", ""),
        ("declarado/util.py", "def socorro():\n    return None\n"),
    ] {
        let file = root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    let project = Project(root);
    let path = project.0.join("edition");
    let config = Config {
        project: "polar5e".into(),
        inputs: vec!["app/core".into(), "lib".into()],
        package_roots: package_roots.iter().map(|r| r.to_string()).collect(),
    };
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

/// What `/api/calls` answers for a call of `caller`, by its text, in one line: `out:<basis>`, `gap:<reason>`
/// (with `[<module_not_analysed>]` when the gap's notice names one), or `<certainty>:<resolution>:<basis>[:<reason>]`
/// with the targets.
fn answer(s: &Setup, caller: &str, text: &str) -> String {
    let calls = s.graph.calls_from(&symbol(&s.graph, caller), 1, 50, &s.syntax, &BTreeMap::new()).unwrap();
    let mut found: Vec<String> = vec![];
    found.extend(calls.out_of_project.iter().filter(|o| o.text == text).map(|o| format!("out:{}", o.basis)));
    for u in calls.unresolved.iter().filter(|u| u.text == text) {
        let module = calls
            .notices
            .iter()
            .filter(|n| n["details"]["occurrence"] == u.occurrence.as_str() && n["id"] == u.reason.as_str())
            .filter_map(|n| n["details"]["module_not_analysed"].as_str())
            .map(|m| format!("[{m}]"))
            .collect::<String>();
        found.push(format!("gap:{}{module}", u.reason));
    }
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
fn r1_a_module_under_the_first_folder_of_an_analysed_path_is_a_gap_with_the_module() {
    let s = setup(&[]);
    // The plain name, the module receiver and the base of a class with `super()`: none goes out of the project.
    assert_eq!(answer(&s, "nome_simples", "ajuda"), "gap:NO_CANDIDATE_IN_PROJECT[app.fora.mod]");
    assert_eq!(answer(&s, "receptor_modulo", "m.faz()"), "gap:NO_CANDIDATE_IN_PROJECT[app.fora.mod]");
    // The base is of the project and unknown: the chain says nothing, and no `grava` is in the analysed folders.
    assert_eq!(answer(&s, "Filha.salva", "super().grava()"), "gap:NO_CANDIDATE_IN_PROJECT");
}

#[test]
fn r2_a_declared_root_with_no_analysed_folder_is_a_gap_and_without_it_the_limit_of_rd_188_stays() {
    // Without the declaration, `declarado` is the first folder of no analysed path: "from outside", as in the 5d
    // (`certeza_5d.rs`, the limit of RD-188). A full link out of the project, a false one.
    assert_eq!(answer(&setup(&[]), "pacote_declarado", "socorro"), "out:import");
    // Declared, it is of the project.
    assert_eq!(answer(&setup(&["declarado"]), "pacote_declarado", "socorro"), "gap:NO_CANDIDATE_IN_PROJECT[declarado.util]");
}

#[test]
fn rd_202_the_one_source_that_ends_so_only_for_a_root_of_the_project_or_the_src_layout() {
    let s = setup(&[]);
    // `import jwt` no longer finds `app/core/jwt.py`: `jwt` is no root of the project.
    assert_eq!(answer(&s, "jwt_de_fora", "jwt.decode(\"x\")"), "out:import");
    // `lib/src/pacote/` is the `src/<module>/` layout: of the project.
    assert_eq!(answer(&s, "layout_src", "pacote.funcao()"), "full:import:import funcao");
    // The SDK's `import fastapi` does not find its own `integrations/fastapi/`: `fastapi` is not right after `src/`.
    assert_eq!(answer(&s, "rota", "fastapi.APIRouter()"), "out:import");
}

#[test]
fn python_with_the_chain_unknown_the_type_s_link_only_for_a_method_of_the_receiver_s_class() {
    let s = setup(&[]);
    // The oauth2_token case (`polar/models/oauth2_token.py:84`): `Token`'s base is out of the analysed folders, so
    // the chain says nothing, and the one `expirou` analysed is another class's. Dashed by the name, not full.
    assert_eq!(answer(&s, "Token.valido", "self.expirou()"), "dashed:unique:name:SINGLE_SAME_NAME_CANDIDATE Conta.expirou");
}

#[test]
fn python_a_subclass_narrowed_by_isinstance_stays_full_by_the_chain() {
    let s = setup(&[]);
    // The order_item case (`polar/models/order_item.py:84`): the written type is `Preco`, the chain leaves only the
    // subclass's method. The type's full link stays.
    assert_eq!(answer(&s, "rotulo", "preco.nome_da_unidade(n)"), "full:type:type PrecoUnidade.nome_da_unidade");
}

#[test]
fn python_with_the_chain_unknown_a_known_ancestor_before_a_base_from_outside_stays_full() {
    let s = setup(&[]);
    // The 17 of `polar/benefit/strategies/*/service.py`: `Mae` is of the project and analysed, and inherits from
    // `typing.Protocol`, from outside. The chain says nothing, and the target is of the receiver's mother, which the
    // linearization reaches before the base from outside: full.
    assert_eq!(answer(&s, "Servico.usa", "self._propriedades()"), "full:type:type Mae._propriedades");
}

#[test]
fn python_with_an_unknown_base_in_the_linearization_a_known_ancestor_stays_dashed() {
    let s = setup(&[]);
    // The diamond: `C(A, U)`, `A(Y)`, `U` in `app/fora/u.py` (R1: of the project, not analysed). `U` may be a `Y`
    // that overrides `mm` (here it is), and in Python's order it comes before `Y`: dashed by the name. Neither the
    // chain (D2-3: `Y` is no direct base of `C`) nor the known ancestor (D2-1: an unknown base in the linearization)
    // confirms it.
    assert_eq!(answer(&s, "C.usa_losango", "self.mm()"), "dashed:unique:name:SINGLE_SAME_NAME_CANDIDATE Y.mm");
}

#[test]
fn python_a_method_of_a_direct_base_declared_before_the_unknown_one_stays_full() {
    let s = setup(&[]);
    // The control of the diamond: `C2(A2, U)` with the method in `A2` itself. By C3, `A2` stays ahead of `U`: full.
    assert_eq!(answer(&s, "C2.usa_controle", "self.nn()"), "full:type:type A2.nn");
}

#[test]
fn limit_rd_209_dispatch_in_a_partial_analysis_one_implementation_means_one_in_the_analysed_folders() {
    let s = setup(&[]);
    // The limit, shown and not fixed: `RepoX.atualiza` overrides it in `app/fora/repo.py`, out of the analysed
    // folders. The rule sees one implementation, and the link is full. R1 and R2 know a module is of the project,
    // not which classes are in it.
    assert_eq!(answer(&s, "usa", "repo.atualiza()"), "full:type:type RepoBase.atualiza");
}
