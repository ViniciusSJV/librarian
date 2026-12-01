//! Bridge from a verified edition and its lexical search to a validated query bundle.
//! Facts here are structural records (where a declaration is), never answers to the question.
use crate::{
    evidence::{Composition, DeclaredBy, FichaKind, FichaReason, FichaRef, FichaSeed, LimitInput, LimitProducer, LimitProvenance, ReasonCode, ReasonStatus, TaggedLimit},
    graph::Graph,
    hash,
    owner::{owner_context, Added},
    search::{chain_report, Lexicon, SearchIndex},
    Catalog, Result,
};
use librarian_core::catalog::{Id, Notice};
use librarian_graph_engine::{prepare_query_formatted, LineFormat, PreparedQuery};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{fs, path::Path};

/// Self-contained request: re-running it against the same edition reproduces every byte.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub question: String,
    #[serde(default)]
    pub lexicon: Lexicon,
    pub top: usize,
    pub depth: usize,
    /// How many leading hits become facts; the rest stay in search.json only.
    pub hits: usize,
    /// Extra lines around each declaration in the exported context.
    #[serde(default)]
    pub radius: usize,
    /// Context lines as {number, text} with original file lines; false keeps plain strings.
    #[serde(default)]
    pub numbered_lines: bool,
    /// Consumer explanation policy; None uses the Graph Engine defaults.
    #[serde(default)]
    pub instructions: Option<Vec<String>>,
    /// Editions with diagnostics are incomplete; they are refused unless explicitly accepted.
    #[serde(default)]
    pub accept_diagnostics: bool,
    /// Chain step: declarations named by checked answers to an earlier question replace the
    /// lexical search; `top`, `hits` and `lexicon` are then unused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<Target>>,
    /// Facts a person reviewed about the targets (chain step only). Each quote must still be
    /// the edition's text at the same lines, and each fact must lie inside a target.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reviewed_facts: Vec<ReviewedFact>,
    /// Chain step (G6d): each method target also brings its owner type and the declarations
    /// that write the fields it reads. Needs an edition of profile v4.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub owner_context: bool,
    /// Lexical search only: leaves out test symbols and the declarations inside them. Absent,
    /// the request is the same as before.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub exclude_tests: bool,
    /// The targets were picked by the person on a "what does it call?" path (P1b), not named by
    /// checked answers; the report says so. Absent, the request is the same as before.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub picked: bool,
    /// Chain step with owner context (P4): each target also brings the declarations it calls
    /// without ambiguity (one of that name, or through its own receiver). Absent, the request
    /// is the same as before.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub callees: bool,
    /// The targets were gathered one by one by the person (P4), not named by checked answers;
    /// the report says so. Absent, the request is the same as before.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gathered: bool,
    /// Gathered step (P5): the heads of these files (the lines before the first declaration,
    /// where imports live) as evidence after the declarations. Absent, the request is the same
    /// as before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub headers: Vec<String>,
    /// Gathered step: what the selection found about the evidence (each source's role, what the
    /// graph did not settle, what is written and must be kept), reported as limits of the evidence.
    /// Absent, the request is the same as before.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

