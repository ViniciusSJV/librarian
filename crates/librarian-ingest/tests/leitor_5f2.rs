//! Step 5f2 (RD-238 to RD-240): the v12 profile reads Python with ruff_python_parser. A file with a
//! construction the old tree does not hold (a t-string; a type parameter default, with a call or
//! without) is refused whole: a `python_construct_not_supported` diagnostic with the construction and
//! the line, and a FILE_NOT_READ whose details carry that code and message. The prepare, the
//! Diagnostic and the contract do not change.
use librarian_ingest::{
    generate, generate_with_profile,
    prepare::{self, Request},
    search::Lexicon,
    Catalog, Config, EXTRACTOR_V11, EXTRACTOR_V12,
};
use serde_json::{json, Value};
use std::{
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
    /// A readable file the search finds, and the file under test.
    fn new(path: &str, text: &str) -> Self {
        let root = std::env::temp_dir().join(format!("leitor5f2-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst)));
        for (p, t) in [("pkg/__init__.py", ""), ("pkg/camera.py", "class Camera:\n    def ray_direction(self):\n        return normalize(self)\n"), (path, text)] {
            let file = root.join("project").join(p);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, t).unwrap();
        }
        Project(root)
    }

    fn edition(&self, identity: Option<&str>) -> Catalog {
        let config = Config { package_roots: vec![], project: "leitor5f2".into(), inputs: vec!["pkg".into()] };
        let edition = self.0.join(format!("edition-{}", identity.map_or("current", |_| "old")));
        match identity {
            None => generate(&self.0.join("project"), &config, &edition).unwrap(),
            Some(identity) => generate_with_profile(identity, &self.0.join("project"), &config, &edition).unwrap(),
        };
        Catalog::load(&edition).unwrap()
    }
}

fn not_read(catalog: &Catalog) -> Vec<Value> {
    let request = Request {
        question: "ray direction".into(),
        lexicon: Lexicon { groups: vec![], stop_words: vec![] },
        top: 3,
        depth: 1,
        hits: 1,
        radius: 0,
        numbered_lines: true,
        targets: None,
        reviewed_facts: vec![],
        owner_context: false,
        exclude_tests: false,
        picked: false,
        callees: false,
        gathered: false,
        headers: vec![],
        notes: vec![],
    };
    let prepared = prepare::prepare(catalog, &request).unwrap();
    let dossier: Value = serde_json::from_str(&prepared.dossier).unwrap();
    // Without any notice, the dossier has no `notices`.
    dossier["notices"].as_array().map_or(vec![], |n| n.iter().filter(|n| n["id"] == "FILE_NOT_READ").cloned().collect())
}

/// The file is refused whole in v12, with the construction and the line; v11 does not parse it.
fn refused(path: &str, text: &str, message: &str) {
    let project = Project::new(path, text);
    let catalog = project.edition(None);
    assert_eq!(catalog.manifest().extractor, EXTRACTOR_V12);
    assert_eq!(catalog.manifest().schema_version, 3);
    let source = catalog.source_by_path(path).unwrap().id.clone();
    let diagnostics: Vec<(&str, &str, &str)> = catalog.diagnostics().iter().map(|d| (d.source_id.as_str(), d.code.as_str(), d.message.as_str())).collect();
    assert_eq!(diagnostics, [(source.as_str(), "python_construct_not_supported", message)]);
    // Nothing of the file is extracted: its declarations are missing, as FILE_NOT_READ says.
    assert!(!catalog.symbols().values().any(|s| s.source_id == source));
    assert!(catalog.symbols().values().any(|s| s.name == "ray_direction"));
    let notices = not_read(&catalog);
    assert_eq!(notices.len(), 1, "{notices:#?}");
    assert_eq!(notices[0]["kind"], "gap");
    assert_eq!(notices[0]["message"], "A file could not be read; its declarations are missing.");
    assert_eq!(notices[0]["details"], json!({ "path": path, "code": "python_construct_not_supported", "message": message }));
    // The old reader does not parse it either: a syntax error, as before the step.
    let old = project.edition(Some(EXTRACTOR_V11));
    assert_eq!(old.diagnostics().iter().map(|d| d.code.as_str()).collect::<Vec<_>>(), ["python_parse_error"]);
}

#[test]
fn a_t_string_refuses_the_file() {
    refused("pkg/template.py", "def show(x):\n    return x\n\n\ny = t\"valor {show(1)}\"\n", "t-string at line 5");
}

#[test]
fn a_type_parameter_default_with_a_call_refuses_the_file() {
    refused("pkg/default_call.py", "class Box[T = make()]:\n    def get(self) -> T:\n        return self.item\n", "type parameter default at line 1");
}

/// Without the refusal, the reference to `Foo` would vanish in silence (RD-203).
#[test]
fn a_type_parameter_default_without_a_call_refuses_the_file() {
    refused("pkg/default_name.py", "class Foo:\n    pass\n\n\ndef pick[T = Foo](x: T) -> T:\n    return x\n", "type parameter default at line 5");
}

/// What the old reader did not read now enters the edition, and the edition loads again (its own
/// profile checks it on load).
#[test]
fn the_new_reader_reads_what_the_old_one_did_not() {
    let project = Project::new("pkg/order.py", "def pay():\n    try:\n        charge()\n    except ValueError, KeyError:\n        retry()\n");
    let catalog = project.edition(None);
    assert!(catalog.diagnostics().is_empty(), "{:?}", catalog.diagnostics());
    assert!(catalog.symbols().values().any(|s| s.name == "pay"));
    assert!(not_read(&catalog).is_empty());
    let old = project.edition(Some(EXTRACTOR_V11));
    assert_eq!(old.diagnostics().len(), 1);
    assert_eq!(not_read(&old)[0]["details"]["code"], "python_parse_error");
}
