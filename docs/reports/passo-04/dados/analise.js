// Step 4, Parada 1: the forecast over the fresh runs (scratch; not part of the repository).
const fs = require('fs'), path = require('path');
const R = 'C:/Users/beatl/AppData/Local/Temp/librarian-precisao-UNTJns/.studio/projects';
const S = __dirname;
const PROJ = { hc: ['healthchecks', '20261202-033008'], rt: ['raytracer', '20261202-033015'] };
const inc = (o, k, n = 1) => { o[k] = (o[k] ?? 0) + n; return o; };

function load(lang) {
  const [key, run] = PROJ[lang];
  const dir = path.join(R, key, 'runs', run);
  const g = JSON.parse(fs.readFileSync(path.join(dir, 'graph-v2.json')));
  const rj = JSON.parse(fs.readFileSync(path.join(dir, 'run.json')));
  const declared = {}, parent = {};
  for (const e of g.edges) { if (e.kind === 'declares') declared[e.to] = e.evidence; else if (e.kind === 'contains') parent[e.to] = e.from; }
  const syms = Object.fromEntries(fs.readFileSync(path.join(dir, 'edition', 'symbols.jsonl'), 'utf8').trim().split('\n').map(l => JSON.parse(l)).map(s => [s.id, s]));
  const rows = fs.readFileSync(path.join(S, `calls-${lang}.jsonl`), 'utf8').trim().split('\n').map(JSON.parse);
  return { g, root: rj.root, declared, parent, syms, calls: rows.filter(r => !r.orphan), orphans: rows.filter(r => r.orphan) };
}

