//! Librarian Studio: local server for the page in web/index.html. Select a project, generate its
//! verified graph and ask questions that light the graph. Nothing here sends anything to a model:
//! the transport left in step 1 (RD-5, RD-11).
//! Listens on 127.0.0.1 only; requests from other origins are refused.

mod claims;
mod execution;
mod facts;
mod http;
mod instrument;
mod ladder;
mod gap_cycle;
mod lexicon;
mod questions;
mod store;

use http::{Request, Response};
use librarian_core::catalog::{notice_for, Id, Notice};
#[cfg(test)]
use librarian_ingest::evidence::RetryRule;
use librarian_ingest::graph::{uses::UseIndex, v2};
use serde_json::{json, Value};
use std::{
    net::TcpListener,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    thread,
};
use store::{Settings, Store};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

struct App {
    port: u16,
    viewer: PathBuf,
    store: Store,
    /// Last graph parsed for "Onde é usado?", by (project, run): large graphs take seconds to parse.
    graph: Mutex<Option<CachedGraph>>,
    /// Step 2.4d: the answers of every call of the last run asked, by target. In memory only.
    uses: Mutex<Option<CachedUses>>,
}

/// (project key, run id) and that run's parsed graph-v2.
type CachedGraph = ((String, String), Arc<v2::Graph>);
type CachedUses = ((String, String), Arc<UseIndex>);

fn main() {
    let mut port = 8765u16;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match (arg.as_str(), args.next()) {
            ("--port", Some(value)) => port = value.parse().expect("--port needs a number"),
            _ => {
                eprintln!("Usage: librarian_studio [--port 8765]");
                std::process::exit(2);
            }
        }
    }
    // The studio is a workspace tool: its data lives next to the crates.
    let root = std::env::var_os("LIBRARIAN_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let root = root.canonicalize().expect("Librarian root not found");
    let app = Arc::new(App {
        port,
        viewer: root.join("crates/librarian-studio/web/index.html"),
        store: Store { dir: root.join(".studio") },
        graph: Mutex::new(None),
        uses: Mutex::new(None),
    });
    let listener = TcpListener::bind(("127.0.0.1", port)).unwrap_or_else(|e| {
        eprintln!("Could not listen on 127.0.0.1:{port}: {e}");
        std::process::exit(1);
    });
    println!("Librarian Studio at http://127.0.0.1:{port}/  (Ctrl+C stops)");
    println!("Data: {}", store::display(&app.store.dir));
    for stream in listener.incoming().flatten() {
        let app = Arc::clone(&app);
        thread::spawn(move || {
            let response = match http::read(&stream) {
                Ok(request) => handle(&app, &request),
                Err(e) => Response::error(400, &e),
            };
            let _ = http::write(&stream, &response);
        });
    }
}

fn handle(app: &App, request: &Request) -> Response {
    // Same-machine only: a page from another site must not drive the studio (DNS rebinding, CSRF).
    let own = [format!("127.0.0.1:{}", app.port), format!("localhost:{}", app.port)];
    if !request.header("host").is_some_and(|h| own.iter().any(|o| o == h)) {
        return Response::error(403, &Notice::new(Id::HostNotAllowed));
    }
    if let Some(origin) = request.header("origin") {
        if !own.iter().any(|o| origin == format!("http://{o}")) {
            return Response::error(403, &Notice::new(Id::OriginNotAllowed));
        }
    }
    match route(app, request) {
        Ok(response) => response,
        Err(e) => Response::error(400, &notice_for(e.as_ref())),
    }
}

