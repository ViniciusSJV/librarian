// Precision gate of Phase 2 (step 2.0). One command measures, on a copy of .studio and with the
// binaries under test, over three real projects (Healthchecks, the ray tracer and, since step 5f, a
// cut of the Polar): the population of object.method() calls, the validated sample, the
// synthetic levels N0–N8 and the audit of facts F1–F26; with --base it applies the gate rule.
//
//   node tools/precisao/portao.js --studio .studio [--bin target/release] [--saida <dir>]
//                                 [--base tools/precisao/linha-de-base.json] [--gravar-base <arquivo>]
//   node tools/precisao/portao.js --so-sinteticos [--bin target/release]     (sem dados reais; CI)
//
// Exit code: 0 approved (or no --base), 1 rejected, 2 could not measure.
'use strict';
const fs = require('fs'), path = require('path'), os = require('os'), crypto = require('crypto');
const L = require('./lib');

const FIX = path.join(__dirname, 'fixtures');
const LANGS = { hc: 'Python (Healthchecks)', rt: 'Rust (ray tracer)', polar: 'Python (Polar, recorte)' };
/** Step 5f2 (RD-241): a gap ABOVE_CANDIDATE_LIMIT, split by its truth: in the project (within a rule's reach) or out of it. */
const ABOVE = { project: 'lacuna_acima_do_limite_projeto', outside: 'lacuna_acima_do_limite_fora' };
/** The categories of the sample, with their column in the report. */
const COLUMNS = { correta: 'Corretas', link_falso: 'link_falso', candidatos_falsos: 'candidatos_falsos', ambigua: 'Ambíguas', sem_candidato: 'Sem candidato', fora_certa: 'Fora certa',
  [ABOVE.project]: 'Lacuna acima do limite, projeto', [ABOVE.outside]: 'Lacuna acima do limite, fora' };
const CATS = Object.keys(COLUMNS);
/** Fewer calls of the sample than this in a slice of `ABOVE`: the estimate does not project it. */
const MIN_SLICE = 5;
// `scope` (step 2.4a, DEC-42): a plain call settled by a definition in the caller's own module or
// block. A single-target link like the others.
const LINKED = new Set(['unique', 'receiver', 'type', 'trait_default', 'import', 'scope', 'chosen']);
/** Kinds a settled call builds instead of calling (DEC-39). */
const INSTANTIATED = new Set(['class', 'struct', 'variant']);

const readJson = f => JSON.parse(fs.readFileSync(f, 'utf8'));
const first = t => t.split(/\r?\n/)[0].trim();
const matches = (text, want) => want.endsWith('(') ? first(text).startsWith(want) : first(text) === want;
const stratum = a => a.resolution === 'unique' ? `unique->${a.targets[0]?.kind === 'function' ? 'function' : 'outro'}` : a.resolution;
const show = t => `${t.label} (${t.at})`;

/** One call of the sample against its truth. A truth `ambigua` (Q6 of 2.3, the rule of `dyn` in
 *  2.1) lists the bodies that may run: no single link is right, and a homonym is ambiguous when one
 *  of them is among its candidates. A link to a class, struct or variant must be `instantiates`
 *  (DEC-39). */
function classifyBefore4(a, truth) {
  const shown = a.targets.map(show);
  if (truth.ambigua) {
    const any = truth.ambigua.some(t => shown.includes(t));
    if (a.resolution === 'no_candidate_in_project') return 'sem_candidato';
    if (a.resolution === 'above_candidate_limit') return 'ambigua';
    if (a.resolution === 'homonym') return any ? 'ambigua' : 'candidatos_falsos';
    return 'link_falso';
  }
  const right = truth.alvo && shown.includes(truth.alvo);
  if (a.resolution === 'no_candidate_in_project') return 'sem_candidato';
  if (a.resolution === 'above_candidate_limit') return truth.alvo ? 'ambigua' : 'candidatos_falsos';
  if (a.resolution === 'homonym') return right ? 'ambigua' : 'candidatos_falsos';
  if (LINKED.has(a.resolution)) {
    // DEC-40: a call written in a decorator is right only as `decorates`, and `decorates` is
    // right only for a truth that says so (`relacao: decora`).
    const decora = truth.relacao === 'decora';
    if (decora !== (a.relation === 'decorates')) return 'link_falso';
    const built = a.targets.length === 1 && INSTANTIATED.has(a.targets[0].kind);
    if (!decora && built && a.relation !== 'instantiates') return 'link_falso';
    return shown.length === 1 && right ? 'correta' : 'link_falso';
  }
  throw new Error(`resolução desconhecida: ${a.resolution}`);
}

/** Step 4 (RD-130): the certainty the answer gives (`certainty`, `out_of_project`) or, when absent (before
 *  step 4), the one its resolution meant: a settled resolution is full, a homonym dashed, no candidate and above
 *  the limit a gap. A dashed link is right when the truth is among its candidates (`ambigua`); a full link to
 *  OUT_OF_PROJECT is right only against a truth `externo` (`fora_certa`, RD-62). A full link to the project is
 *  judged as before (DEC-40 included). */
function certaintyOf(a) {
  if (a.certainty) return a.certainty;
  if (a.resolution === 'no_candidate_in_project' || a.resolution === 'above_candidate_limit') return 'gap';
  if (a.resolution === 'homonym') return 'dashed';
  if (LINKED.has(a.resolution)) return 'full';
  throw new Error(`resolução desconhecida: ${a.resolution}`);
}
/** Step 5f2 (RD-241): the slice of a gap above the limit. A truth `ambigua` is of the project with at least one body
 *  of it, and `mixed` when it also has one from outside. A body is of the project when the path it is written with,
 *  `Name (path:line)`, is one of the project's `files` (`L.projectFiles`): the form alone does not say it. */
function aboveLimit(truth, files) {
  const inside = (truth.ambigua ?? []).filter(t => files.has(/ \(([^()]+):\d+\)$/.exec(t)?.[1])).length;
  return { category: truth.alvo || inside ? ABOVE.project : ABOVE.outside, mixed: inside > 0 && inside < truth.ambigua.length };
}
function classify(a, truth, files) {
  const cert = certaintyOf(a), shown = a.targets.map(show);
  if (cert === 'full' && a.out_of_project) return truth.externo ? 'fora_certa' : 'link_falso';
  if (cert === 'gap') return a.resolution === 'above_candidate_limit' ? aboveLimit(truth, files).category : 'sem_candidato';
  if (cert === 'dashed') {
    const any = truth.ambigua ? truth.ambigua.some(t => shown.includes(t)) : truth.alvo && shown.includes(truth.alvo);
    return any ? 'ambigua' : 'candidatos_falsos';
  }
  return classifyBefore4({ ...a, resolution: LINKED.has(a.resolution) ? a.resolution : 'chosen' }, truth);
}

/** Step 4: how the rules before it read an answer: a call out of the project was `no_candidate_in_project`
 *  (a dashed `unique` keeps its resolution, read as linked, as it was). */
const before4 = a => a.out_of_project ? { ...a, resolution: 'no_candidate_in_project', targets: [] } : a;

/** The rule before DEC-40 (step 2.3a), frozen: the gate classifies every call by both and
 *  reports where they differ, which is the proof that DEC-40 keeps the baseline's verdict. */
function classifyBefore40(a, truth) {
  const shown = a.targets.map(show);
  if (truth.ambigua) {
    const any = truth.ambigua.some(t => shown.includes(t));
    if (a.resolution === 'no_candidate_in_project') return 'sem_candidato';
    if (a.resolution === 'above_candidate_limit') return 'ambigua';
    if (a.resolution === 'homonym') return any ? 'ambigua' : 'candidatos_falsos';
    return 'link_falso';
  }
  const right = truth.alvo && shown.includes(truth.alvo);
  if (a.resolution === 'no_candidate_in_project') return 'sem_candidato';
  if (a.resolution === 'above_candidate_limit') return truth.alvo ? 'ambigua' : 'candidatos_falsos';
  if (a.resolution === 'homonym') return right ? 'ambigua' : 'candidatos_falsos';
  if (LINKED.has(a.resolution)) {
    const built = a.targets.length === 1 && INSTANTIATED.has(a.targets[0].kind);
    if (built && a.relation !== 'instantiates') return 'link_falso';
    return shown.length === 1 && right ? 'correta' : 'link_falso';
  }
  throw new Error(`resolução desconhecida: ${a.resolution}`);
}

