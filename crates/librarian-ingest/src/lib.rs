//! Immutable file-backed source editions. Hashes check consistency, not authenticity.
pub mod cli;
pub mod envelope;
pub mod evidence;
pub mod inventory;
mod extractors;
pub mod graph;
pub mod identity;
pub mod owner;
pub mod prepare;
pub mod resolve;
pub mod search;

use extractors::Registry;
use librarian_core::catalog::{Id, Notice};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Component, Path, PathBuf},
};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
/// Edition format of the profiles v1 to v9; the v10 profile writes 2 (step 3, RD-112) and the v11
/// profile 3 (step 4, RD-131).
pub const SCHEMA_VERSION: u32 = 1;
/// Frozen v1 profile (Rust only); still read and reproducible with `generate_with_profile`.
pub const EXTRACTOR: &str = "librarian-ingest/0.1.0;syn/3.0.5;rust-structural-v1";
/// Rust (same adapter as v1) and Python; still read and reproducible with `generate_with_profile`.
pub const EXTRACTOR_V2: &str =
    "librarian-ingest/0.2.0;syn/3.0.5;rustpython-parser/0.4.0;rust-structural-v1;python-structural-v1";
/// G6: fields as symbols, attribute accesses, and calls and bases as name candidates.
pub const EXTRACTOR_V3: &str =
    "librarian-ingest/0.3.0;syn/3.0.5;rustpython-parser/0.4.0;rust-structural-v2;python-structural-v2";
/// G6d: v3 plus, in Rust, struct literals, field writes and impl self types. The Python adapter
/// is the v3 one.
pub const EXTRACTOR_V4: &str =
    "librarian-ingest/0.4.0;syn/3.0.5;rustpython-parser/0.4.0;rust-structural-v3;python-structural-v2";
/// v4 plus names used as values, module variables, variants, patterns and loops.
pub const EXTRACTOR_V5: &str =
    "librarian-ingest/0.5.0;syn/3.0.5;rustpython-parser/0.4.0;rust-structural-v4;python-structural-v3";
/// v5 plus, in Python, parameters, membership tests and names bound to a list.
pub const EXTRACTOR_V6: &str =
    "librarian-ingest/0.6.0;syn/3.0.5;rustpython-parser/0.4.0;rust-structural-v4;python-structural-v4";
/// v6 plus, in Rust, closures of iterator chains as loops and the written type of a method
/// call's receiver.
pub const EXTRACTOR_V7: &str =
    "librarian-ingest/0.7.0;syn/3.0.5;rustpython-parser/0.4.0;rust-structural-v5;python-structural-v4";
/// v7 plus, in Rust, the written type of the base of a field access or write.
pub const EXTRACTOR_V8: &str =
    "librarian-ingest/0.8.0;syn/3.0.5;rustpython-parser/0.4.0;rust-structural-v6;python-structural-v4";
/// Step 2.3a: v8 plus the rule that gave each receiver_type (`type_rule`), in
/// Rust and Python; Python records receiver_type and a class as a candidate of a method call.
pub const EXTRACTOR_V9: &str =
    "librarian-ingest/0.9.0;syn/3.0.5;rustpython-parser/0.4.0;rust-structural-v7;python-structural-v5";
/// Step 3: v9 plus the identity of each symbol and occurrence (RD-106 to RD-114). Its editions
/// are schema version 2.
pub const EXTRACTOR_V10: &str =
    "librarian-ingest/0.10.0;syn/3.0.5;rustpython-parser/0.4.0;rust-structural-v8;python-structural-v6";
/// Step 4: v10 plus the test mark by place, with the criterion that marked each symbol (RD-16,
/// RD-131), and a Python module symbol owning what no declaration holds (RD-126). Its editions are
/// schema version 3.
pub const EXTRACTOR_V11: &str =
    "librarian-ingest/0.11.0;syn/3.0.5;rustpython-parser/0.4.0;rust-structural-v9;python-structural-v7";