fn route(app: &App, req: &Request) -> Result<Response> {
    let store = &app.store;
    let param = |name: &str| req.param(name).ok_or(Notice::new(Id::InvalidRequest).with("check", "parameter_missing").with("field", name));
    let field = |body: &Value, name: &str| -> Result<String> {
        Ok(body[name].as_str().ok_or(Notice::new(Id::InvalidRequest).with("check", "field_missing").with("field", name))?.to_owned())
    };
    let ok = |value: Value| Ok(Response::json(200, &value));
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") | ("GET", "/index.html") => Ok(Response::html(std::fs::read(&app.viewer)?)),
        ("GET", "/api/status") => ok(json!({ "studio": true, "data": store::display(&store.dir) })),
        ("GET", "/api/browse") => ok(store::browse(req.param("path"))?),
        ("POST", "/api/project") => {
            let body = req.json()?;
            ok(store.open(&field(&body, "root")?, body["key"].as_str())?)
        }
        ("GET", "/api/project") => ok(store.project(param("key")?)?),
        ("PUT", "/api/project") => {
            let body = req.json()?;
            let settings: Settings = serde_json::from_value(body["settings"].clone())?;
            ok(store.save_settings(&field(&body, "key")?, &settings)?)
        }
        ("POST", "/api/generate") => ok(store.generate(&field(&req.json()?, "key")?)?),
        ("GET", "/api/used-by") => {
            let depth = param("depth")?.parse().map_err(|_| Notice::new(Id::InvalidRequest).with("check", "not_a_number").with("field", "depth"))?;
            let (key, run) = (param("key")?, param("run")?);
            let graph = graph(app, key, run)?;
            let uses = uses(app, key, run, &graph)?;
            ok(serde_json::to_value(uses.used_by(&graph, param("node")?, depth, USED_BY_NODES)?)?)
        }
        ("POST", "/api/calls") => {
            // P1b: what a symbol calls; `chosen` maps a call occurrence to the homonym the person picked.
            let body = req.json()?;
            let (key, run) = (field(&body, "key")?, field(&body, "run")?);
            let depth = body["depth"].as_u64().ok_or(Notice::new(Id::InvalidRequest).with("check", "not_a_number").with("field", "depth"))? as usize;
            let chosen: std::collections::BTreeMap<String, String> = serde_json::from_value(body["chosen"].clone()).unwrap_or_default();
            let syntax = librarian_ingest::Catalog::load(&store.edition(&key, &run)?)?.call_syntax();
            let graph = graph(app, &key, &run)?;
            ok(serde_json::to_value(graph.calls_from(&field(&body, "node")?, depth, USED_BY_NODES, &syntax, &chosen)?)?)
        }
        ("POST", "/api/gathered-question") => {
            // P4: one question over the declarations the person gathered one by one.
            let body = req.json()?;
            store::refuse_notes(&body)?;
            let nodes: Vec<String> = serde_json::from_value(body["nodes"].clone())?;
            let with_facts = body["with_facts"].as_bool().unwrap_or(false);
            let origin = body.get("origin").filter(|o| !o.is_null()).cloned();
            let permissions = answer_permissions(&body)?;
            ok(store.ask_gathered_with(&field(&body, "key")?, &field(&body, "run")?, &field(&body, "question")?, &nodes, with_facts, origin, permissions)?)
        }
        ("POST", "/api/envelope/suggest") => {
            // P5: what a change to the chosen declarations is likely to need in view, with why.
            let body = req.json()?;
            let nodes: Vec<String> = serde_json::from_value(body["nodes"].clone())?;
            ok(store.suggest_envelope(&field(&body, "key")?, &field(&body, "run")?, &nodes)?)
        }
        ("GET", "/api/inventory") => ok(store.inventory(param("key")?, param("run")?)?),
        ("POST", "/api/inventory/investigate") => {
            // From a finding of the inventory: the evidence the librarian proposes, each with why.
            let body = req.json()?;
            ok(store.investigate(&field(&body, "key")?, &field(&body, "run")?, &field(&body, "target")?)?)
        }
        ("GET", "/api/graph") => Ok(Response {
            status: 200,
            content_type: "application/json; charset=utf-8",
            body: store.graph(param("key")?, param("run")?)?,
        }),
        ("GET", "/api/turns") => ok(store.turns(param("key")?, param("run")?)?),
        // A question's package as recorded, H1 to H3 as checked now, H4 as made again now: reading only.
        ("GET", "/api/evidence") => ok(store.evidence(param("key")?, param("run")?, param("turn")?)?),
        ("POST", "/api/ask") => {
            let body = req.json()?;
            let question = field(&body, "question")?;
            ok(store.ask_with(&field(&body, "key")?, &field(&body, "run")?, &question, answer_permissions(&body)?)?)
        }
        // The query a send would deliver, re-checked now (RD-26): only it is shown and copied.
        ("GET", "/api/query") => ok(store.query(param("key")?, param("run")?, param("turn")?)?),
        ("POST", "/api/paste") => {
            let body = req.json()?;
            let (key, run, turn) = (field(&body, "key")?, field(&body, "run")?, field(&body, "turn")?);
            ok(store.paste_answer(&key, &run, &turn, &field(&body, "text")?)?)
        }
        ("POST", "/api/continue") => {
            let body = req.json()?;
            let (key, run, from) = (field(&body, "key")?, field(&body, "run")?, field(&body, "turn")?);
            ok(store.continue_turn_with(&key, &run, &from, &field(&body, "question")?, answer_permissions(&body)?)?)
        }
        ("POST", "/api/review") => {
            let body = req.json()?;
            let approved = match body["decision"].as_str() {
                Some("approved") => true,
                Some("rejected") => false,
                _ => return Err(Notice::new(Id::InvalidRequest).with("check", "decision_invalid").with("field", "decision").into()),
            };
            let (key, run, turn) = (field(&body, "key")?, field(&body, "run")?, field(&body, "turn")?);
            let note = body["note"].as_str().unwrap_or_default();
            ok(store.review(&key, &run, &turn, &field(&body, "send")?, &field(&body, "claim")?, approved, note)?)
        }
        ("GET", "/api/facts") => ok(store.facts(param("key")?, param("run")?)?),
        ("DELETE", "/api/turn") => {
            let body = req.json()?;
            ok(store.delete_turn(&field(&body, "key")?, &field(&body, "run")?, &field(&body, "turn")?)?)
        }
        ("POST", "/api/lexicon/suggest") => {
            let body = req.json()?;
            // The words are proposed in the project's language; the request is only written, for a
            // person to take to a model (LS1): no model is called from here (step 1, RD-5).
            if body["profile"].as_str().is_some_and(|p| p != "manual") {
                return Err(Notice::new(Id::InvalidRequest).with("check", "lexicon_profile_not_manual").with("field", "profile").into());
            }
            ok(store.suggest_lexicon(&field(&body, "key")?, &field(&body, "run")?)?)
        }
        ("POST", "/api/lexicon/check") => {
            let body = req.json()?;
            let (key, run, id) = (field(&body, "key")?, field(&body, "run")?, field(&body, "id")?);
            ok(store.check_lexicon(&key, &run, &id, &field(&body, "text")?)?)
        }
        ("POST", "/api/project/export") => {
            let body = req.json()?;
            ok(store.export_profile(&field(&body, "key")?, body["dry_run"] != false)?)
        }
        _ => Ok(Response::error(404, &Notice::new(Id::UnknownRoute).with("method", req.method.as_str()).with("path", req.path.as_str()))),
    }
}

