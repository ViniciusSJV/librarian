//! The making of a package: `build` takes everything a question's package says, as its keeper read
//! it, and gives the package's bytes or the stable code of what failed. Nothing half made comes out,
//! and nothing is read here: a file the keeper could not read is handed over as unreadable, and the
//! code it gives is the one the package would have given had it read the file itself.
use librarian_ingest::{
    envelope,
    evidence::{
        self, BoundArtifacts, ClaimsEvidence, Composition, CompositionInput, DeclaredBy, EditionIdentity, EvidencePackage, FactRecord, Form,
        Normalization, OriginKind, PackageFormat, PackageKind, ProvenanceInput, QuestionInput, Representation, RetryRule, Route, RulesVersion,
        SelectionRecord, SelectionRecordFormat, SelectionReference, ServerAddition, ServerDeclared, Sha256Hex, SnapshotInput, SuffixInput, Versions,
    },
    hash, Catalog,
};
use serde_json::Value;

/// The files prepared for a question, as their keeper read them; None is a file that could not be
/// read. They are bound to the package by their hashes.
#[derive(Debug, Clone, Copy)]
pub struct Prepared<'a> {
    /// The preparation's request, as `prepare` wrote it.
    pub request: Option<&'a [u8]>,
    /// The search report: names the catalog.
    pub search: Option<&'a [u8]>,
    pub dossier: Option<&'a [u8]>,
    /// The query of the bundle, the graph's: what the fichas were composed from.
    pub bundle_query: Option<&'a [u8]>,
}

/// The files of a claims question, as their keeper read them.
#[derive(Debug, Clone, Copy)]
pub struct ClaimsFiles<'a> {
    pub context: Option<&'a [u8]>,
    pub query: Option<&'a [u8]>,
}

/// The prior criteria of a question: none, their bytes, or there and not readable.
#[derive(Debug, Clone, Copy)]
pub enum Criteria<'a> {
    Absent,
    Present(&'a [u8]),
    Unreadable,
}

impl<'a> Criteria<'a> {
    /// The bytes, when there are some to read.
    pub fn bytes(&self) -> Option<&'a [u8]> {
        match self {
            Criteria::Present(bytes) => Some(bytes),
            Criteria::Absent | Criteria::Unreadable => None,
        }
    }
}

/// Where the evidence of a question came from, as its keeper recorded it.
#[derive(Debug, Clone)]
pub struct Origin {
    pub route: Route,
    /// The finding a gathered question came from, when it names one this contract knows.
    pub kind: Option<OriginKind>,
    /// What a lacuna round added, as the question records it; Err when the record cannot be read.
    pub additions: Result<Vec<ServerAddition>, ()>,
}

impl Origin {
    /// A question searched, with nothing gathered.
    pub fn search() -> Self {
        Self { route: Route::Search, kind: None, additions: Ok(vec![]) }
    }
}

/// What a server retry added to a client's question, with the rule that added it.
#[derive(Debug, Clone)]
pub struct Suffix {
    pub text: String,
    pub rule: RetryRule,
    pub attempt: usize,
}

/// The question as asked: the client's text and what the server added to it, in order.
#[derive(Debug, Clone, Copy)]
pub struct Asked<'a> {
    pub original: &'a str,
    pub suffixes: &'a [SuffixInput<'a>],
}

/// Everything a package is made from.
pub struct BuildInput<'a> {
    /// The edition the question was prepared over; its snapshots are the sources of the units.
    pub catalog: &'a Catalog,
    /// What the preparation composed: fichas, reviewed facts and radius.
    pub composition: &'a Composition,
    pub asked: Asked<'a>,
    pub origin: &'a Origin,
    pub prepared: Prepared<'a>,
    /// The claims files: the query among them is the one sent (the only form since step 5a).
    pub claims: ClaimsFiles<'a>,
    pub criteria: Criteria<'a>,
    /// Each reviewed fact's line in the acervo, in its exact bytes; Err when the acervo cannot be read.
    pub fact_lines: Result<&'a [(String, Vec<u8>)], ()>,
    /// The selection accepted at the entry, by the hash of its record.
    pub selection: Option<(&'a Sha256Hex, &'a SelectionRecord)>,
}

/// An edition's identity, as a prepared bundle's `origin.json` names it.
pub fn edition_origin(catalog: &Catalog) -> librarian_ingest::Result<String> {
    Ok(format!("edition:{}", hash(&serde_json::to_vec(catalog.manifest())?)))
}