/** Part E: one asserted call. A truth `ambigua` (DEC-43, V3 of 2.4b) lists the bodies that may run: a
 *  homonym with one of them is suspect, as it is ambiguous in the sample; a single link is wrong. */
function classifyFactCall(a, truth) {
  if (!a || ['no_candidate_in_project', 'above_candidate_limit'].includes(a.resolution)) return 'nao_depende';
  const shown = a.targets.map(show), right = truth.ambigua ? truth.ambigua.some(t => shown.includes(t)) : truth.alvo && shown.includes(truth.alvo);
  const dashed = a.resolution === 'homonym' || a.certainty === 'dashed';
  if (a.certainty === 'full' && a.out_of_project) return truth.externo ? 'correto' : 'errado';
  if (truth.ambigua && !dashed) return 'errado';
  if (dashed) return right ? 'suspeito' : 'errado';
  return shown.length === 1 && right ? 'correto' : 'errado';
}
const WORST = ['nao_depende', 'correto', 'suspeito', 'errado'];

/** What /api/calls answers for each call of `owner`, with its text and line. */
async function callsOf(api, key, run, G, owner) {
  const c = L.readCalls(await api('POST', '/api/calls', { key, run, node: owner, depth: 1, chosen: {} }));
  const by = new Map();
  for (const l of c.links) {
    const o = by.get(l.occurrence) ?? { text: l.text, line: l.evidence.start_line, resolution: l.resolution, candidates: l.candidates, targets: [], relation: l.relation ?? 'calls', certainty: l.certainty, reason: l.reason };
    o.targets.push({ label: G.g.nodes[l.to].label, kind: G.g.nodes[l.to].kind, at: G.where(l.to) }); by.set(l.occurrence, o);
  }
  for (const u of c.unresolved) {
    if (u.reason === 'node_limit') { const o = by.get(u.occurrence) ?? { text: u.text, line: u.evidence.start_line, resolution: u.resolution, candidates: u.candidates, targets: [] };
      o.targets.push({ label: G.g.nodes[u.to].label, kind: G.g.nodes[u.to].kind, at: G.where(u.to) }); by.set(u.occurrence, o); continue; }
    by.set(u.occurrence, { text: u.text, line: u.evidence.start_line, resolution: u.reason, candidates: u.candidates, targets: [] });
  }
  // Step 4 (RD-62, RD-125): out of the project, by the rule.
  for (const o of c.out_of_project ?? []) by.set(o.occurrence, { text: o.text, line: o.evidence.start_line, resolution: 'out_of_project', certainty: o.certainty, out_of_project: true, basis: o.basis, candidates: o.ruled_out.length, targets: [] });
  return [...by.values()];
}

/** The synthetic levels: each project generated afresh with the binary under test. */
async function levels(api, root) {
  const fx = readJson(path.join(FIX, 'niveis.json')), out = [];
  const runs = {};
  for (const p of ['py', 'rs']) {
    // Step 3 (RD-116): a new folder gets a key; the synthetic projects are named by their language.
    const { key } = await api('POST', '/api/project', { root: path.join(__dirname, 'sinteticos', p), key: `sintetico-${p}` });
    const { id: run } = await api('POST', '/api/generate', { key });
    runs[p] = { key, run, G: L.loadGraph(root, key, run) };
  }
  for (const c of fx.casos) {
    const { key, run, G } = runs[c.projeto];
    const owner = Object.keys(G.g.nodes).find(id => G.g.nodes[id].category === 'symbol' && G.g.nodes[id].label === c.dono && G.declared[id]);
    const found = owner && (await callsOf(api, key, run, G, owner)).find(x => x.line === c.linha && matches(x.text, c.texto));
    const now = found ? { resolution: found.resolution, candidates: found.candidates, alvos: found.targets.map(show).sort(), relacao: found.relation ?? null } : null;
    const same = now && now.resolution === c.atual.resolution && now.candidates === c.atual.candidates && JSON.stringify(now.alvos) === JSON.stringify([...c.atual.alvos].sort());
    let estado;
    if (!now) estado = 'ocorrência não encontrada';
    else if (c.alvo.relacao) {
      const linked = now.alvos.length === 1 && now.alvos[0] === c.alvo.alvo && now.resolution !== 'homonym';
      // Step 2.3a: an `instancia` target is reached by a link with `relation: instantiates`.
      if (linked && c.alvo.relacao === 'instancia' && now.relacao === 'instantiates') estado = 'no alvo';
      else estado = (same ? 'igual ao atual' : 'mudou') + (linked ? ' (sai como "chama", fora do alvo)' : '');
    }
    else if (now.alvos.length === 1 && now.alvos[0] === c.alvo.alvo && now.resolution === c.alvo.resolution) estado = c.alvo.passo === 'já correto' ? 'no alvo (já era)' : 'no alvo';
    else estado = same ? 'igual ao atual' : 'mudou';
    out.push({ id: c.id, atual_registrado: c.atual, agora: now, alvo: c.alvo, estado });
  }
  return out;
}

/** Step 2.4d (DEC-46): `/api/used-by` of every symbol of the run. A binary that does not answer by the
 *  rule (no `counts`) is not measured. */
async function usesOf(api, key, run, G) {
  const out = new Map();
  for (const id of Object.keys(G.g.nodes)) {
    if (G.g.nodes[id].category !== 'symbol') continue;
    const u = await api('GET', `/api/used-by?key=${key}&run=${run}&node=${encodeURIComponent(id)}&depth=1`);
    if (!u.counts) return null;
    out.set(id, u);
  }
  return out;
}

/** The invariant, over every symbol's uses and the `/api/calls` answers the gate asked for (`calls`, by
 *  symbol): a link is a use of its target, of its kind; a linked or possible use is a link. */
function invariant(uses, calls) {
  const errors = [];
  const kindOf = l => l.resolution === 'homonym' || l.certainty === 'dashed' ? 'possible' : 'linked';
  const inUses = new Map([...uses].map(([b, u]) => [b, new Map(u.links.filter(l => l.to === b).map(l => [l.occurrence, l]))]));
  let links = 0, back = 0;
  const forward = new Map();
  for (const [a, c] of calls) {
    const mine = new Map();
    forward.set(a, mine);
    const all = [...c.links, ...c.unresolved.filter(u => u.reason === 'node_limit')];
    for (const l of all) for (const b of [l.to, l.runs].filter(Boolean)) {
      links++;
      const kind = kindOf(l), u = inUses.get(b)?.get(l.occurrence);
      mine.set(`${l.occurrence}|${b}`, kind);
      if (!u || u.use !== kind || (u.from !== a && u.via !== a) || (l.relation && u.relation !== l.relation)) errors.push(`ida: ${a} → ${b} (${l.occurrence}), ${u ? `como ${u.use} de ${u.from}` : 'ausente'}`);
    }
  }
  for (const [b, u] of uses) for (const l of u.links) {
    if (l.to !== b || l.use === 'name') continue;
    for (const a of [l.from, l.via].filter(Boolean)) if (forward.has(a)) {
      back++;
      // `runs` is not in a `node_limit` entry.
      const mine = forward.get(a);
      if (mine.get(`${l.occurrence}|${b}`) !== l.use && !(l.instance_of && mine.get(`${l.occurrence}|${l.instance_of}`) === l.use)) errors.push(`volta: ${b} ← ${a} (${l.occurrence}), ${l.use}`);
    }
  }
  return { simbolos: uses.size, simbolos_com_calls: calls.size, links, usos_conferidos: back, excecoes: errors.length, exemplos: errors.slice(0, 10) };
}

