//! Step 5f2 (RD-240): the profiles v1 to v11 keep the old reader. Each one generates, from the same
//! project, the same edition records as the code before the step: the hashes below were taken with
//! the commit `1bfd9d9`, before the new reader entered. The project has what the new reader reads and
//! the old one does not (`except A, B:`, a t-string, a type parameter default), and the CRLF f-string
//! the old reader places 1 byte off.
use librarian_ingest::{
    generate_with_profile, Catalog, Config, EXTRACTOR, EXTRACTOR_V10, EXTRACTOR_V11, EXTRACTOR_V12, EXTRACTOR_V2, EXTRACTOR_V3,
    EXTRACTOR_V4, EXTRACTOR_V5, EXTRACTOR_V6, EXTRACTOR_V7, EXTRACTOR_V8, EXTRACTOR_V9,
};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::PathBuf};

const FILES: &[(&str, &str)] = &[
    ("src/lib.rs", "pub struct Camera;\nimpl Camera {\n    pub fn ray(&self) -> u8 { helper(1) }\n}\nfn helper(x: u8) -> u8 { x }\n"),
    ("pkg/__init__.py", ""),
    ("pkg/camera.py", "\u{feff}import math\n\n@dataclass\nclass Camera(Base):\n    @property\n    def size(self) -> int:\n        return self.lens.size()\n\n    def ray(self, x: \"Pixel\") -> float:\n        if x:\n            return math.sqrt(x)\n        elif self:\n            return f\"{x!r:>{w(3)}}\"\n        return lambda a=f(1): g(a)\n"),
    ("pkg/crlf.py", "x = f\"\"\"a\r\nb {f(1)}\r\n\r\nc {g(2)}\r\n\"\"\"\r\n"),
    ("pkg/except758.py", "try:\n    f()\nexcept A, B:\n    g()\n"),
    ("pkg/tstring.py", "x = t\"valor {f(x)}\"\n"),
    ("pkg/default.py", "class C[T = Foo]:\n    pass\n"),
    ("pkg/broken.py", "def broken(:\n    pass\n"),
];

struct Project(PathBuf);

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Each profile's edition records: the hash of each record file, and the diagnostic count.
fn records(identity: &str, n: usize) -> (BTreeMap<String, String>, usize) {
    let catalog = edition(identity, n);
    (catalog.manifest().files.clone(), catalog.manifest().diagnostic_count)
}