/// What the answer to a new question may carry, as the request says (RD-20, contract v0's
/// `answer_permissions`): absent is none; anything but the three booleans is refused.
fn answer_permissions(body: &Value) -> Result<librarian_llm_engine::claims::AnswerPermissions> {
    let refused = || Notice::new(Id::InvalidRequest).with("check", "answer_permissions_invalid").with("field", "answer_permissions");
    match body.get("answer_permissions") {
        None | Some(Value::Null) => Ok(Default::default()),
        Some(Value::Object(given)) => {
            if given.iter().any(|(name, value)| !["inference", "hypothesis", "edits"].contains(&name.as_str()) || !value.is_boolean()) {
                return Err(refused().into());
            }
            let flag = |name: &str| given.get(name).and_then(Value::as_bool).unwrap_or(false);
            Ok(librarian_llm_engine::claims::AnswerPermissions { inference: flag("inference"), hypothesis: flag("hypothesis"), edits: flag("edits") })
        }
        Some(_) => Err(refused().into()),
    }
}

/// Node cap of the "Onde é usado?" view; past it the answer says it was truncated.
const USED_BY_NODES: usize = 120;

/// The run's graph-v2, parsed once and kept while the same run is asked about.
fn graph(app: &App, key: &str, run: &str) -> Result<Arc<v2::Graph>> {
    let id = (key.to_owned(), run.to_owned());
    let mut cached = app.graph.lock().map_err(|_| Notice::new(Id::InternalError).with("check", "graph_cache"))?;
    if let Some((cached_id, graph)) = cached.as_ref() {
        if *cached_id == id {
            return Ok(Arc::clone(graph));
        }
    }
    let graph: Arc<v2::Graph> = Arc::new(serde_json::from_slice(&app.store.graph(key, run)?)?);
    *cached = Some((id, Arc::clone(&graph)));
    Ok(graph)
}