/** The sample "who uses B": each use answered against the truth, and each use of the truth against the
 *  answer. Uses are named by `path:line`, with how many times. */
function usesSample(lang, G, uses) {
  const file = path.join(FIX, 'amostra-usos.json');
  if (!fs.existsSync(file) || !uses) return null;
  const at = l => `${l.evidence.path}:${l.evidence.start_line}`;
  const byName = new Map();
  for (const id of uses.keys()) byName.set(`${G.g.nodes[id].label} (${G.where(id)})`, id);
  const mine = readJson(file).simbolos.filter(x => x.projeto === lang);
  if (!mine.length) return null; // the Polar has no sample of uses
  return mine.map(x => {
    const id = byName.get(x.simbolo), u = uses.get(id);
    if (!u) return { id: x.id, estrato: x.estrato, encontrado: false };
    const left = list => { const m = new Map(); for (const p of list) m.set(p, (m.get(p) ?? 0) + 1); return m; };
    const take = (m, k) => { const n = m.get(k) ?? 0; if (!n) return false; m.set(k, n - 1); return true; };
    const usos = left(x.verdade.usos), possiveis = left(x.verdade.possiveis ?? []), nomes = left(x.verdade.so_nome ?? []);
    const r = { id: x.id, estrato: x.estrato, encontrado: true, simbolo: x.simbolo, ligado_certo: 0, ligado_falso: [], possivel_certo: 0, possivel_falso: 0, so_possivel: [], so_lacuna: [], so_nome: 0, nao_aparece: [] };
    const direct = u.links.filter(l => l.to === id);
    for (const l of direct.filter(l => l.use === 'linked')) take(usos, at(l)) ? r.ligado_certo++ : r.ligado_falso.push(at(l));
    for (const l of direct.filter(l => l.use === 'possible')) {
      if (take(possiveis, at(l))) r.possivel_certo++;
      else if (take(usos, at(l))) { r.possivel_certo++; r.so_possivel.push(at(l)); }
      else r.possivel_falso++;
    }
    for (const l of u.above_limit) if (take(usos, at(l)) || take(possiveis, at(l))) r.so_lacuna.push(at(l));
    for (const l of direct.filter(l => l.use === 'name')) if (take(nomes, at(l))) r.so_nome++;
    for (const m of [usos, possiveis, nomes]) for (const [k, n] of m) for (let i = 0; i < n; i++) r.nao_aparece.push(k);
    r.contagens = u.counts;
    return r;
  });
}

/** Population, sample and facts of one real project, on a run generated by the binary under test. */
async function project(ask, root, lang, key, run) {
  const G = L.loadGraph(root, key, run), P = L.pool(G);
  // Every depth-1 answer of the run is kept, for the invariant (step 2.4d).
  const calls = new Map();
  const api = async (method, url, body) => {
    const r = await ask(method, url, body);
    if (url === '/api/calls') L.readCalls(r);
    if (url === '/api/calls' && body.depth === 1) calls.set(body.node, r);
    return r;
  };
  const owners = new Map();
  for (const p of P) (owners.get(p.owner.id) ?? owners.set(p.owner.id, []).get(p.owner.id)).push(p.occ.id);
  const A = await L.answers(api, key, run, G, owners);
  const pop = { total: P.length, por_resolution: {}, por_estrato: {}, metodo_para_funcao: 0 };
  for (const p of P) {
    const a = A.get(p.occ.id);
    pop.por_resolution[a.resolution] = (pop.por_resolution[a.resolution] ?? 0) + 1;
    pop.por_estrato[stratum(a)] = (pop.por_estrato[stratum(a)] ?? 0) + 1;
    if (a.resolution !== 'homonym' && a.targets.length === 1 && a.targets[0].kind === 'function') pop.metodo_para_funcao++;
  }
  const byKey = new Map(P.map(p => [p.key, p]));
  const fx = readJson(path.join(FIX, `amostra-${lang}.json`));
  // Entries outside the population (calls by path, strata added in 2.1): found among every call of
  // the run, and asked for with their owners.
  const outside = fx.chamadas.filter(c => !byKey.has(c.ocorrencia)).map(c => c.ocorrencia);
  if (outside.length) {
    const extra = new Map();
    for (const e of G.g.edges) {
      if (e.kind !== 'observes' || !outside.includes(L.occKey(e.evidence)) || !/call_observed$/.test(G.g.nodes[e.to].kind)) continue;
      byKey.set(L.occKey(e.evidence), { occ: G.g.nodes[e.to], owner: G.g.nodes[e.from] });
      (extra.get(e.from) ?? extra.set(e.from, []).get(e.from)).push(e.to);
    }
    for (const [id, a] of await L.answers(api, key, run, G, extra)) A.set(id, a);
  }
  const files = L.projectFiles(readJson(path.join(root, '.studio', 'projects', key, 'runs', run, 'run.json')).root);
  const all = fx.chamadas.map(c => {
    const p = byKey.get(c.ocorrencia), a = p && A.get(p.occ.id);
    if (!a) return { id: c.id, estrato: c.estrato, categoria: 'ocorrência não encontrada', resposta: null };
    const tag = ({ instantiates: ' [instancia]', decorates: ' [decora]' }[a.relation] ?? '')
      + (a.certainty === 'dashed' ? ` [tracejada${a.reason ? ', ' + a.reason : ''}]` : '') + (a.out_of_project ? ` [fora do projeto, ${a.basis}]` : '');
    return { id: c.id, estrato: c.estrato, parte_c: c.parte_c, categoria: classify(a, c.verdade, files), categoria_antes_do_passo4: classifyBefore4(before4(a), c.verdade), categoria_regra_anterior: classifyBefore40(before4(a), c.verdade),
      resposta: `${a.resolution} (${a.candidates})${a.targets.length && a.resolution !== 'homonym' ? ' → ' + a.targets.map(show).join(' | ') : ''}${tag}`, validada: c.verdade_validada_por, ...(a.resolution === 'above_candidate_limit' && aboveLimit(c.verdade, files).mixed ? { mista: true } : {}) };
  });
  // Step 5f (RD-226): an artifact of the cut (the category differs from the one over the whole project) stays in the
  // fixture and is listed apart: neither the counts nor the rule see it.
  const mark = new Map(fx.chamadas.filter(c => c.artefato_do_recorte).map(c => [c.id, c.artefato_do_recorte]));
  const sample = all.filter(s => !mark.has(s.id));
  const artefatos = all.filter(s => mark.has(s.id)).map(s => ({ id: s.id, estrato: s.estrato, categoria: s.categoria, marca: mark.get(s.id), resposta: s.resposta, ...(s.mista ? { mista: true } : {}) }));
  // DEC-40: the declaration that runs the call (`executor`), when the truth names one: whether its
  // own answer shows the occurrence (step 5d, RD-194: in `out_of_project` too). Recorded; never rejects.
  const executores = [];
  for (const c of fx.chamadas.filter(c => c.verdade.executor)) {
    const p = byKey.get(c.ocorrencia);
    const id = Object.keys(G.g.nodes).find(n => G.g.nodes[n].category === 'symbol' && G.declared[n] && show({ label: G.g.nodes[n].label, at: G.where(n) }) === c.verdade.executor);
    const answer = id && p ? await api('POST', '/api/calls', { key, run, node: id, depth: 1, chosen: {} }) : null;
    const shows = !!answer && [...answer.links, ...answer.unresolved, ...(answer.out_of_project ?? [])].some(x => x.occurrence === p.occ.id);
    executores.push({ id: c.id, executor: c.verdade.executor, dono_no_grafo: p ? `${p.owner.label}` : null, mostra: shows });
  }
  const uses = await usesOf(api, key, run, G);
  // Step 3 (RD-57, RD-115): the fixtures' occKeys as occurrence identities, without collision.
  const ocorrencias = L.occKeyIdentities(G, [[`amostra-${lang}`, fx.chamadas], ['estrato-unique', readJson(path.join(FIX, 'estrato-unique.json')).chamadas]]);
  return { pop, sample, artefatos, estimativa: estimateOf(lang, sample, pop, G), executores, G, A, ocorrencias, usos: uses ? { invariante: invariant(uses, calls), amostra: usesSample(lang, G, uses) } : null };
}