/// Current profile (step 5f2, RD-238 to RD-240): v11 with Python files read by ruff_python_parser and
/// written as the old tree; an annotation written as text is still read by rustpython-parser, so the
/// name cites both readers. A file with a t-string or a type parameter default is refused, with a
/// diagnostic. Rust is as in v11. Its editions are schema version 3.
pub const EXTRACTOR_V12: &str = "librarian-ingest/0.12.0;syn/3.0.5;ruff_python_parser/0.0.24;rustpython-parser/0.4.0;rust-structural-v9;python-structural-v8";
const RECORDS: [&str; 4] = [
    "sources.jsonl",
    "symbols.jsonl",
    "chunks.jsonl",
    "diagnostics.json",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub project: String,
    /// Relative directories or files. Directories contribute .rs files recursively.
    pub inputs: Vec<String>,
    /// Step 5e (RD-201, R2): the roots of the project's packages the person declared (`polar_currency`): a
    /// module under one of them, with no file in the analysed folders, is of the project, not from outside.
    /// Absent when empty, so an edition without it keeps its bytes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub package_roots: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema_version: u32,
    pub extractor: String,
    pub config: Config,
    pub git: GitMetadata,
    /// Hash of each record file; snapshots are addressed by their content hash.
    pub files: BTreeMap<String, String>,
    pub source_count: usize,
    pub symbol_count: usize,
    pub diagnostic_count: usize,
    pub limits: Vec<String>,
}

/// Best-effort metadata observed before source reads, not proof of source membership.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct GitMetadata {
    pub head: Option<String>,
    pub dirty: Option<bool>,
}