/// The inverse of the rule over a run's calls, built on the first "Onde é usado?" of the run.
fn uses(app: &App, key: &str, run: &str, graph: &v2::Graph) -> Result<Arc<UseIndex>> {
    let id = (key.to_owned(), run.to_owned());
    let mut cached = app.uses.lock().map_err(|_| Notice::new(Id::InternalError).with("check", "uses_cache"))?;
    if let Some((cached_id, uses)) = cached.as_ref() {
        if *cached_id == id {
            return Ok(Arc::clone(uses));
        }
    }
    let syntax = librarian_ingest::Catalog::load(&app.store.edition(key, run)?)?.call_syntax();
    let uses = Arc::new(UseIndex::build(graph, &syntax));
    *cached = Some((id, Arc::clone(&uses)));
    Ok(uses)
}

/// What a gate refusal added to the client's question in a ladder retry. No route retries since 18/11;
/// the text stays for the tests of the questions recorded with it, whose packages are still read.
#[cfg(test)]
pub(crate) fn gate_suffix(refused: &[String], attempt: usize) -> store::Suffix {
    store::Suffix { text: format!(" Propostas anteriores recusadas pelo portão: {}. Proponha outras mudanças.", refused.join(" | ")), rule: RetryRule::GateRefused, attempt }
}

/// What a refusal of the mechanical check added to the client's question in a ladder retry (see `gate_suffix`).
#[cfg(test)]
pub(crate) fn mechanical_suffix(codes: &[String], attempt: usize) -> store::Suffix {
    store::Suffix { text: format!(" Uma resposta anterior foi recusada na conferência mecânica: {}.", codes.join(", ")), rule: RetryRule::MechanicalRefused, attempt }
}

#[cfg(test)]
mod tests {
    use super::answer_permissions;
    use librarian_core::catalog::notice_of;
    use librarian_llm_engine::claims::AnswerPermissions;
    use serde_json::json;

    /// Step 5c (D4): what an answer may carry comes in the question's request; absent is none, and
    /// anything but the three booleans of contract v0 is refused.
    #[test]
    fn the_request_says_what_the_answer_may_carry() {
        let none = AnswerPermissions::default();
        assert_eq!(answer_permissions(&json!({ "question": "q" })).unwrap(), none);
        assert_eq!(answer_permissions(&json!({ "answer_permissions": null })).unwrap(), none);
        assert_eq!(answer_permissions(&json!({ "answer_permissions": { "hypothesis": true, "edits": true } })).unwrap(),
            AnswerPermissions { hypothesis: true, edits: true, ..none });
        for wrong in [json!({ "patch": true }), json!({ "edits": "yes" }), json!(true), json!(["inference"])] {
            let refused = answer_permissions(&json!({ "answer_permissions": wrong })).unwrap_err();
            let notice = notice_of(refused.as_ref()).unwrap();
            assert_eq!((notice.id.as_str(), notice.detail("check")), ("INVALID_REQUEST", Some(&json!("answer_permissions_invalid"))), "{wrong}");
        }
    }
}