async function facts(api, root, key, run) {
  const G = L.loadGraph(root, key, run);
  const fx = readJson(path.join(FIX, 'fatos.json'));
  const recorded = fs.readFileSync(path.join(root, '.studio', 'projects', key, 'facts.jsonl'), 'utf8').trim().split('\n').map(JSON.parse);
  const out = [];
  for (const f of fx.fatos) {
    const r = recorded.find(x => x.id === f.id);
    if (!r) { out.push({ id: f.id, classificacao: 'fato não encontrado', chamadas: [] }); continue; }
    // The innermost declaration named symbol_name whose span holds the declaration line.
    const owner = Object.keys(G.g.nodes).filter(id => G.g.nodes[id].category === 'symbol' && (G.g.nodes[id].label === r.symbol_name || G.g.nodes[id].label.endsWith('.' + r.symbol_name)))
      .filter(id => G.declared[id]?.path === r.path && G.declared[id].start_line <= r.declaration_line && G.declared[id].end_line >= r.declaration_line)
      .sort((a, b) => (G.declared[a].end_line - G.declared[a].start_line) - (G.declared[b].end_line - G.declared[b].start_line))[0];
    const all = f.chamadas.length && owner ? await callsOf(api, key, run, G, owner) : [];
    const calls = f.chamadas.map(c => {
      const found = all.filter(x => x.line === c.linha && matches(x.text, c.texto));
      const cls = found.length ? found.map(a => classifyFactCall(a, c.verdade)).sort((x, y) => WORST.indexOf(y) - WORST.indexOf(x))[0] : 'ocorrência não encontrada';
      return { linha: c.linha, texto: c.texto, classificacao: cls, resposta: found.map(a => `${a.resolution} (${a.candidates})`).join(', ') };
    });
    const worst = calls.some(c => c.classificacao === 'ocorrência não encontrada') ? 'ocorrência não encontrada'
      : calls.map(c => c.classificacao).sort((x, y) => WORST.indexOf(y) - WORST.indexOf(x))[0] ?? 'nao_depende';
    out.push({ id: f.id, classificacao: worst, chamadas: calls });
  }
  return out;
}

function hashRuns(root, key, runs) {
  return Object.fromEntries(runs.map(r => {
    const lines = [];
    const walk = d => { for (const e of fs.readdirSync(d, { withFileTypes: true })) { const f = path.join(d, e.name); if (e.isDirectory()) walk(f); else lines.push(path.relative(root, f) + ' ' + crypto.createHash('sha256').update(fs.readFileSync(f)).digest('hex')); } };
    walk(path.join(root, '.studio', 'projects', key, 'runs', r));
    return [r, crypto.createHash('sha256').update(lines.sort().join('\n')).digest('hex')];
  }));
}

const count = (rows, field) => { const c = {}; for (const r of rows) c[r[field]] = (c[r[field]] ?? 0) + 1; return c; };

/** Weighted estimate: each stratum's sample proportions times its size in the population. The slices of `ABOVE` (step
 *  5f2) go with the calls of the sample that weighed in them, and are not projected (null) under `MIN_SLICE`. */
function estimate(sample, strata) {
  const est = Object.fromEntries(CATS.map(c => [c, 0])), n_lacunas = Object.fromEntries(Object.values(ABOVE).map(c => [c, 0]));
  for (const [s, n] of Object.entries(strata)) {
    const rows = sample.filter(r => r.estrato === s && CATS.includes(r.categoria));
    if (!rows.length) continue;
    for (const c of CATS) est[c] += n * rows.filter(r => r.categoria === c).length / rows.length;
    for (const c of Object.values(ABOVE)) n_lacunas[c] += rows.filter(r => r.categoria === c).length;
  }
  return { estimativa_populacao: Object.fromEntries(Object.entries(est).map(([k, v]) => [k, n_lacunas[k] < MIN_SLICE ? null : Math.round(v)])), estimativa_n_lacunas: n_lacunas };
}

/** Step 5f (RD-230, RD-234): the Polar's sample was drawn by the strata E1 to E11 over every call of the cut (tests and
 *  plain calls too), not by resolution over the obj.method() population. Their sizes are those of the draw
 *  (docs/reports/passo-05e/dados/amostra-5f.json, `populacao`): the source is frozen, so a call keeps the stratum it was
 *  drawn from. E10 and E11 stay out of the estimate.
 *  Step 5f2 (RD-240): the draw did not see the 7 files the old Python reader did not read (RD-227); the new reader reads
 *  them, and their calls (about 1,067) stay out of the estimate, which counts only the calls outside them (`unread`). */
const STRATA = { polar: { sizes: { E1: 3063, E2: 5420, E3: 494, E4: 389, E5: 3000, E6: 32, E7: 79, E8: 1133, E9: 61, E10: 3464, E11: 1 }, out: ['E10', 'E11'],
  unread: ['polar/kit/http.py', 'polar/models/checkout.py', 'polar/order/export.py', 'polar/order/service.py', 'polar/subscription/export.py', 'polar/worker/_asyncio.py', 'polar/worker/_sqlalchemy.py'],
  why: 'O E10 e o E11 ficam fora (RD-234): no E10, tirados os 12 artefatos do recorte, sobram 3 das 15 sorteadas, todas `fora_certa`, e projetá-las daria por certas as 3.464 chamadas do estrato, quando as 12 que saíram são justamente as que não saem certas no recorte; o E11 fica vazio.' } };

/** The fields of a project's estimate. A project with its own strata (`STRATA`) also says which ones it used and over how
 *  many calls; if the graph no longer has the calls of the draw (outside the files the draw did not see), there is no
 *  estimate. */
function estimateOf(lang, sample, pop, G) {
  const own = STRATA[lang];
  if (!own) return estimate(sample, pop.por_estrato);
  const sum = o => Object.values(o).reduce((a, b) => a + b, 0);
  const used = Object.fromEntries(Object.entries(own.sizes).filter(([s]) => !own.out.includes(s)));
  const calls = G.g.edges.filter(e => e.kind === 'observes' && /call_observed$/.test(G.g.nodes[e.to].kind));
  const unread = new Set(own.unread ?? []), outside = calls.filter(e => !unread.has(e.evidence.path.replace(/\\/g, '/'))).length;
  return { ...(outside === sum(own.sizes) ? estimate(sample, used) : { estimativa_populacao: null }),
    estimativa_estratos: { usados: used, fora: own.out, chamadas_projetadas: sum(used), chamadas_do_sorteio: sum(own.sizes), chamadas_do_grafo: calls.length,
      chamadas_fora_dos_nao_lidos: outside, chamadas_nos_nao_lidos: calls.length - outside, nao_lidos_no_sorteio: [...unread] } };
}

/** The sample's counts over the entries the baseline also has: a stratum added later is not
 *  compared with a baseline that did not measure it. */
function comparable(now, base, lang) {
  const ids = new Set(base.projetos[lang].amostra.map(s => s.id));
  return count(now.projetos[lang].amostra.filter(s => ids.has(s.id)), 'categoria');
}