fn git_metadata(root: &Path) -> GitMetadata {
    let output = |args: &[&str]| {
        std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok())
    };
    GitMetadata {
        head: output(&["rev-parse", "HEAD"]).map(|s| s.trim().to_owned()),
        dirty: output(&["status", "--porcelain", "--untracked-files=normal"])
            .map(|s| !s.trim().is_empty()),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub id: String,
    pub path: String,
    pub sha256: String,
    pub byte_len: usize,
    pub language: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Symbol {
    pub id: String,
    pub source_id: String,
    pub name: String,
    /// File-local syntactic scope, not a resolved path.
    pub qualified_name: String,
    pub kind: String,
    pub is_test: bool,
    pub chunk_id: String,
    /// Step 3 (profile v10): the SCIP descriptors of the symbol's identity, without
    /// `librarian <language> <project> .` (RD-47, RD-111). Absent before v10.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<String>,
    /// Step 3: the identity depends on the order of declarations with the same descriptors and
    /// no role (RD-49). Absent when false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub order_dependent: bool,
    /// Step 4 (profile v11; RD-16, RD-131): what marked the symbol as test code: `name`,
    /// `attribute`, `folder` or `file`. Absent for other symbols and before v11.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub test_criterion: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Chunk {
    pub id: String,
    pub source_id: String,
    /// Zero-based byte range, exclusive end; lines are one-based and inclusive.
    pub start_byte: usize,
    pub end_byte: usize,
    pub start_line: usize,
    pub end_line: usize,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Diagnostic {
    pub source_id: String,
    pub code: String,
    pub message: String,
}

/// Verified records and indexes. Constructed only by `Catalog::load`.
pub struct Catalog {
    manifest: Manifest,
    registry: &'static Registry,
    sources: BTreeMap<String, Source>,
    paths: BTreeMap<String, String>,
    symbols: BTreeMap<String, Symbol>,
    names: BTreeMap<String, Vec<String>>,
    chunks: BTreeMap<String, Chunk>,
    /// Shared with the file facts that "what does it call?" reads (step 2.2).
    snapshots: std::sync::Arc<BTreeMap<String, Vec<u8>>>,
    diagnostics: Vec<Diagnostic>,
}

pub fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub(crate) fn line_at(bytes: &[u8], offset: usize) -> usize {
    1 + bytes[..offset].iter().filter(|b| **b == b'\n').count()
}

fn relative(path: &str) -> Result<PathBuf> {
    // Use one portable spelling on disk. Refuse Windows drive/ADS syntax even on Unix.
    if path.is_empty()
        || path.contains(['\\', ':'])
        || path
            .split('/')
            .any(|s| s.is_empty() || s == "." || s == "..")
    {
        return Err(Notice::new(Id::InvalidRequest).with("check", "non_canonical_path").with("path", path).into());
    }
    let p = Path::new(path);
    if p.components().any(|c| !matches!(c, Component::Normal(_))) {
        return Err(Notice::new(Id::InvalidRequest).with("check", "unsafe_path").with("path", path).into());
    }
    Ok(p.to_owned())
}

fn checked_path(root: &Path, path: &str) -> Result<PathBuf> {
    let rel = relative(path)?;
    let mut full = root.to_owned();
    for c in rel.components() {
        full.push(c);
        if fs::symlink_metadata(&full)?.file_type().is_symlink() {
            return Err(Notice::new(Id::InvalidRequest).with("check", "symbolic_link").with("path", full.display().to_string()).into());
        }
    }
    if !full.canonicalize()?.starts_with(root) {
        return Err(Notice::new(Id::InvalidRequest).with("check", "path_escapes_root").into());
    }
    Ok(full)
}

fn config_check(config: &Config) -> Result<()> {
    if config.project.trim().is_empty() || config.inputs.is_empty() {
        return Err(Notice::new(Id::InvalidRequest).with("check", "project_and_inputs_required").into());
    }
    for input in &config.inputs {
        relative(input)?;
    }
    Ok(())
}

fn walk(
    registry: &Registry,
    root: &Path,
    rel: &str,
    explicit: bool,
    found: &mut BTreeSet<String>,
) -> Result<()> {
    let full = checked_path(root, rel)?;
    let meta = fs::metadata(&full)?;
    if meta.is_dir() {
        let name = rel.rsplit('/').next().unwrap_or(rel);
        if !explicit && registry.skipped_dirs.contains(&name) {
            return Ok(());
        }
        let mut children = Vec::new();
        for entry in fs::read_dir(full)? {
            let entry = entry?;
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| Notice::new(Id::InvalidRequest).with("check", "non_utf8_path"))?;
            children.push(format!("{rel}/{name}"));
        }
        children.sort();
        for child in children {
            walk(registry, root, &child, false, found)?;
        }
    } else if meta.is_file() {
        if explicit || registry.discovers(rel) {
            found.insert(rel.into());
        }
    } else {
        return Err(Notice::new(Id::InvalidRequest).with("check", "not_a_regular_file").with("path", rel).into());
    }
    Ok(())
}

fn discover(registry: &Registry, root: &Path, config: &Config) -> Result<Vec<String>> {
    config_check(config)?;
    let mut paths = BTreeSet::new();
    for input in &config.inputs {
        walk(registry, root, input, true, &mut paths)?;
    }
    if paths.is_empty() {
        return Err(Notice::new(Id::InvalidRequest).with("check", "no_source_files").into());
    }
    Ok(paths.into_iter().collect())
}

fn source(registry: &Registry, path: String, bytes: &[u8]) -> Source {
    let digest = hash(bytes);
    let language = registry.language(&path);
    Source {
        id: format!("src:{}:{}", hash(path.as_bytes()), digest),
        sha256: digest,
        byte_len: bytes.len(),
        language: language.into(),
        path,
    }
}

fn jsonl<T: Serialize>(items: &[T]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    for item in items {
        serde_json::to_writer(&mut out, item)?;
        out.push(b'\n');
    }
    Ok(out)
}

fn read_jsonl<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    std::str::from_utf8(bytes)?
        .lines()
        .map(|line| serde_json::from_str(line).map_err(Into::into))
        .collect()
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

/// Reads each source once, derives records from those bytes and writes a new edition.
/// manifest.json is published last. I/O errors can leave an incomplete directory.
pub fn generate(root: &Path, config: &Config, destination: &Path) -> Result<Manifest> {
    generate_with(Registry::current(), root, config, destination)
}

/// Top-level entries for a whole-folder edition: directories the current profile traverses
/// and files it extracts. Hidden and skipped directories are left out.
pub fn suggested_inputs(root: &Path) -> Result<Vec<String>> {
    let registry = Registry::current();
    let mut inputs = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else { continue };
        let kind = entry.file_type()?;
        let keep = if kind.is_dir() {
            !name.starts_with('.') && !registry.skipped_dirs.contains(&name.as_str())
        } else {
            kind.is_file() && registry.discovers(&name)
        };
        if keep {
            inputs.push(name);
        }
    }
    inputs.sort();
    Ok(inputs)
}