const FILE = /(^|\/)(test_[^/]*\.py|[^/]*_tests?\.py|conftest\.py)$/;
const FOLDER = /(^|\/)tests\//;
/** The proposed mark: today's (name / attribute), then what a marked container passes on, then the file, then the folder. */
function marks(P) {
  const { g, declared, parent, syms, root } = P;
  const srcCache = {};
  const lines = p => srcCache[p] ??= fs.readFileSync(path.join(root, p), 'utf8').split(/\r?\n/);
  const own = {};
  for (const [id, n] of Object.entries(g.nodes)) {
    if (n.category !== 'symbol') continue;
    const s = syms[id], ev = declared[id];
    if (s?.is_test) { own[id] = n.language === 'rust' ? 'attribute' : 'name'; continue; }
    if (n.language === 'rust' && ev) {
      // #[cfg(test)] written on the item: the attribute lines above its declaration, or inside its chunk before the item keyword.
      const L = lines(ev.path);
      let i = ev.start_line - 1, hit = false;
      for (let j = i; j < Math.min(L.length, i + 6); j++) { const t = L[j].trim(); if (/^#\[cfg\((test|all\(test\b)/.test(t)) { hit = true; break; } if (!t.startsWith('#[') && !t.startsWith('//')) break; }
      for (let j = i - 1; !hit && j >= 0; j--) { const t = L[j].trim(); if (/^#\[cfg\((test|all\(test\b)/.test(t)) { hit = true; break; } if (!(t.startsWith('#[') || t.startsWith('///') || t.startsWith('//'))) break; }
      if (hit) own[id] = 'attribute';
    }
  }
  const mark = {};
  const of = id => {
    if (id in mark) return mark[id];
    let m = null;
    if (own[id]) m = { criterion: own[id], how: syms[id]?.is_test ? 'hoje' : 'cfg_test' };
    else if (parent[id] && g.nodes[parent[id]]?.category === 'symbol' && of(parent[id])) m = { criterion: of(parent[id]).criterion, how: 'herdado' };
    else if (declared[id] && FILE.test(declared[id].path)) m = { criterion: 'file', how: 'arquivo' };
    else if (declared[id] && FOLDER.test(declared[id].path)) m = { criterion: 'folder', how: 'pasta' };
    return mark[id] = m;
  };
  for (const id of Object.keys(g.nodes)) if (g.nodes[id].category === 'symbol') of(id);
  return mark;
}

const out = {};
for (const lang of ['hc', 'rt']) {
  const P = load(lang), { g, declared } = P;
  const mark = marks(P);
  const isTest = id => !!mark[id];
  const label = id => g.nodes[id]?.label;
  const where = id => declared[id] ? `${declared[id].path}:${declared[id].start_line}` : '?';
  const o = out[lang] = {};
  // (3) marks
  const m3 = { hoje: {}, novos_por_criterio: {}, novos_por_como: {}, novos_por_kind: {} };
  let syms = 0;
  for (const [id, n] of Object.entries(g.nodes)) {
    if (n.category !== 'symbol') continue; syms++;
    const m = mark[id]; if (!m) continue;
    if (m.how === 'hoje') inc(m3.hoje, m.criterion);
    else { inc(m3.novos_por_criterio, m.criterion); inc(m3.novos_por_como, m.how); inc(m3.novos_por_kind, n.kind); }
  }
  m3.simbolos = syms;
  // the report-06 criterion, to reproduce 469 / 48+6: symbols in test code without today's mark
  const testCode = id => lang === 'hc' ? (declared[id] && (FOLDER.test(declared[id].path) || FILE.test(declared[id].path))) : null;
  if (lang === 'hc') m3.relatorio06_sem_marca = Object.keys(g.nodes).filter(id => g.nodes[id].category === 'symbol' && testCode(id) && !P.syms[id]?.is_test).length;
  m3.novos_fora_de_pasta_ou_arquivo_de_teste = Object.keys(g.nodes).filter(id => mark[id] && mark[id].how !== 'hoje' && declared[id] && !FOLDER.test(declared[id].path) && !FILE.test(declared[id].path)).map(id => `${label(id)} (${where(id)}) ${mark[id].criterion}/${mark[id].how}`);
  m3.fakecurl = Object.keys(g.nodes).filter(id => /FakeCurl/.test(label(id) ?? '')).map(id => `${label(id)} ${JSON.stringify(mark[id])}`);
  o.marca = m3;
  // the answer as calls_from gives it
  const answer = r => {
    if (r.res === 'linked' && r.targets.length === 1) return { resolution: r.how, targets: r.targets };
    if (r.res === 'linked' || r.res === 'homonym' || r.res === 'overrides') return { resolution: 'homonym', targets: r.res === 'homonym' || r.res === 'overrides' ? r.targets : r.targets };
    const unresolved = (r.ambiguous != null && r.res !== 'out_of_chain') ? 'above_candidate_limit' : 'no_candidate_in_project';
    return { resolution: unresolved, targets: [] };
  };
  for (const r of P.calls) { r.ans = answer(r); r.callerTest = isTest(r.observer); r.callerTestToday = !!P.syms[r.observer]?.is_test; }
  // (1) unique
  const U = P.calls.filter(r => r.ans.resolution === 'unique');
  const u = { total: U.length, chamador_producao: 0, chamador_teste: 0, chamador_teste_hoje: 0, por_kind_do_alvo: {}, producao_para_alvo_de_teste: [], teste_para_teste: 0 };
  for (const r of U) {
    const t = r.ans.targets[0];
    r.callerTest ? u.chamador_teste++ : u.chamador_producao++;
    if (r.callerTestToday) u.chamador_teste_hoje++;
    inc(u.por_kind_do_alvo, g.nodes[t].kind);
    if (!r.callerTest && isTest(t)) u.producao_para_alvo_de_teste.push(`${r.path}:${r.line} ${r.text.split('\n')[0].slice(0, 60)} -> ${label(t)} (${where(t)}) [${mark[t].criterion}]`);
    if (r.callerTest && isTest(t)) u.teste_para_teste++;
  }
  o.unique = u;
  // (2) TEST_ONLY on the other full links
  const full = P.calls.filter(r => ['import', 'scope', 'receiver', 'type', 'trait_default'].includes(r.ans.resolution));
  o.cheia_nao_unique = { total: full.length, por_resolution: full.reduce((a, r) => inc(a, r.ans.resolution), {}) };
  o.producao_para_teste_outras_cheias = full.filter(r => !r.callerTest && isTest(r.ans.targets[0])).map(r => `${r.ans.resolution} ${r.path}:${r.line} ${r.text.split('\n')[0].slice(0, 60)} -> ${label(r.ans.targets[0])} (${where(r.ans.targets[0])}) [${mark[r.ans.targets[0]].criterion}]`);
  // (3) discards
  const NC = P.calls.filter(r => r.res === 'no_candidate' || r.res === 'out_of_chain');
  const d = { sem_ligacao_total: NC.length, por_motivo: {}, por_motivo_producao: {}, por_motivo_e_resposta: {} };
  for (const r of NC) {
    let k;
    if (r.res === 'out_of_chain') k = 'cadeia';
    else if (r.why === 'scope') k = (r.all > 0 || r.ambiguous != null ? 'escopo (havia candidatas): ' : 'escopo (nenhum nome igual): ') + r.sub;
    else if (r.why === 'type') k = 'tipo';
    else if (r.why === 'empty') k = r.all > 0 && r.admitted === 0 ? (/^[\w]+$/.test(r.text) ? 'forma (chamada simples)' : (r.cands.every(c => g.nodes[c].kind === 'function' || g.nodes[c].kind === 'class') ? 'forma (x.f() so com funcao)' : 'forma (receptor importado de fora)')) : 'nenhum nome igual';
    else k = 'outro:' + r.why;
    r.descarte = k;
    inc(d.por_motivo, k); if (!r.callerTest) inc(d.por_motivo_producao, k);
    inc(d.por_motivo_e_resposta, `${k} -> ${r.ans.resolution}`);
  }
  o.descartes = d;
  // pool of the gate
  const poolRow = r => r.kind === 'method_call_observed' && /function|method/.test(g.nodes[r.observer].kind) && !(/(^|\/)tests?\/|test_|_test\.|\/benches\//.test(r.path) || label(r.observer).includes('test')) && /^[A-Za-z_][\w.]*\.\w+\(/.test(r.text) && !/^self\.\w+\(/.test(r.text);
  const pool = P.calls.filter(poolRow);
  o.pool = { total: pool.length, unique: pool.filter(r => r.ans.resolution === 'unique').length, descartes: pool.filter(r => r.descarte && r.descarte !== 'nenhum nome igual' && !r.descarte.startsWith('escopo (nenhum nome igual)')).reduce((a, r) => inc(a, r.descarte), {}),
    producao_para_teste: pool.filter(r => r.ans.targets.length === 1 && r.ans.resolution !== 'homonym' && !r.callerTest && isTest(r.ans.targets[0])).length };
  // (4) module level
  const orph = P.orphans;
  const calls = orph.filter(x => /call_observed$/.test(x.kind));
  o.modulo = { ocorrencias_sem_dono: orph.length, por_kind: orph.reduce((a, x) => inc(a, x.kind), {}), chamadas: calls.length, chamadas_com_candidatas: calls.filter(x => x.matches > 0).length,
    por_arquivo: calls.reduce((a, x) => inc(a, x.path), {}), em_arquivo_de_teste: calls.filter(x => FOLDER.test(x.path) || FILE.test(x.path)).length,
    com_candidatas: calls.filter(x => x.matches > 0).map(x => `${x.path}@${x.start}-${x.end} ${x.text.split('\n')[0].slice(0, 70)} (${x.matches})`) };
  fs.writeFileSync(path.join(S, `rows-${lang}.json`), JSON.stringify(P.calls.map(r => ({ k: `${r.path}@${r.start}-${r.end}`, occ: r.occ, line: r.line, ans: r.ans, descarte: r.descarte ?? null, why: r.why, sub: r.sub, ambiguous: r.ambiguous, kind: r.kind, cands: r.cands.length, all: r.all, admitted: r.admitted, callerTest: r.callerTest, callerMark: mark[r.observer] ?? null, targetMarks: r.ans.targets.map(t => mark[t] ?? null), targets: r.ans.targets.map(t => `${label(t)} (${where(t)})`), text: r.text.split('\n')[0] }))));
  fs.writeFileSync(path.join(S, `marks-${lang}.json`), JSON.stringify(Object.entries(mark).filter(([, m]) => m).map(([id, m]) => ({ id, label: label(id), kind: g.nodes[id].kind, at: where(id), ...m }))));
}
fs.writeFileSync(path.join(S, 'previsao.json'), JSON.stringify(out, null, 1));
console.log(JSON.stringify(out, (k, v) => Array.isArray(v) && v.length > 25 ? [...v.slice(0, 25), `... +${v.length - 25}`] : v, 1));