/// A declaration as a checked claim locates it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    pub path: String,
    pub symbol_name: String,
    pub declaration_line: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewedFact {
    pub id: String,
    pub statement: String,
    pub authorship: String,
    pub path: String,
    pub line: usize,
    pub end_line: usize,
    pub citations: Vec<Quote>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quote {
    pub path: String,
    pub start_line: usize,
    pub end_line: usize,
    pub quote: String,
}

pub struct Prepared {
    pub search: Vec<u8>,
    pub dossier: String,
    pub query: PreparedQuery,
    /// How the query was composed, which its bytes do not say on their own. Nothing written reads it.
    pub composition: Composition,
}

pub fn prepare(catalog: &Catalog, request: &Request) -> Result<Prepared> {
    if !catalog.diagnostics.is_empty() && !request.accept_diagnostics {
        return Err(Notice::new(Id::InvalidRequest).with("check", "edition_has_diagnostics").with("diagnostics", catalog.diagnostics.len()).into());
    }
    let (report, chosen) = match &request.targets {
        Some(targets) => {
            let mut ids = targets.iter().map(|t| resolve(catalog, t)).collect::<Result<Vec<_>>>()?;
            if ids.is_empty() || (1..ids.len()).any(|i| ids[..i].contains(&ids[i])) {
                return Err(Notice::new(Id::InvalidRequest).with("check", "chain_targets_not_distinct").into());
            }
            let origin = match (request.picked, request.gathered) {
                (true, true) => return Err(Notice::new(Id::InvalidRequest).with("check", "path_and_gathered").into()),
                (true, false) => crate::search::StepOrigin::Path,
                (false, true) => crate::search::StepOrigin::Gathered,
                (false, false) => crate::search::StepOrigin::Chain,
            };
            let graph = Graph::build(catalog);
            let targeted = ids.len();
            let mut context = if request.owner_context {
                let context = owner_context(catalog, &graph, &ids)?;
                ids.extend(context.added.iter().map(|a| a.symbol_id.clone()));
                Some(context)
            } else {
                None
            };
            // The calls ride on the owner context: they share its record and its budget.
            if request.callees {
                let Some(owner) = context.as_mut() else {
                    return Err(Notice::new(Id::InvalidRequest).with("check", "callees_needs_owner_context").into());
                };
                let room = crate::owner::MAX_ADDED.saturating_sub(owner.added.len());
                let (called, truncated) = crate::owner::called(catalog, &ids[..targeted], &ids, room)?;
                ids.extend(called.iter().map(|a| a.symbol_id.clone()));
                owner.added.extend(called);
                owner.truncated |= truncated;
            }
            let mut report = chain_report(catalog, &graph, &request.question, &ids, request.depth, context, origin)?;
            if request.callees {
                report.limits.push("Called declarations: a target also brings what it calls when the call has one declaration of that name, or one in its own container reached through its receiver; homonyms are not added. Written names only, nothing resolved by a compiler.".into());
            }
            (report, ids.len())
        }
        None => {
            if request.hits == 0 || request.hits > request.top {
                return Err(Notice::new(Id::InvalidRequest).with("check", "hits_outside_top").with("hits", "1..top").into());
            }
            if !request.reviewed_facts.is_empty() || request.owner_context {
                return Err(Notice::new(Id::InvalidRequest).with("check", "facts_or_owner_outside_chain").into());
            }
            let mut index = SearchIndex::new(catalog, request.lexicon.clone())?;
            if request.exclude_tests {
                index = index.without_tests();
            }
            let report = index.search(&request.question, request.top, request.depth)?;
            if report.hits.len() < request.hits {
                return Err(Notice::new(Id::FewerHitsThanRequested).with("found", report.hits.len()).with("requested", request.hits).into());
            }
            (report, request.hits)
        }
    };
    let mut search = serde_json::to_vec_pretty(&report)?;
    search.push(b'\n');

    let profile = &catalog.manifest.extractor;
    let mut sources: Vec<(String, &crate::Source)> = vec![];
    let mut facts = vec![];
    let mut seeds = vec![];
    for (index, hit) in report.hits.iter().take(chosen).enumerate() {
        let symbol = &catalog.symbols[&hit.symbol_id];
        let source = &catalog.sources[&symbol.source_id];
        let source_key = match sources.iter().find(|(_, s)| s.id == source.id) {
            Some((key, _)) => key.clone(),
            None => {
                let key = format!("S{}", sources.len() + 1);
                sources.push((key.clone(), source));
                key
            }
        };
        let chunk = &catalog.chunks[&symbol.chunk_id];
        let mut statement = format!(
            "{} `{}` declarado em {}, linhas {}–{}.",
            symbol.kind, symbol.qualified_name, source.path, chunk.start_line, chunk.end_line
        );
        let added = report.owner_context.iter().flat_map(|c| &c.added).find(|a| a.symbol_id == hit.symbol_id);
        if let Some(added) = added {
            statement.push(' ');
            statement.push_str(&owner_statement(added));
        }
        facts.push(json!({
            "id": format!("E{}", index + 1),
            "statement": statement,
            "authorship": format!("{profile}: registro estrutural da edition verificada"),
            "source_id": source_key,
            "line": chunk.start_line,
            "end_line": chunk.end_line,
        }));
        let authorship = format!("{profile}: registro estrutural da edition verificada");
        let added: Vec<&Added> = report.owner_context.iter().flat_map(|c| &c.added).filter(|a| a.symbol_id == hit.symbol_id).collect();
        let reasons = added_reasons(&added);
        seeds.push(FichaSeed {
            reference: FichaRef(format!("E{}", index + 1)),
            kind: FichaKind::Symbol,
            symbol_id: Some(hit.symbol_id.clone()),
            chunk_id: Some(symbol.chunk_id.clone()),
            source_id: source.id.clone(),
            source_sha256: source.sha256.clone(),
            source_kind: source.language.clone(),
            git_commit: catalog.manifest.git.head.clone(),
            path: source.path.clone(),
            start_line: chunk.start_line,
            end_line: chunk.end_line,
            statement,
            authorship,
            // A search's reasons say which terms matched, and no code of the contract says that.
            reason_status: if reasons.is_empty() { ReasonStatus::NotRecorded } else { ReasonStatus::ServerRecorded },
            reasons,
            declared_by: if added.is_empty() && (request.gathered || request.picked) { DeclaredBy::Client } else { DeclaredBy::Server },
        });
    }
    // A file's head is a range of lines, not a declaration: it follows the declarations.
    if !request.headers.is_empty() && !request.gathered {
        return Err(Notice::new(Id::InvalidRequest).with("check", "heads_outside_gathered").into());
    }
    for (n, path) in request.headers.iter().enumerate() {
        if request.headers[..n].contains(path) {
            return Err(Notice::new(Id::InvalidRequest).with("check", "head_twice").with("path", path.as_str()).into());
        }
        let (start, end) = crate::envelope::header(catalog, path).ok_or_else(|| Notice::new(Id::InvalidRequest).with("check", "head_empty").with("path", path.as_str()))?;
        let source = catalog.source_by_path(path).ok_or_else(|| Notice::new(Id::InvalidRequest).with("check", "not_in_edition").with("path", path.as_str()))?;
        let source_key = match sources.iter().find(|(_, s)| s.id == source.id) {
            Some((key, _)) => key.clone(),
            None => {
                let key = format!("S{}", sources.len() + 1);
                sources.push((key.clone(), source));
                key
            }
        };
        let statement = format!("Topo de {path}, linhas {start}–{end}: as linhas antes da primeira declaração do arquivo (imports e definições do módulo).");
        let authorship = format!("{profile}: registro estrutural da edition verificada");
        facts.push(json!({
            "id": format!("E{}", chosen + n + 1),
            "statement": statement,
            "authorship": authorship,
            "source_id": source_key,
            "line": start,
            "end_line": end,
        }));
        seeds.push(FichaSeed {
            reference: FichaRef(format!("E{}", chosen + n + 1)),
            kind: FichaKind::FileHead,
            symbol_id: None,
            chunk_id: None,
            source_id: source.id.clone(),
            source_sha256: source.sha256.clone(),
            source_kind: source.language.clone(),
            git_commit: catalog.manifest.git.head.clone(),
            path: source.path.clone(),
            start_line: start,
            end_line: end,
            statement,
            authorship,
            reasons: vec![],
            reason_status: ReasonStatus::NotRecorded,
            declared_by: DeclaredBy::Client,
        });
    }
    for fact in &request.reviewed_facts {
        let inside = report.hits.iter().take(chosen).any(|h| {
            h.path == fact.path && h.start_line <= fact.line && fact.end_line <= h.end_line
        });
        if !fact.id.starts_with('F') || fact.statement.trim().is_empty() || fact.end_line < fact.line || !inside {
            return Err(Notice::new(Id::InvalidRequest).with("check", "reviewed_fact").with("fact", fact.id.as_str()).into());
        }
        for quote in &fact.citations {
            check_quote(catalog, &quote.path, quote.start_line, quote.end_line, &quote.quote)
                .map_err(|e| Notice::new(Id::InvalidRequest).with("check", "reviewed_fact_quote").with("fact", fact.id.as_str()).with("quote", e))?;
        }
        let (key, source) = sources
            .iter()
            .find(|(_, s)| s.path == fact.path)
            .map(|(k, s)| (k.clone(), *s))
            .ok_or(Notice::new(Id::InvalidRequest).with("check", "reviewed_fact_source").with("fact", fact.id.as_str()))?;
        facts.push(json!({
            "id": fact.id,
            "statement": fact.statement,
            "authorship": fact.authorship,
            "source_id": key,
            "line": fact.line,
            "end_line": fact.end_line,
        }));
        seeds.push(FichaSeed {
            reference: FichaRef(fact.id.clone()),
            kind: FichaKind::ReviewedFact,
            symbol_id: None,
            chunk_id: None,
            source_id: source.id.clone(),
            source_sha256: source.sha256.clone(),
            source_kind: source.language.clone(),
            git_commit: catalog.manifest.git.head.clone(),
            path: source.path.clone(),
            start_line: fact.line,
            end_line: fact.end_line,
            statement: fact.statement.clone(),
            authorship: fact.authorship.clone(),
            reasons: vec![],
            reason_status: ReasonStatus::NotRecorded,
            declared_by: DeclaredBy::Server,
        });
    }
    let sources: Vec<Value> = sources
        .iter()
        .map(|(key, source)| {
            json!({
                "id": key,
                "kind": source.language,
                "content": "code",
                "path": source.path,
                "sha256": source.sha256,
                "git_commit": catalog.manifest.git.head,
                "lines": snapshot_lines(catalog, &source.id),
            })
        })
        .collect();
    let mut limits = report_limits(catalog, request, &report);
    let tagged = |text: String, producer, input, provenance| TaggedLimit { text, producer, input, rule_version: None, provenance };
    let (fixed, generated) = (LimitProvenance::SystemFixed, LimitProvenance::SystemGenerated);
    limits.push(tagged(
        "Fichas descrevem onde estão declarações; não respondem à pergunta nem afirmam comportamento."
            .into(),
        LimitProducer::FichaNature,
        LimitInput::None,
        fixed,
    ));
    if let Some(context) = &report.owner_context {
        let owner = |text: String, provenance| tagged(text, LimitProducer::OwnerContext, LimitInput::SearchReport, provenance);
        limits.push(owner(
            "Contexto do dono: o tipo é a declaração que contém o método ou o tipo cujo nome ela escreve, e quem escreve os campos vem de atribuições pelo próprio receptor (por exemplo `self.campo = …`) e de literais do tipo; nada foi resolvido pelo compilador."
                .into(),
            fixed,
        ));
        if context.not_followed_total > 0 {
            limits.push(owner(format!(
                "{} escritas de campos lidos por outro receptor (por exemplo `x.campo = …`) não foram seguidas: o tipo do receptor não é conhecido. Estão listadas no search.json.",
                context.not_followed_total
            ), generated));
        }
        if context.added.iter().any(|a| a.reason == "called") {
            limits.push(owner(
                "Declarações chamadas pelo alvo entram quando a chamada tem uma só declaração com esse nome, ou uma no mesmo bloco pelo próprio receptor; homônimos ficam de fora. Nada foi resolvido pelo compilador."
                    .into(),
                fixed,
            ));
        }
        if context.truncated {
            limits.push(owner(format!("Contexto do dono truncado em {} declarações.", crate::owner::MAX_ADDED), generated));
        }
        limits.extend(context.notes.iter().map(|note| owner(note.clone(), generated)));
    }
    if !request.reviewed_facts.is_empty() {
        limits.push(tagged(
            "Fichas F são afirmações de uma pergunta anterior revisadas por uma pessoa, com os trechos conferidos contra esta edition; não são registros estruturais."
                .into(),
            LimitProducer::ReviewedNote,
            LimitInput::Request,
            fixed,
        ));
    }
    if !request.headers.is_empty() {
        limits.push(tagged(
            "Topos de arquivo são faixas de linhas antes da primeira declaração, não declarações: servem para ver e mudar imports."
                .into(),
            LimitProducer::HeaderNote,
            LimitInput::Request,
            fixed,
        ));
    }
    if !catalog.diagnostics.is_empty() {
        limits.push(tagged(
            format!("Edition com {} diagnósticos: extração incompleta em algumas fontes.", catalog.diagnostics.len()),
            LimitProducer::Diagnostics,
            LimitInput::Edition,
            generated,
        ));
    }
    limits.extend(request.notes.iter().map(|note| tagged(note.clone(), LimitProducer::RequestNotes, LimitInput::Client, LimitProvenance::UnverifiedClientText)));
    let unknowns: Vec<&str> = limits.iter().map(|limit| limit.text.as_str()).collect();
    let dossier = serde_json::to_string_pretty(&json!({
        "id": format!("{}:{}", if request.targets.is_some() { "chain" } else { "search" }, hash(&search)),
        "unknowns": unknowns,
        "sources": sources,
        "facts": facts,
    }))?;
    let mut fact_ids: Vec<String> = (1..=chosen + request.headers.len()).map(|i| format!("E{i}")).collect();
    fact_ids.extend(request.reviewed_facts.iter().map(|f| f.id.clone()));
    let fact_ids: Vec<&str> = fact_ids.iter().map(String::as_str).collect();
    let format = if request.numbered_lines {
        LineFormat::Numbered
    } else {
        LineFormat::Plain
    };
    let query = prepare_query_formatted(
        &dossier,
        Some(&request.question),
        &fact_ids,
        request.radius,
        request.instructions.as_deref(),
        format,
        |source| check_source(catalog, source),
    )?;
    Ok(Prepared {
        search,
        dossier,
        query,
        composition: Composition { radius: request.radius, fichas: seeds, limits, reviewed: request.reviewed_facts.clone(), instructions: request.instructions.clone() },
    })
}

/// What wrote each line the search report brought, by where the report puts it: in a step, the kind
/// of step comes first, then what owner context says, and the called-declarations line comes last;
/// in a search, the profile's lines come first, then the line of `exclude_tests`. A line whose text
/// is written once in the code is fixed; the rule of each is the version the report or the profile
/// goes by.
fn report_limits(catalog: &Catalog, request: &Request, report: &crate::search::SearchReport) -> Vec<TaggedLimit> {
    let last = report.limits.len().saturating_sub(1);
    let of_profile = catalog.registry.search_limits.len();
    report
        .limits
        .iter()
        .enumerate()
        .map(|(index, text)| {
            let (producer, input, rule, provenance) = match (request.targets.is_some(), index) {
                (true, i) if request.callees && i == last => (LimitProducer::Callees, LimitInput::Request, None, LimitProvenance::SystemFixed),
                (true, 0) => (LimitProducer::StepKind, LimitInput::Route, Some(&report.version), LimitProvenance::SystemFixed),
                (true, 1) if report.owner_context.is_some() => (LimitProducer::OwnerStep, LimitInput::Request, Some(&report.version), LimitProvenance::SystemGenerated),
                (false, i) if i >= of_profile => (LimitProducer::ExcludeTests, LimitInput::Request, Some(&report.version), LimitProvenance::SystemFixed),
                _ => (LimitProducer::ProfileSearch, LimitInput::EditionProfile, Some(&catalog.manifest.extractor), LimitProvenance::SystemFixed),
            };
            TaggedLimit { text: text.clone(), producer, input, rule_version: rule.cloned(), provenance }
        })
        .collect()
}

/// The reasons the owner context recorded for a declaration. A reason with no code in the contract
/// is left out, never turned into another.
fn added_reasons(added: &[&Added]) -> Vec<FichaReason> {
    added
        .iter()
        .filter_map(|added| {
            let code = match added.reason.as_str() {
                "owner_type" => ReasonCode::OwnerType,
                "field_writer" => ReasonCode::FieldWriter,
                "called" => ReasonCode::Called,
                _ => return None,
            };
            Some(FichaReason {
                code,
                for_target: added.for_target.clone(),
                fields: added.fields.clone(),
                lines: added.evidence.iter().map(|e| e.start_line).collect(),
            })
        })
        .collect()
}

/// Why an owner-context declaration is in the step, with the lines where the link is written.
fn owner_statement(added: &Added) -> String {
    let fields = added.fields.iter().map(|f| format!("`{f}`")).collect::<Vec<_>>().join(", ");
    let lines = added.evidence.iter().map(|e| e.start_line.to_string()).collect::<Vec<_>>().join(", ");
    let lines = format!("{} {lines}", if added.evidence.len() == 1 { "linha" } else { "linhas" });
    let read = if fields.is_empty() { "nenhum".to_owned() } else { fields.clone() };
    // Step 2.3b: an instantiation (DEC-39) or a decorator's call (DEC-40) is not "called by" the
    // target; it says what the link is. A plain call keeps the texts below.
    if let (true, Some(relation)) = (added.reason == "called", added.relation.as_deref()) {
        let target = &added.for_target;
        let why = match added.resolution.as_str() {
            "receiver" => "é a declaração de mesmo nome no mesmo bloco, pelo próprio receptor",
            "type" => "é a declaração com esse nome do tipo escrito do receptor",
            "import" => "é a única declaração com esse nome no módulo importado",
            _ => "é a única declaração com esse nome na edition",
        };
        return match relation {
            "instantiates" => format!(
                "Instanciada por `{target}` ({lines}): {why}. A chamada constrói um valor dela; o que roda é o `__init__` que ela declara, se declarar, e não o corpo dela."
            ),
            _ => format!(
                "Decorador de `{target}` ({lines}): {why}. A chamada roda quando a declaração de `{target}` é executada (numa declaração de topo, ao carregar o módulo), não quando `{target}` é chamada; o que ela devolve envolve `{target}`."
            ),
        };
    }
    match (added.reason.as_str(), added.resolution.as_str()) {
        ("called", "receiver") => format!(
            "Chamada por `{}` pelo próprio receptor ({lines}): é a declaração de mesmo nome no mesmo bloco.",
            added.for_target
        ),
        ("called", "type") => format!(
            "Chamada por `{}` ({lines}): é o método com esse nome do tipo escrito do receptor.",
            added.for_target
        ),
        ("called", "trait_default") => format!(
            "Chamada por `{}` ({lines}): o tipo escrito do receptor não define esse método; é o padrão do trait que ele implementa.",
            added.for_target
        ),
        ("called", _) => format!(
            "Chamada por `{}` ({lines}): é a única declaração com esse nome na edition.",
            added.for_target
        ),
        ("owner_type", "container") => format!(
            "Contexto do dono: declaração que contém `{}`; campos que ele lê: {read}.",
            added.for_target
        ),
        ("owner_type", _) => format!(
            "Contexto do dono: tipo com o nome escrito no bloco que contém `{}` ({lines}); campos que ele lê: {read}.",
            added.for_target
        ),
        (_, "owner_literal") => format!(
            "Contexto do dono: preenche {fields} num literal do tipo ({lines}); `{}` lê esses campos.",
            added.for_target
        ),
        _ => format!(
            "Contexto do dono: escreve {fields} pelo próprio receptor ({lines}); `{}` lê esses campos.",
            added.for_target
        ),
    }
}

/// The declaration a target names: same file, same name, its chunk covering the declaration
/// line. Nested symbols resolve to the innermost; none is an error, never a guess.
fn resolve(catalog: &Catalog, target: &Target) -> Result<String> {
    let source = catalog
        .source_by_path(&target.path)
        .ok_or_else(|| Notice::new(Id::InvalidRequest).with("check", "not_in_edition").with("path", target.path.as_str()))?;
    let found = catalog
        .symbols
        .values()
        .filter(|s| s.source_id == source.id && s.name == target.symbol_name)
        .map(|s| (s, &catalog.chunks[&s.chunk_id]))
        .filter(|(_, c)| c.start_line <= target.declaration_line && target.declaration_line <= c.end_line)
        .min_by_key(|(s, c)| (c.end_line - c.start_line, s.id.clone()));
    match found {
        Some((symbol, _)) => Ok(symbol.id.clone()),
        None => Err(Notice::new(Id::InvalidRequest).with("check", "no_declaration_at_line").with("path", target.path.as_str()).with("symbol", target.symbol_name.as_str()).with("line", target.declaration_line).into()),
    }
}

/// The quote is still the text of lines `start`–`end` of `path` in this edition, joined by LF.
/// Nothing is searched elsewhere: a shifted line is a mismatch.
pub fn check_quote(catalog: &Catalog, path: &str, start: usize, end: usize, quote: &str) -> std::result::Result<(), Value> {
    let source = catalog.source_by_path(path).ok_or_else(|| json!({ "check": "not_in_edition", "path": path }))?;
    let lines = snapshot_lines(catalog, &source.id);
    let current = (start >= 1 && end >= start && end <= lines.len()).then(|| lines[start - 1..end].join("\n"));
    if current.as_deref() != Some(quote) {
        return Err(json!({ "check": "quote_changed", "path": path, "start_line": start, "end_line": end }));
    }
    Ok(())
}

/// Lines exactly as the dossier sees them; the snapshot was already verified by the catalog.
fn snapshot_lines(catalog: &Catalog, source_id: &str) -> Vec<String> {
    String::from_utf8_lossy(&catalog.snapshots[source_id])
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Dossier sources must be the edition's verified snapshots, byte-identical by hash and lines.
fn check_source(
    catalog: &Catalog,
    source: &librarian_graph_engine::Source,
) -> std::result::Result<Option<Value>, Notice> {
    let path = source.path.as_deref().ok_or(Notice::new(Id::PackageRecordMismatch).with("part", "dossier_source_without_path"))?;
    let recorded = catalog
        .source_by_path(path)
        .ok_or_else(|| Notice::new(Id::PackageRecordMismatch).with("part", "dossier_source_not_in_edition").with("path", path))?;
    if source.sha256.as_deref() != Some(recorded.sha256.as_str())
        || source.lines != snapshot_lines(catalog, &recorded.id)
    {
        return Err(Notice::new(Id::PackageRecordMismatch).with("part", "dossier_source_differs").with("path", path));
    }
    Ok(None)
}

/// Writes request.json (exact bytes), search.json and the validated bundle into a new directory.
pub fn write(catalog: &Catalog, request_bytes: &[u8], dir: &Path) -> Result<Prepared> {
    let request: Request = serde_json::from_slice(request_bytes)?;
    let prepared = prepare(catalog, &request)?;
    fs::create_dir(dir)?;
    crate::write_new(&dir.join("request.json"), request_bytes)?;
    crate::write_new(&dir.join("search.json"), &prepared.search)?;
    let origin = format!("edition:{}", hash(&serde_json::to_vec(&catalog.manifest)?));
    prepared
        .query
        .write_bundle(&dir.join("bundle"), &origin, "request.json")?;
    Ok(prepared)
}

/// Re-derives everything from request.json and the edition; any differing byte is refused.
pub fn verify(catalog: &Catalog, dir: &Path) -> Result<()> {
    let request: Request = serde_json::from_slice(&fs::read(dir.join("request.json"))?)?;
    let prepared = prepare(catalog, &request)?;
    let query = format!("{}\n", prepared.query.query_json().ok_or(Notice::new(Id::InvalidRequest).with("check", "query_missing"))?);
    let bundle = dir.join("bundle");
    for (path, expected) in [
        (dir.join("search.json"), prepared.search.as_slice()),
        (bundle.join("dossier.json"), prepared.dossier.as_bytes()),
        (bundle.join("question.txt"), request.question.as_bytes()),
        (bundle.join("query.json"), query.as_bytes()),
    ] {
        if fs::read(&path)? != expected {
            return Err(Notice::new(Id::PackageRecordMismatch).with("part", "prepared_file").with("path", path.display().to_string()).into());
        }
    }
    let origin: Value = serde_json::from_slice(&fs::read(bundle.join("origin.json"))?)?;
    if origin["dossier"]["sha256"] != hash(prepared.dossier.as_bytes())
        || origin["query"]["sha256"] != hash(query.as_bytes())
        || origin["selection"]["fact_ids"] != json!(prepared.query.selected_fact_ids())
    {
        return Err(Notice::new(Id::PackageRecordMismatch).with("part", "origin").into());
    }
    Ok(())
}