function gate(now, base) {
  const fail = [];
  for (const lang of Object.keys(LANGS)) {
    if (!now.projetos?.[lang] || !base.projetos?.[lang]) continue;
    const a = comparable(now, base, lang), b = base.projetos[lang].amostra_contagem;
    if ((a.link_falso ?? 0) > (b.link_falso ?? 0)) fail.push(`${LANGS[lang]}: link_falso subiu de ${b.link_falso ?? 0} para ${a.link_falso}`);
    const o = now.projetos[lang].ocorrencias;
    if (o && (o.colisoes || o.sem_identidade || o.fora)) fail.push(`${LANGS[lang]}: identidades das ocorrências das fixtures: ${o.colisoes} colisão(ões), ${o.sem_identidade} sem identidade, ${o.fora} fora de uma chamada só`);
    const prev = now.previsao?.[lang] ?? {}, moved = new Map();
    for (const s of now.projetos[lang].amostra) { const old = base.projetos[lang].amostra.find(x => x.id === s.id); if (old && old.categoria !== s.categoria) moved.set(s.id, [old.categoria, s.categoria]); }
    if (now.previsao) for (const [id, [o, n]] of moved) if (prev[id] !== n) fail.push(`${LANGS[lang]}: ${id} mudou de ${o} para ${n}, fora da previsão${prev[id] ? ` (previsto: ${prev[id]})` : ''}`);
    if (now.previsao) for (const id of Object.keys(prev)) if (!moved.has(id)) fail.push(`${LANGS[lang]}: ${id} previsto para ${prev[id]} e não mudou`);
    const right = c => (c.correta ?? 0) + (c.fora_certa ?? 0);
    const allowed = [...moved].filter(([id, [o]]) => now.previsao && prev[id] && ['correta', 'fora_certa'].includes(o)).length;
    if (right(a) + allowed < right(b)) fail.push(`${LANGS[lang]}: corretas (cheias certas, no projeto ou para fora) caíram de ${right(b)} para ${right(a)}`);
    if (a['ocorrência não encontrada']) fail.push(`${LANGS[lang]}: ${a['ocorrência não encontrada']} chamada(s) da amostra não encontrada(s) no run novo`);
  }
  // Step 2.4d (DEC-46): the invariant, and the sample "who uses B" over what the baseline also has.
  for (const lang of Object.keys(LANGS)) {
    const u = now.projetos?.[lang]?.usos, b = base.projetos?.[lang]?.usos;
    if (!u && b) fail.push(`${LANGS[lang]}: o used_by pela regra não foi medido`);
    if (u?.invariante.excecoes) fail.push(`${LANGS[lang]}: ${u.invariante.excecoes} exceção(ões) na invariante do used_by (${u.invariante.exemplos[0]})`);
    for (const old of b?.amostra ?? []) {
      const x = u?.amostra?.find(x => x.id === old.id);
      if (!x?.encontrado) { if (old.encontrado) fail.push(`${LANGS[lang]}: ${old.id} não encontrado`); continue; }
      if (x.ligado_falso.length > old.ligado_falso.length) fail.push(`${LANGS[lang]}: ${x.id}: uso ligado falso subiu de ${old.ligado_falso.length} para ${x.ligado_falso.length}`);
      if (x.nao_aparece.length > old.nao_aparece.length) fail.push(`${LANGS[lang]}: ${x.id}: uso da verdade sumiu (${x.nao_aparece.join(', ')})`);
    }
  }
  // Step 5f (RD-236): the run just generated has exactly the known diagnostics of the new run (none, without a list;
  // step 5f2, RD-240: a list of its own, apart from the kept edition's).
  for (const [lang, p] of Object.entries(now.projetos ?? {})) {
    const d = p.diagnosticos_do_run_novo;
    if (d) fail.push(`${LANGS[lang]}: diagnósticos do run novo fora da lista do run novo (RD-236, RD-240): ${[...d.a_mais.map(x => `a mais: ${x}`), ...d.a_menos.map(x => `a menos: ${x}`)].join('; ')}`);
  }
  for (const e of now.editions ?? []) if (!e.ok) fail.push(`edition antiga alterada ou não verificada: ${e.projeto}/${e.run} (${e.detalhe})`);
  if (now.studio_original && !now.studio_original.inalterado) fail.push('o .studio original mudou');
  return fail;
}