/// `generate` with an earlier recorded profile, e.g. to reproduce frozen v1 editions.
pub fn generate_with_profile(
    identity: &str,
    root: &Path,
    config: &Config,
    destination: &Path,
) -> Result<Manifest> {
    let registry =
        Registry::for_identity(identity).ok_or_else(|| Notice::new(Id::EditionProfileUnknown).with("profile", identity))?;
    generate_with(registry, root, config, destination)
}

fn generate_with(
    registry: &'static Registry,
    root: &Path,
    config: &Config,
    destination: &Path,
) -> Result<Manifest> {
    let root = root.canonicalize()?;
    let paths = discover(registry, &root, config)?;
    let git = git_metadata(&root);
    let mut sources = Vec::new();
    let mut symbols = Vec::new();
    let mut chunks = Vec::new();
    let mut diagnostics = Vec::new();
    let mut snapshots = BTreeMap::new();
    for path in paths {
        let bytes = fs::read(checked_path(&root, &path)?)?;
        let source = source(registry, path, &bytes);
        if let Some(extractor) = registry.extractor(&source.language) {
            let mut found = extractor.extract(&source, &bytes);
            symbols.append(&mut found.symbols);
            chunks.append(&mut found.chunks);
            diagnostics.append(&mut found.diagnostics);
        }
        snapshots.insert(source.sha256.clone(), bytes);
        sources.push(source);
    }
    let records = [
        jsonl(&sources)?,
        jsonl(&symbols)?,
        jsonl(&chunks)?,
        serde_json::to_vec_pretty(&diagnostics)?,
    ];
    let manifest = Manifest {
        schema_version: registry.schema_version(),
        extractor: registry.identity.into(),
        config: config.clone(),
        git,
        files: RECORDS
            .iter()
            .zip(&records)
            .map(|(name, bytes)| (name.to_string(), hash(bytes)))
            .collect(),
        source_count: sources.len(),
        symbol_count: symbols.len(),
        diagnostic_count: diagnostics.len(),
        limits: registry.limits(),
    };
    // Destination must not be inside a recursively selected source directory.
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let target = parent.canonicalize()?.join(
        destination
            .file_name()
            .ok_or(Notice::new(Id::InvalidRequest).with("check", "destination_without_name"))?,
    );
    for input in &config.inputs {
        let input = checked_path(&root, input)?;
        if input.is_dir() && target.starts_with(input) {
            return Err(Notice::new(Id::InvalidRequest).with("check", "destination_overlaps_inputs").into());
        }
    }
    fs::create_dir(&target)?;
    fs::create_dir(target.join("snapshots"))?;
    for (digest, bytes) in snapshots {
        write_new(&target.join("snapshots").join(digest), &bytes)?;
    }
    for (name, bytes) in RECORDS.iter().zip(records) {
        write_new(&target.join(name), &bytes)?;
    }
    write_new(
        &target.join("manifest.json"),
        &serde_json::to_vec_pretty(&manifest)?,
    )?;
    Ok(manifest)
}