fn edition(identity: &str, n: usize) -> Catalog {
    let root = std::env::temp_dir().join(format!("perfis5f2-{}-{n}", std::process::id()));
    let project = Project(root.clone());
    for (path, text) in FILES {
        let file = root.join("project").join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
    let config = Config { package_roots: vec![], project: "perfis5f2".into(), inputs: vec!["src".into(), "pkg".into()] };
    let edition = project.0.join("edition");
    generate_with_profile(identity, &project.0.join("project"), &config, &edition).unwrap();
    let catalog = Catalog::load(&edition).unwrap();
    assert_eq!(catalog.manifest().extractor, identity);
    catalog
}

/// (profile, sources.jsonl, symbols.jsonl, chunks.jsonl, diagnostics.json, diagnostics), the hashes
/// cut to 16 hex digits.
const BEFORE: &[(&str, &str, &str, &str, &str, usize)] = &[
    ("librarian-ingest/0.1.0", "776864cc81820f9b", "8732eb89fe68c64d", "ff6c2e9759850b5a", "4f53cda18c2baa0c", 0),
    ("librarian-ingest/0.2.0", "5df5d72a66cd8518", "f36574f0e8a658bc", "6afbee482065e27f", "45be0c790362fd7f", 4),
    ("librarian-ingest/0.3.0", "5df5d72a66cd8518", "f36574f0e8a658bc", "6afbee482065e27f", "45be0c790362fd7f", 4),
    ("librarian-ingest/0.4.0", "5df5d72a66cd8518", "f36574f0e8a658bc", "6afbee482065e27f", "45be0c790362fd7f", 4),
    ("librarian-ingest/0.5.0", "5df5d72a66cd8518", "6d5c7d2ed8a96469", "e715b6ff4b57eb21", "45be0c790362fd7f", 4),
    ("librarian-ingest/0.6.0", "5df5d72a66cd8518", "6d5c7d2ed8a96469", "e715b6ff4b57eb21", "45be0c790362fd7f", 4),
    ("librarian-ingest/0.7.0", "5df5d72a66cd8518", "6d5c7d2ed8a96469", "e715b6ff4b57eb21", "45be0c790362fd7f", 4),
    ("librarian-ingest/0.8.0", "5df5d72a66cd8518", "6d5c7d2ed8a96469", "e715b6ff4b57eb21", "45be0c790362fd7f", 4),
    ("librarian-ingest/0.9.0", "5df5d72a66cd8518", "6d5c7d2ed8a96469", "e715b6ff4b57eb21", "45be0c790362fd7f", 4),
    ("librarian-ingest/0.10.0", "5df5d72a66cd8518", "7e0fd53188eaba59", "e715b6ff4b57eb21", "45be0c790362fd7f", 4),
    ("librarian-ingest/0.11.0", "5df5d72a66cd8518", "7e0fd53188eaba59", "e715b6ff4b57eb21", "45be0c790362fd7f", 4),
];

#[test]
fn old_profiles_give_the_records_of_before() {
    let profiles = [
        EXTRACTOR, EXTRACTOR_V2, EXTRACTOR_V3, EXTRACTOR_V4, EXTRACTOR_V5, EXTRACTOR_V6, EXTRACTOR_V7, EXTRACTOR_V8, EXTRACTOR_V9,
        EXTRACTOR_V10, EXTRACTOR_V11,
    ];
    let now: Vec<(String, String, String, String, String, usize)> = profiles
        .iter()
        .enumerate()
        .map(|(n, identity)| {
            let (files, diagnostics) = records(identity, n);
            let short = |name: &str| files[name][..16].to_owned();
            let version = identity.split(';').next().unwrap().to_owned();
            (version, short("sources.jsonl"), short("symbols.jsonl"), short("chunks.jsonl"), short("diagnostics.json"), diagnostics)
        })
        .collect();
    let written: String = now.iter().map(|r| format!("    ({:?}, {:?}, {:?}, {:?}, {:?}, {}),\n", r.0, r.1, r.2, r.3, r.4, r.5)).collect();
    let before: Vec<(String, String, String, String, String, usize)> =
        BEFORE.iter().map(|r| (r.0.into(), r.1.into(), r.2.into(), r.3.into(), r.4.into(), r.5)).collect();
    assert_eq!(now, before, "\n{written}");
}

/// The limits each profile writes in the manifest, joined by a line break: the hash cut to 16 hex digits.
/// v1 to v11 as before the step (the constants did not change); v12 adds three (RD-245).
const LIMITS_BEFORE: &[&str] = &[
    "ef986603bb546427",
    "c5d0678e8452daa3",
    "f1a2b7f96e8b167f",
    "a78a1fb0ae17b1d7",
    "ab780aade7ef1c60",
    "64bbb5b44ba63171",
    "828df689fca095df",
    "a722094522959b8f",
    "3d89c8339ba43aac",
    "3d89c8339ba43aac",
    "3e0672860256e0ba",
];

/// The three limits of the v12 profile (RD-245), after the line on parse failures.
const V12_ADDS: [&str; 3] = [
    "Python (v12): files are read by ruff_python_parser 0.0.24; a file with a t-string or a type parameter default (with or without a call) is refused whole, as a python_construct_not_supported diagnostic.",
    "Python: an annotation written as a string is read by rustpython-parser 0.4.0; when that parser does not read it, its type is dropped without a diagnostic.",
    "Python: an annotation written as a string gives a type reference only when it is a plain name (\"Foo\"); any other string (\"Foo | None\", \"m.Foo\") gives none, without a diagnostic; the receiver type is still read as above.",
];

#[test]
fn limits_of_each_profile() {
    let profiles = [
        EXTRACTOR, EXTRACTOR_V2, EXTRACTOR_V3, EXTRACTOR_V4, EXTRACTOR_V5, EXTRACTOR_V6, EXTRACTOR_V7, EXTRACTOR_V8, EXTRACTOR_V9,
        EXTRACTOR_V10, EXTRACTOR_V11,
    ];
    let limits: Vec<Vec<String>> = profiles.iter().enumerate().map(|(n, identity)| edition(identity, 100 + n).manifest().limits.clone()).collect();
    let short = |l: &[String]| format!("{:x}", Sha256::digest(l.join("\n").as_bytes()))[..16].to_owned();
    let now: Vec<String> = limits.iter().map(|l| short(l)).collect();
    assert_eq!(now, LIMITS_BEFORE, "\n{}", now.iter().map(|h| format!("    {h:?},\n")).collect::<String>());
    // v12: the v11 texts, with the three after the line on parse failures, and nothing else.
    let v12 = edition(EXTRACTOR_V12, 200).manifest().limits.clone();
    let mut expected = limits[10].clone();
    let at = expected.iter().position(|l| l.starts_with("Parse failures preserve")).unwrap() + 1;
    expected.splice(at..at, V12_ADDS.iter().map(|l| l.to_string()));
    assert_eq!(v12, expected);
}