/// The bytes of a question's package, or the stable code of what failed.
pub fn build(input: &BuildInput) -> Result<Vec<u8>, &'static str> {
    let catalog = input.catalog;
    // What a lacuna round added: those fichas are the server's.
    let additions = input.origin.additions.clone().map_err(|_| "SERVER_ADDITIONS_UNREADABLE")?;
    let mut composition = input.composition.clone();
    for seed in &mut composition.fichas {
        if seed.symbol_id.as_ref().is_some_and(|id| additions.iter().any(|a| a.symbol_id == *id)) {
            seed.declared_by = DeclaredBy::ServerGap;
        }
    }
    let composition = &composition;
    fn read(bytes: Option<&[u8]>) -> Result<&[u8], &'static str> {
        bytes.ok_or("ARTIFACT_UNREADABLE")
    }
    let request_bytes = read(input.prepared.request)?;
    let search = read(input.prepared.search)?;
    let dossier = read(input.prepared.dossier)?;
    let bundle_query = std::str::from_utf8(read(input.prepared.bundle_query)?).map_err(|_| "ARTIFACT_UNREADABLE")?;
    let context_bytes = read(input.claims.context)?;
    let query_json = std::str::from_utf8(read(input.claims.query)?).map_err(|_| "ARTIFACT_UNREADABLE")?;
    let criteria = match input.criteria {
        Criteria::Absent => None,
        Criteria::Present(bytes) => Some(bytes),
        Criteria::Unreadable => return Err("ARTIFACT_UNREADABLE"),
    };
    // The sources the fichas and the quotes are in, as the edition has them.
    let mut paths: Vec<&str> = composition.fichas.iter().map(|f| f.path.as_str()).collect();
    paths.extend(composition.reviewed.iter().flat_map(|f| f.citations.iter().map(|c| c.path.as_str())));
    let mut snapshots: Vec<SnapshotInput> = vec![];
    for path in paths {
        if snapshots.iter().any(|s| s.path == path) {
            continue;
        }
        let source = catalog.source_by_path(path).ok_or("SNAPSHOT_UNAVAILABLE")?;
        let bytes = catalog.source_bytes(path).ok_or("SNAPSHOT_UNAVAILABLE")?;
        snapshots.push(SnapshotInput { source_id: &source.id, path: &source.path, sha256: &source.sha256, bytes });
    }
    // Claims: the context's evidence is what the form is checked against.
    let context: Value = serde_json::from_slice(context_bytes).map_err(|_| "CLAIMS_CONTEXT_UNREADABLE")?;
    let items: Vec<ClaimsEvidence> = context["evidence"].as_array().ok_or("CLAIMS_CONTEXT_UNREADABLE")?.iter().map(|e| Some(ClaimsEvidence {
        id: e["id"].as_str()?, path: e["path"].as_str()?, start_line: e["start_line"].as_u64()? as usize, end_line: e["end_line"].as_u64()? as usize, excerpt: e["excerpt"].as_str()?,
    })).collect::<Option<Vec<_>>>().ok_or("CLAIMS_CONTEXT_UNREADABLE")?;
    let composition_input = CompositionInput { query_json: bundle_query, seeds: &composition.fichas, radius: composition.radius, form: Form::Claims(&items), snapshots: &snapshots };
    let composed = evidence::compose(&composition_input).map_err(|_| "COMPOSITION_FAILED")?;
    // Each reviewed fact's line in the acervo, in its exact bytes, when it is there.
    let lines = input.fact_lines.map_err(|_| "FACTS_UNREADABLE")?;
    let records: Vec<FactRecord> = composition.reviewed.iter()
        .filter_map(|fact| lines.iter().find(|(id, _)| *id == fact.id).map(|(_, line)| FactRecord { fact_id: &fact.id, bytes: line }))
        .collect();
    let query = evidence::build_provenance(&ProvenanceInput {
        query_json,
        question: QuestionInput { original: input.asked.original, suffixes: input.asked.suffixes },
        search,
        composition,
        composed: &composed,
        snapshots: &snapshots,
        fact_records: &records,
    }).map_err(|_| "PROVENANCE_FAILED")?;
    // A selection checked at the entry is named by its record.
    let selection = input.selection.map(|(sha256, record)| SelectionReference { record_format: SelectionRecordFormat, record_sha256: sha256.clone(),
        suggestions: record.suggestions(), declared_by: ServerDeclared::Server });
    let manifest = catalog.manifest();
    let report: Value = serde_json::from_slice(search).map_err(|_| "ARTIFACT_UNREADABLE")?;
    let sha = |bytes: &[u8]| Sha256Hex::try_from(hash(bytes)).map_err(|_| "ARTIFACT_UNREADABLE");
    let package = EvidencePackage {
        kind: PackageKind::EvidencePackage,
        format_version: PackageFormat::V3,
        versions: Versions { normalization: Normalization::LinesV1, rules: RulesVersion(envelope::RULES_VERSION.to_owned()), builder: crate::identity::identity() },
        edition: EditionIdentity {
            origin: edition_origin(catalog).map_err(|_| "EDITION_UNREADABLE")?,
            catalog_sha256: Sha256Hex::try_from(report["catalog_sha256"].as_str().unwrap_or_default().to_owned()).map_err(|_| "EDITION_UNREADABLE")?,
            extractor: manifest.extractor.clone(),
            git_head: manifest.git.head.clone(),
            git_dirty: manifest.git.dirty,
        },
        route: input.origin.route,
        origin_kind: input.origin.kind,
        representation: Representation::Claims,
        fichas: composed.fichas,
        units: composed.units,
        query,
        selection,
        server_additions: additions,
        bound: BoundArtifacts {
            request_sha256: sha(request_bytes)?,
            search_sha256: sha(search)?,
            dossier_sha256: sha(dossier)?,
            bundle_query_sha256: sha(bundle_query.as_bytes())?,
            claims_context_sha256: Some(sha(context_bytes)?),
            criteria_sha256: criteria.map(sha).transpose()?,
        },
    };
    let mut bytes = serde_json::to_vec_pretty(&package).map_err(|_| "SERIALIZATION_FAILED")?;
    bytes.push(b'\n');
    Ok(bytes)
}