function report(r, base, fail) {
  const L1 = [];
  const delta = (a, b) => b === undefined ? '' : a === b ? '' : ` (${a > b ? '+' : ''}${a - b})`;
  L1.push(`# Portão de precisão da Fase 2`, '', `Binário: ${typeof r.binario === 'string' ? r.binario : L.binaryLine(r.binario)}. Gerado em ${r.quando}.`, '');
  if (r.projetos) {
    L1.push('## Amostra (contagens reais)', '', `| | ${Object.values(COLUMNS).join(' | ')} | Não encontradas |`, `|---|${CATS.map(() => '---|').join('')}---|`);
    const added = {};
    for (const [lang, p] of Object.entries(r.projetos)) {
      const b = base?.projetos?.[lang]?.amostra_contagem, n = base?.projetos?.[lang] ? base.projetos[lang].amostra.length : p.amostra.length;
      const c = base?.projetos?.[lang] ? comparable(r, base, lang) : p.amostra_contagem;
      if (n < p.amostra.length) added[lang] = p;
      L1.push(`| ${LANGS[lang]} (${n}) | ${CATS.map(k => `${c[k] ?? 0}${delta(c[k] ?? 0, b && (b[k] ?? 0))}`).join(' | ')} | ${c['ocorrência não encontrada'] ?? 0} |`);
    }
    if (Object.keys(added).length) {
      L1.push('', 'A tabela acima compara só as chamadas que a linha de base tem. A amostra inteira, com os estratos novos:', '', `| | ${Object.values(COLUMNS).join(' | ')} | Não encontradas |`, `|---|${CATS.map(() => '---|').join('')}---|`);
      for (const [lang, p] of Object.entries(added)) { const c = p.amostra_contagem; L1.push(`| ${LANGS[lang]} (${p.amostra.length}) | ${CATS.map(k => c[k] ?? 0).join(' | ')} | ${c['ocorrência não encontrada'] ?? 0} |`); }
      for (const [lang, p] of Object.entries(added)) {
        const ids = new Set(base.projetos[lang].amostra.map(s => s.id));
        const byStratum = {};
        for (const s of p.amostra.filter(s => !ids.has(s.id))) (byStratum[s.estrato] ??= []).push(s.categoria);
        for (const [st, cats] of Object.entries(byStratum)) L1.push(`- ${LANGS[lang]}, estrato novo ${st} (${cats.length}): ${Object.entries(count(cats.map(c => ({ c })), 'c')).map(([k, v]) => `${k} ${v}`).join(', ')}`);
      }
    }
    for (const lang of Object.keys(r.projetos)) if (base && !base.projetos?.[lang]) L1.push('', `**${LANGS[lang]}: a linha de base não o tem.** Só medição: a regra do portão não compara nada dele nesta rodada.`);
    // Step 5f2 (RD-241): the gaps above the limit, call by call; an artifact is listed and does not count.
    const gaps = Object.values(r.projetos).flatMap(p => [...p.amostra, ...(p.artefatos ?? []).map(a => ({ ...a, artefato: true }))]).filter(s => Object.values(ABOVE).includes(s.categoria));
    L1.push('', `Lacunas acima do limite na amostra (RD-241): ${gaps.map(s => `${s.id}, ${s.categoria}${s.mista ? ' (**mista**: corpo do projeto e corpo de fora)' : ''}${s.artefato ? ' (artefato, não conta)' : ''}`).join('; ') || 'nenhuma'}.`);
    L1.push('', 'Parte C (as 30 originais, dentro da amostra):', '');
    for (const [lang, p] of Object.entries(r.projetos)) if (Object.keys(p.parte_c_contagem).length) L1.push(`- ${LANGS[lang]}: ${Object.entries(p.parte_c_contagem).map(([k, v]) => `${k} ${v}`).join(', ')}`);
    L1.push('', '## Estimativa para a população (ponderada pelo peso de cada estrato; é **estimativa**, não contagem)', '', `| | População | ${Object.values(COLUMNS).join(' | ')} |`, `|---|---|${CATS.map(() => '---|').join('')}`);
    // Step 5f2: the stratum above the limit is projected by the calls drawn from it on 18/11, most of them answered since.
    const drawn = p => p.estimativa_estratos ? [] : p.amostra.filter(s => s.estrato === 'above_candidate_limit' && CATS.includes(s.categoria));
    const gapsOf = p => p.populacao.por_resolution.above_candidate_limit ?? 0;
    const gapsIn = (p, c) => { const d = drawn(p), n = d.length && Math.round(gapsOf(p) * d.filter(s => s.categoria === c).length / d.length); return n ? ` (~${n} são lacunas acima do limite)` : ''; };
    for (const [lang, p] of Object.entries(r.projetos)) {
      const e = p.estimativa_populacao, x = p.estimativa_estratos;
      L1.push(`| ${LANGS[lang]} | ${x ? `${x.chamadas_projetadas} de ${x.chamadas_do_sorteio} (${Object.keys(x.usados)[0]} a ${Object.keys(x.usados).at(-1)})` : p.populacao.total} | ${e ? CATS.map(c => c in p.estimativa_n_lacunas ? (e[c] === null ? `poucas (${p.estimativa_n_lacunas[c]} na amostra)` : `~${e[c]}, de ${p.estimativa_n_lacunas[c]} na amostra`) : `~${e[c]}${gapsIn(p, c)}`).join(' | ') : `não estimada${' |'.repeat(CATS.length - 1)}`} |`);
    }
    L1.push('', `As duas lacunas acima do limite (RD-241): com menos de ${MIN_SLICE} chamadas da amostra numa fatia, ela não é projetada. O N é o das chamadas que pesam na estimativa.`, '', 'Total real das lacunas acima do limite (contagem, não estimativa; as duas fatias juntas):', '');
    for (const [lang, p] of Object.entries(r.projetos)) L1.push(`- ${LANGS[lang]}: **${gapsOf(p)}** das ${p.populacao.total} chamadas obj.metodo() de produção (sem testes, sem self.m())${p.estimativa_estratos ? `. Não são as chamadas da projeção, que é sobre ${p.estimativa_estratos.chamadas_projetadas} chamadas de todos os tipos, testes inclusive` : ', a mesma população da projeção'}.`);
    for (const [lang, p] of Object.entries(r.projetos)) {
      const wrong = drawn(p).filter(s => !Object.values(ABOVE).includes(s.categoria));
      if (gapsOf(p) && wrong.length) L1.push('', `${LANGS[lang]}: **a estimativa acima conta em outras categorias ~${Math.round(gapsOf(p) * wrong.length / drawn(p).length)} destas ${gapsOf(p)} lacunas.** Ela projeta o estrato pelas chamadas sorteadas nele em 18/11/2026, e ${wrong.length} das ${drawn(p).length} hoje já têm resposta (${wrong.map(s => `${s.id} ${s.categoria}`).join(', ')}). Para as lacunas, vale o total.`);
    }
    for (const [lang, p] of Object.entries(r.projetos)) if (p.estimativa_estratos) {
      const x = p.estimativa_estratos;
      L1.push('', `${LANGS[lang]}: os estratos são os do sorteio (passo 5e), sobre todas as chamadas do projeto, inclusive as dos testes e as de nome simples, e não sobre a população obj.metodo() da tabela abaixo. ${STRATA[lang].why} Nos outros estratos, a proporção é a das chamadas que contam, sem os artefatos.`);
      const naoLidos = x.nao_lidos_no_sorteio?.length ? `fora dos ${x.nao_lidos_no_sorteio.length} arquivos que o sorteio não viu` : '';
      if (!p.estimativa_populacao) L1.push('', `Não estimada: o grafo tem ${x.chamadas_fora_dos_nao_lidos ?? x.chamadas_do_grafo} chamadas${naoLidos ? ' ' + naoLidos : ''}, e o sorteio foi sobre ${x.chamadas_do_sorteio}.`);
      if (x.nao_lidos_no_sorteio?.length) L1.push('', `${LANGS[lang]}: **as ${x.chamadas_nos_nao_lidos} chamadas dos ${x.nao_lidos_no_sorteio.length} arquivos que o leitor de Python não lia no sorteio ficam fora da estimativa** (passo 5f2, RD-240): o sorteio não as viu. A estimativa conta só as ${x.chamadas_fora_dos_nao_lidos} chamadas fora deles (o grafo tem ${x.chamadas_do_grafo}). Os arquivos: ${x.nao_lidos_no_sorteio.map(f => '`' + f + '`').join(', ')}.`);
    }
    for (const [lang, p] of Object.entries(r.projetos)) if (p.artefatos?.length) {
      L1.push('', `## Artefatos do recorte: ${LANGS[lang]} (${p.artefatos.length}; RD-226)`, '', 'A categoria no recorte difere da categoria no projeto inteiro, com a mesma verdade. Não entram nas contagens nem na regra. A marca vale para o código do passo 5h (a regra do `TYPE_CHECKING` e das `@overload`); uma categoria diferente da marca pede a medição do inteiro e a marca atualizada, com a aprovação do usuário.', '', '| Id | Estrato | Grupo | Agora | Na marca (recorte) | Na marca (inteiro) | |', '|---|---|---|---|---|---|---|');
      for (const a of p.artefatos) L1.push(`| ${a.id} | ${a.estrato} | ${a.marca.grupo} | ${a.categoria} | ${a.marca.recorte} | ${a.marca.inteiro} | ${a.categoria === a.marca.recorte ? 'igual à marca' : '**MUDOU**'} |`);
    }
    L1.push('', '## População de chamadas obj.metodo() (contagem real)', '', '| | Total | Sem candidato | Única | Homônimo | Acima do teto | Receptor | Outras | Método → função solta |', '|---|---|---|---|---|---|---|---|---|');
    for (const [lang, p] of Object.entries(r.projetos)) {
      const q = p.populacao.por_resolution, known = ['no_candidate_in_project', 'unique', 'homonym', 'above_candidate_limit', 'receiver'];
      const other = Object.entries(q).filter(([k]) => !known.includes(k)).map(([k, v]) => `${k} ${v}`).join(', ') || '—';
      const b = base?.projetos?.[lang]?.populacao;
      L1.push(`| ${LANGS[lang]} | ${p.populacao.total} | ${q.no_candidate_in_project ?? 0} | ${q.unique ?? 0} | ${q.homonym ?? 0} | ${q.above_candidate_limit ?? 0} | ${q.receiver ?? 0} | ${other} | ${p.populacao.metodo_para_funcao}${delta(p.populacao.metodo_para_funcao, b?.metodo_para_funcao)} |`);
    }
    if (base?.projetos) {
      const changed = [];
      for (const [lang, p] of Object.entries(r.projetos)) for (const s of p.amostra) {
        const old = base.projetos[lang]?.amostra.find(x => x.id === s.id);
        if (old && old.categoria !== s.categoria) changed.push(`- ${s.id}: ${old.categoria} → ${s.categoria} (${s.resposta})`);
      }
      L1.push('', '## Chamadas da amostra que mudaram de categoria', '', ...(changed.length ? changed : ['Nenhuma.']));
    }
  }
  if (r.projetos) {
    const differ = [];
    let all = 0;
    for (const p of Object.values(r.projetos)) for (const s of p.amostra.filter(s => s.categoria_antes_do_passo4)) { all++; if (s.categoria !== s.categoria_antes_do_passo4) differ.push(`- ${s.id}: ${s.categoria_antes_do_passo4} pela regra anterior → ${s.categoria} pela de agora (${s.resposta})`); }
    L1.push('', '## Classificação do passo 4 contra a anterior', '', `Chamadas classificadas pelas duas: ${all}. Com categoria diferente:`, '', ...(differ.length ? differ : ['Nenhuma.']));
  }
  // DEC-40: every call of the sample by the rule before it, and the declaration that runs it.
  if (r.projetos) {
    const differ = [], base40 = [];
    let all = 0;
    for (const [lang, p] of Object.entries(r.projetos)) for (const s of p.amostra.filter(s => s.categoria_regra_anterior)) {
      all++;
      const inBase = !base?.projetos?.[lang] || base.projetos[lang].amostra.some(x => x.id === s.id);
      if (inBase) base40.push(s.id);
      if (s.categoria !== s.categoria_regra_anterior) differ.push(`- ${s.id}${inBase ? ' (na linha de base)' : ''}: ${s.categoria_regra_anterior} pela regra anterior → ${s.categoria} pela de agora (${s.resposta})`);
    }
    L1.push('', '## Regra da DEC-40 contra a anterior', '', `Chamadas classificadas pelas duas regras: ${all}, das quais ${base40.length} estão na linha de base. Com veredito diferente:`, '', ...(differ.length ? differ : ['Nenhuma.']));
    const ex = Object.values(r.projetos).flatMap(p => p.executores ?? []);
    if (ex.length) {
      L1.push('', '## Executor (DEC-40; registrado, não reprova)', '', '| Id | Executor | Dono no grafo | O /api/calls do executor mostra a chamada |', '|---|---|---|---|');
      for (const e of ex) L1.push(`| ${e.id} | ${e.executor} | ${e.dono_no_grafo ?? '—'} | ${e.mostra ? 'sim' : 'não'} |`);
    }
  }
  for (const [lang, p] of Object.entries(r.projetos ?? {})) {
    if (!p.usos) { L1.push('', `## used_by pela regra: ${LANGS[lang]}`, '', 'Não medido: o binário não responde pela regra.'); continue; }
    const v = p.usos.invariante;
    L1.push('', `## used_by pela regra: ${LANGS[lang]}`, '', `Invariante: ${v.simbolos} símbolos no used_by, ${v.simbolos_com_calls} com /api/calls pedido; ${v.links} links na ida, ${v.usos_conferidos} usos na volta, **${v.excecoes} exceções**.`);
    for (const e of v.exemplos) L1.push(`- ${e}`);
    if (p.usos.amostra) {
      L1.push('', '| Id | Estrato | Ligado certo | Ligado falso | Possível certo | Possível falso | Só possível | Só na lacuna | Só por nome | Não aparece |', '|---|---|---|---|---|---|---|---|---|---|');
      for (const a of p.usos.amostra) L1.push(a.encontrado ? `| ${a.id} | ${a.estrato} | ${a.ligado_certo} | ${a.ligado_falso.length} | ${a.possivel_certo} | ${a.possivel_falso} | ${a.so_possivel.length} | ${a.so_lacuna.length} | ${a.so_nome} | ${a.nao_aparece.length} |` : `| ${a.id} | ${a.estrato} | não encontrado | | | | | | | |`);
      const old = base?.projetos?.[lang]?.usos?.amostra;
      L1.push('', old ? 'Comparada com a linha de base, símbolo a símbolo.' : 'A linha de base não tem esta amostra: só registro.');
    }
  }
  L1.push('', '## Níveis N0–N8 (projetos sintéticos)', '', '| Caso | Atual registrado | Agora | Alvo da Fase 2 | Passo | Estado |', '|---|---|---|---|---|---|');
  for (const n of r.niveis) {
    const fmt = a => a ? `${a.resolution} (${a.candidates})` : '—';
    L1.push(`| ${n.id} | ${fmt(n.atual_registrado)} | ${fmt(n.agora)} | ${n.alvo.alvo}${n.alvo.relacao ? ` [${n.alvo.relacao}]` : ` [${n.alvo.resolution}]`} | ${n.alvo.passo} | ${n.estado} |`);
  }
  if (r.fatos) {
    const c = count(r.fatos, 'classificacao'), b = base?.fatos && count(base.fatos, 'classificacao');
    L1.push('', '## Auditoria dos fatos F1–F26 (Parte E)', '', '| Não depende | Correto | Suspeito | Errado | Não encontrado |', '|---|---|---|---|---|',
      `| ${c.nao_depende ?? 0}${delta(c.nao_depende ?? 0, b && (b.nao_depende ?? 0))} | ${c.correto ?? 0}${delta(c.correto ?? 0, b && (b.correto ?? 0))} | ${c.suspeito ?? 0}${delta(c.suspeito ?? 0, b && (b.suspeito ?? 0))} | ${c.errado ?? 0}${delta(c.errado ?? 0, b && (b.errado ?? 0))} | ${(c['fato não encontrado'] ?? 0) + (c['ocorrência não encontrada'] ?? 0)} |`, '');
    for (const k of ['correto', 'suspeito', 'errado']) L1.push(`- ${k}: ${r.fatos.filter(f => f.classificacao === k).map(f => f.id).join(', ') || '—'}`);
  }
  if (r.projetos && Object.values(r.projetos).some(p => p.ocorrencias)) {
    L1.push('', '## Identidades das ocorrências das fixtures (passo 3; RD-57, RD-115)', '', 'Cada `occKey` distinta cai numa chamada só do run novo, com identidade (dono, texto chamado, ordem), e `occKey` distintas têm identidades distintas.', '', '| Projeto | Fixture | Entradas | occKey distintas | Fora de uma chamada só | Sem identidade | Colisões | occKey repetida na fixture |', '|---|---|---|---|---|---|---|---|');
    for (const [lang, p] of Object.entries(r.projetos)) for (const [name, f] of Object.entries(p.ocorrencias?.fixtures ?? {}))
      L1.push(`| ${LANGS[lang]} | ${name} | ${f.entradas} | ${f.occkeys} | ${f.fora.length} | ${f.sem_identidade.length} | ${f.colisoes.length} | ${f.repetidas_na_fixture.join('; ') || '—'} |`);
    for (const p of Object.values(r.projetos)) for (const f of Object.values(p.ocorrencias?.fixtures ?? {})) for (const x of [...f.fora, ...f.sem_identidade, ...f.colisoes]) L1.push(`- ${x}`);
  }
  if (r.editions) {
    L1.push('', '## Editions antigas e .studio original', '');
    for (const e of r.editions) L1.push(`- ${e.projeto}/${e.run}: ${e.ok ? 'verify-graph ok, arquivos iguais' : 'FALHOU: ' + e.detalhe}; grafo do run novo ${e.grafo_novo_igual ? 'igual' : 'diferente'} ao antigo`);
    for (const e of r.editions) if (e.ok && e.diagnosticos) L1.push('', `${e.projeto}/${e.run}: o \`verify-graph\` confere com o código 2, pelos ${e.diagnosticos.length} diagnósticos da lista da edição guardada, e só por eles (RD-227, RD-236, RD-240):`, '', ...e.diagnosticos.map(x => `- \`${x}\``), '');
    for (const [lang, p] of Object.entries(r.projetos ?? {})) { const d = p.diagnosticos_do_run_novo; L1.push(`- ${LANGS[lang]}, diagnósticos do run novo: ${d ? `**diferentes da lista do run novo** (a mais: ${d.a_mais.join(', ') || '—'}; a menos: ${d.a_menos.join(', ') || '—'}); reprova` : 'os da lista do run novo (nenhum, se o projeto não tem lista)'}`); }
    L1.push(`- .studio original: ${r.studio_original.inalterado ? 'inalterado' : 'MUDOU'} (${Object.entries(r.studio_original.depois).map(([k, v]) => `${k}: ${v.files} arquivos, ${v.sha256.slice(0, 12)}…`).join('; ')})`);
  }
  L1.push('', '## Regra do portão', '', 'Reprova se, em qualquer dos projetos (menos nos artefatos do recorte, que não contam; passo 5f, RD-226): link_falso aumentar; as cheias certas (corretas, no projeto ou para fora: correta + fora_certa; passo 4, RD-130) diminuírem; com `--previsao` (a exceção de um passo, aprovada pelo usuário), uma chamada mudar de categoria fora da previsão ou uma prevista não mudar, e aí as cheias certas só caem pelas previstas; uma chamada da amostra sumir do run novo; houver exceção na invariante do used_by (2.4d); um uso ligado falso aumentar ou um uso da verdade sumir na amostra de usos que a linha de base tem; uma edition antiga falhar no verify-graph (o código 2, "confere, com diagnósticos", passa só no Polar e só com exatamente os da lista da edição guardada; passo 5f, RD-236) ou mudar; o run novo tiver um diagnóstico a mais, a menos ou de outro tipo que os da lista do run novo (nenhum, se o projeto não tem lista; RD-236; as duas listas desde o passo 5f2, RD-240); o .studio original mudar; ou, desde o passo 3, uma `occKey` das fixtures não cair numa chamada só com identidade, ou duas `occKey` distintas terem a mesma identidade. candidatos_falsos, ambíguas, as lacunas acima do limite (RD-241), a população, os níveis e a auditoria dos fatos são registrados com a variação. Uma exceção só vale com justificativa caso a caso e aprovação do usuário.', '');
  if (base) L1.push(fail.length ? `**REPROVADO**\n\n${fail.map(f => `- ${f}`).join('\n')}` : '**APROVADO** contra a linha de base.');
  else L1.push('Sem `--base`: só medição, sem decisão.');
  return L1.join('\n') + '\n';
}