impl Catalog {
    /// Checks metadata hashes, snapshots and extraction against the recorded parser version.
    /// Does not need the original project. Refuses unknown schemas/extractors.
    pub fn load(edition: &Path) -> Result<Self> {
        let root = edition.canonicalize()?;
        let manifest: Manifest =
            serde_json::from_slice(&fs::read(checked_path(&root, "manifest.json")?)?)?;
        config_check(&manifest.config)?;
        // The edition's own profile verifies it; a newer extractor is never tried instead.
        let registry = Registry::for_identity(&manifest.extractor)
            .filter(|r| manifest.schema_version == r.schema_version() && manifest.limits == r.limits())
            .ok_or(Notice::new(Id::EditionIntegrityFailed).with("check", "schema_extractor_or_limits"))?;
        if manifest
            .files
            .keys()
            .map(String::as_str)
            .collect::<BTreeSet<_>>()
            != RECORDS.into_iter().collect()
        {
            return Err(Notice::new(Id::EditionIntegrityFailed).with("check", "unexpected_record_files").into());
        }
        let mut records = BTreeMap::new();
        for (name, expected) in &manifest.files {
            let bytes = fs::read(checked_path(&root, name)?)?;
            if hash(&bytes) != *expected {
                return Err(Notice::new(Id::EditionIntegrityFailed).with("check", "record_hash").with("record", name.as_str()).into());
            }
            records.insert(name.clone(), bytes);
        }
        let sources: Vec<Source> = read_jsonl(&records["sources.jsonl"])?;
        let symbols: Vec<Symbol> = read_jsonl(&records["symbols.jsonl"])?;
        let chunks: Vec<Chunk> = read_jsonl(&records["chunks.jsonl"])?;
        let diagnostics: Vec<Diagnostic> = serde_json::from_slice(&records["diagnostics.json"])?;
        if sources.is_empty()
            || sources.len() != manifest.source_count
            || symbols.len() != manifest.symbol_count
            || diagnostics.len() != manifest.diagnostic_count
        {
            return Err(Notice::new(Id::EditionIntegrityFailed).with("check", "record_counts").into());
        }
        let mut snapshots = BTreeMap::new();
        let mut expected_symbols = Vec::new();
        let mut expected_chunks = Vec::new();
        let mut expected_diagnostics = Vec::new();
        let mut paths = BTreeMap::new();
        let mut source_map = BTreeMap::new();
        for s in sources {
            relative(&s.path)?;
            if s.sha256.len() != 64
                || !s
                    .sha256
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                return Err(Notice::new(Id::EditionIntegrityFailed).with("check", "snapshot_hash").into());
            }
            let bytes = fs::read(checked_path(&root, &format!("snapshots/{}", s.sha256))?)?;
            if source(registry, s.path.clone(), &bytes) != s {
                return Err(Notice::new(Id::EditionIntegrityFailed).with("check", "snapshot_source").with("path", s.path.as_str()).into());
            }
            if paths.insert(s.path.clone(), s.id.clone()).is_some() {
                return Err(Notice::new(Id::EditionIntegrityFailed).with("check", "duplicate_source_path").into());
            }
            if let Some(extractor) = registry.extractor(&s.language) {
                let mut found = extractor.extract(&s, &bytes);
                expected_symbols.append(&mut found.symbols);
                expected_chunks.append(&mut found.chunks);
                expected_diagnostics.append(&mut found.diagnostics);
            }
            snapshots.insert(s.id.clone(), bytes);
            if source_map.insert(s.id.clone(), s).is_some() {
                return Err(Notice::new(Id::EditionIntegrityFailed).with("check", "duplicate_source_id").into());
            }
        }
        if symbols != expected_symbols
            || chunks != expected_chunks
            || diagnostics != expected_diagnostics
        {
            return Err(Notice::new(Id::EditionIntegrityFailed).with("check", "extraction_records").into());
        }
        let mut names: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut symbol_map = BTreeMap::new();
        for s in symbols {
            names.entry(s.name.clone()).or_default().push(s.id.clone());
            if symbol_map.insert(s.id.clone(), s).is_some() {
                return Err(Notice::new(Id::EditionIntegrityFailed).with("check", "duplicate_symbol_id").into());
            }
        }
        let mut chunk_map = BTreeMap::new();
        for c in chunks {
            if chunk_map.insert(c.id.clone(), c).is_some() {
                return Err(Notice::new(Id::EditionIntegrityFailed).with("check", "duplicate_chunk_id").into());
            }
        }
        Ok(Self {
            manifest,
            registry,
            sources: source_map,
            paths,
            symbols: symbol_map,
            names,
            chunks: chunk_map,
            snapshots: std::sync::Arc::new(snapshots),
            diagnostics,
        })
    }

    pub fn manifest(&self) -> &Manifest {
        &self.manifest
    }
    /// Whether this edition's profile records what a chain step needs for an owner context (G6d).
    pub fn owner_context(&self) -> bool {
        self.registry.owner_context
    }
    /// What "what does it call?" needs from this edition's profile, for each language present:
    /// the occurrence kinds that are calls and, where the profile records owner syntax, the
    /// receiver of a method's own calls.
    pub fn call_syntax(&self) -> graph::v2::CallSyntax {
        let mut syntax = graph::v2::CallSyntax { package_roots: self.manifest.config.package_roots.clone(), ..Default::default() };
        for source in self.sources.values() {
            let Some(extractor) = self.registry.extractor(&source.language) else { continue };
            let receiver = self.registry.owner_syntax(&source.language).map(|o| o.receiver);
            syntax.languages.insert(source.language.clone(), (extractor.call_kinds().to_vec(), receiver));
        }
        // Step 2.2: a file's imports, local bindings and receivers' written types, read from its
        // preserved bytes by its language's extractor when the rule needs them.
        let files: BTreeMap<String, (String, &'static dyn extractors::Extractor)> = self
            .sources
            .values()
            .filter_map(|s| Some((s.path.clone(), (s.id.clone(), self.registry.extractor(&s.language)?))))
            .collect();
        let snapshots = self.snapshots.clone();
        syntax.facts = Some(resolve::FileFacts(std::sync::Arc::new(move |path: &str| {
            let (id, extractor) = files.get(path)?;
            Some(extractor.call_facts(snapshots.get(id)?))
        })));
        syntax
    }
    pub fn sources(&self) -> &BTreeMap<String, Source> {
        &self.sources
    }
    pub fn symbols(&self) -> &BTreeMap<String, Symbol> {
        &self.symbols
    }
    pub fn chunks(&self) -> &BTreeMap<String, Chunk> {
        &self.chunks
    }
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
    pub fn source_by_path(&self, path: &str) -> Option<&Source> {
        self.sources.get(self.paths.get(path)?)
    }
    pub fn symbols_named(&self, name: &str) -> Vec<&Symbol> {
        self.names
            .get(name)
            .into_iter()
            .flatten()
            .filter_map(|id| self.symbols.get(id))
            .collect()
    }
    pub fn chunk(&self, id: &str) -> Option<&Chunk> {
        self.chunks.get(id)
    }
    /// The preserved bytes of a whole source, by its path.
    pub fn source_bytes(&self, path: &str) -> Option<&[u8]> {
        let source = self.source_by_path(path)?;
        self.snapshots.get(&source.id).map(Vec::as_slice)
    }
    pub fn excerpt(&self, chunk_id: &str) -> Option<&[u8]> {
        let c = self.chunks.get(chunk_id)?;
        self.snapshots
            .get(&c.source_id)?
            .get(c.start_byte..c.end_byte)
    }

    /// Optional comparison with the current project. Historical records are never rewritten.
    pub fn compare_current(&self, root: &Path) -> Result<Vec<Change>> {
        let root = root.canonicalize()?;
        let mut changes = Vec::new();
        for source in self.sources.values() {
            match checked_path(&root, &source.path).and_then(|p| Ok(fs::read(p)?)) {
                Ok(bytes) if hash(&bytes) == source.sha256 => {}
                Ok(_) => changes.push(Change {
                    path: source.path.clone(),
                    status: "changed".into(),
                }),
                Err(e) => changes.push(Change {
                    path: source.path.clone(),
                    status: format!("unavailable: {e}"),
                }),
            }
        }
        // Discovery errors are returned, not silently treated as an unchanged project.
        // The edition's own discovery policy applies, so newer languages are not reported as added.
        for path in discover(self.registry, &root, &self.manifest.config)? {
            if !self.paths.contains_key(&path) {
                changes.push(Change {
                    path,
                    status: "added".into(),
                });
            }
        }
        changes.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(changes)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Change {
    pub path: String,
    pub status: String,
}