if (require.main !== module) module.exports = { gate, report, classify, aboveLimit, estimate, estimateOf }; // a test calls the rule itself
else (async () => {
  const opt = L.parseArgs(process.argv.slice(2));
  const bin = path.resolve(opt.bin ?? path.join(L.REPO, 'target/release'));
  const exe = n => path.join(bin, process.platform === 'win32' ? n + '.exe' : n);
  // Built first when it is this repository's target/release; the hash of what is measured goes in the report.
  const result = { binario: L.prepareBinaries(bin), quando: new Date().toISOString() };
  // The lock (step 2.4, Q1): the measure must come from the same compiled sources as an earlier one
  // (the Parada 2's), whatever the binary's hash.
  if (typeof opt.fontes === 'string' && result.binario.fontes?.sha256 !== opt.fontes) {
    console.error(`recusado: as fontes compiladas (${result.binario.fontes?.sha256 ?? 'desconhecidas'}) não são as esperadas (${opt.fontes})`);
    process.exit(2);
  }
  if (opt['so-sinteticos']) {
    const root = fs.mkdtempSync(path.join(os.tmpdir(), 'librarian-precisao-'));
    fs.mkdirSync(path.join(root, '.studio', 'projects'), { recursive: true });
    const s = await L.startStudio(bin, root);
    try { result.niveis = await levels(s.api, root); } finally { s.stop(); }
  } else {
    if (!opt.studio) throw new Error('uso: --studio <pasta .studio> [--bin <dir>] [--saida <dir>] [--base <json>]  (ou --so-sinteticos)');
    const studio = path.resolve(opt.studio);
    // `--refs hc=<key>/<run>,rt=<key>/<run>`: other reference runs (step 3: the rehearsal of the migration on a copy).
    const given = typeof opt.refs === 'string' ? Object.fromEntries(opt.refs.split(',').map(x => x.split('='))) : {};
    const refs = Object.fromEntries(Object.entries({ ...L.DEFAULTS, ...given }).map(([lang, s]) => [lang, s.split('/')]));
    // The run generated now must come from the same source as the reference run.
    for (const [lang, [key, run]] of Object.entries(refs)) {
      const rec = readJson(path.join(studio, 'projects', key, 'runs', run, 'run.json'));
      const head = L.gitHead(rec.root);
      if (head !== rec.git.head) throw new Error(`${key}: o projeto em ${rec.root} está em ${head}, e o run de referência em ${rec.git.head}`);
    }
    const keys = Object.values(refs).map(([k]) => k);
    await L.withStudio({ studio, bin, keys }, async ({ api, root, before }) => {
      const oldRuns = Object.fromEntries(keys.map(k => [k, fs.readdirSync(path.join(root, '.studio', 'projects', k, 'runs'))]));
      const hashesBefore = Object.fromEntries(keys.map(k => [k, hashRuns(root, k, oldRuns[k])]));
      result.projetos = {}; result.editions = [];
      // Step 5f2 (RD-240): two lists, the kept edition's and the new run's; an older file with one list is refused.
      const known = readJson(path.join(__dirname, 'diagnosticos-conhecidos.json'));
      if (!known.edicao_guardada || !known.run_novo) throw new Error('diagnosticos-conhecidos.json sem as duas listas (edicao_guardada e run_novo; RD-240)');
      for (const [lang, [key, run]] of Object.entries(refs)) {
        const fresh = await api('POST', '/api/generate', { key });
        const old = readJson(path.join(root, '.studio', 'projects', key, 'runs', run, 'run.json'));
        process.stderr.write(`${key}: run novo ${fresh.id}; medindo...\n`);
        const { pop, sample, artefatos, estimativa, executores, usos, ocorrencias } = await project(api, root, lang, key, fresh.id);
        result.projetos[lang] = { run_novo: fresh.id, grafo_novo_igual_ao_de_referencia: fresh.graph_sha256 === old.graph_sha256, populacao: pop,
          amostra_contagem: count(sample, 'categoria'), parte_c_contagem: count(sample.filter(s => s.parte_c), 'categoria'), ...estimativa, amostra: sample, ...(artefatos.length ? { artefatos } : {}), executores, usos, ocorrencias };
        const diag = L.newRunDiagnostics(root, key, fresh.id, known.run_novo[lang]);
        if (diag) result.projetos[lang].diagnosticos_do_run_novo = diag;
        if (lang === 'hc') result.fatos = await facts(api, root, key, fresh.id);
        for (const r of oldRuns[key]) {
          const dir = path.join(root, '.studio', 'projects', key, 'runs', r);
          const { ok, detalhe, diagnosticos } = L.verifyGraph(exe('librarian_ingest'), dir, known.edicao_guardada[lang]);
          result.editions.push({ projeto: key, run: r, ok, detalhe, ...(diagnosticos?.length ? { diagnosticos } : {}), grafo_novo_igual: fresh.graph_sha256 === readJson(path.join(dir, 'run.json')).graph_sha256 });
        }
      }
      process.stderr.write('níveis N0–N8...\n');
      result.niveis = await levels(api, root);
      const hashesAfter = Object.fromEntries(keys.map(k => [k, hashRuns(root, k, oldRuns[k])]));
      for (const e of result.editions) if (hashesBefore[e.projeto][e.run] !== hashesAfter[e.projeto][e.run]) { e.ok = false; e.detalhe += ' arquivos do run antigo mudaram durante a medição'; }
      result.studio_original = { antes: before };
    });
    // withStudio already refused a changed original; record what it found.
    result.studio_original.depois = Object.fromEntries(keys.map(k => [k, L.hashProject(studio, k)]));
    result.studio_original.inalterado = keys.every(k => result.studio_original.depois[k].sha256 === result.studio_original.antes[k].sha256);
  }
  const base = opt.base ? readJson(path.resolve(opt.base)) : null;
  if (typeof opt.previsao === 'string') result.previsao = readJson(path.resolve(opt.previsao));
  const fail = base ? gate(result, base) : [];
  const text = report(result, base, fail);
  const out = path.resolve(opt.saida ?? path.join(os.tmpdir(), 'librarian-precisao-relatorio'));
  fs.mkdirSync(out, { recursive: true });
  fs.writeFileSync(path.join(out, 'resultado.json'), JSON.stringify(result, null, 1) + '\n');
  fs.writeFileSync(path.join(out, 'relatorio.md'), text);
  if (opt['gravar-base']) {
    // The forecast (`--previsao`, step 4) is input of one step, not part of the baseline.
    const { quando, binario, previsao, ...stable } = result;
    fs.writeFileSync(path.resolve(opt['gravar-base']), JSON.stringify(stable, null, 1) + '\n');
  }
  process.stdout.write(text);
  process.stderr.write(`resultado e relatório em ${out}\n`);
  process.exit(base && fail.length ? 1 : 0);
})().catch(e => { console.error(e.message); process.exit(2); });
