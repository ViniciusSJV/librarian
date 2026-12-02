// Forecast of each sample call under the proposed rule; the categories by the proposed classification.
const fs = require('fs');
const F = 'C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/fixtures/';
const base = require('C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/linha-de-base.json');
const OUT_DISCARD = d => d && (d === 'cadeia' || d === 'tipo' || /^escopo \(havia candidatas\): (py_import_outside|py_alias_outside|py_builtin_or_unbound|rs_unbound|rs_use_outside)$/.test(d));
const opt = { formaImport: process.argv.includes('--forma-import'), semCandidatas: process.argv.includes('--sem-candidatas') };
const outDiscard = d => OUT_DISCARD(d) || (opt.formaImport && d === 'forma (receptor importado de fora)') || (opt.semCandidatas && /^escopo \(nenhum nome igual\): (py_import_outside|py_builtin_or_unbound|rs_unbound|rs_use_outside)$/.test(d));
/** The proposed classification: certainty first (read, or derived from the resolution as today), then the truth. */
function classify(a, truth) {
  const cert = a.certainty ?? (a.resolution === 'no_candidate_in_project' ? 'gap' : a.resolution === 'above_candidate_limit' ? 'gap_limit' : a.resolution === 'homonym' ? 'dashed' : 'full');
  const shown = a.targets;
  if (cert === 'full' && a.out) return truth.externo ? 'fora_certa' : 'link_falso';
  if (truth.ambigua) {
    if (cert === 'gap') return 'sem_candidato';
    if (cert === 'gap_limit') return 'ambigua';
    if (cert === 'dashed') return truth.ambigua.some(t => shown.includes(t)) ? 'ambigua' : 'candidatos_falsos';
    return 'link_falso';
  }
  const right = truth.alvo && shown.includes(truth.alvo);
  if (cert === 'gap') return 'sem_candidato';
  if (cert === 'gap_limit') return truth.alvo ? 'ambigua' : 'candidatos_falsos';
  if (cert === 'dashed') return right ? 'ambigua' : 'candidatos_falsos';
  return a.fullCategory; // a full link to the project: as today (DEC-40 included), unchanged by this step
}
const out = {};
for (const l of ['hc', 'rt']) {
  const rows = new Map(JSON.parse(fs.readFileSync(`${__dirname}/rows-${l}.json`)).map(r => [r.k, r]));
  const fx = JSON.parse(fs.readFileSync(F + `amostra-${l}.json`)).chamadas;
  const changes = [], counts = {};
  for (const c of fx) {
    const r = rows.get(c.ocorrencia), old = base.projetos[l].amostra.find(x => x.id === c.id);
    if (!r) { changes.push(`${c.id}: NAO ACHADA`); continue; }
    const today = { resolution: r.ans.resolution, targets: r.targets, fullCategory: old.categoria };
    const todayCat = classify(today, c.verdade);
    let next = { ...today }, motivo = '';
    if (r.ans.resolution === 'unique' && r.why === 'unique_name') { next = { ...today, certainty: 'dashed' }; motivo = (!r.callerTest && r.targetMarks[0]) ? 'TEST_ONLY_CANDIDATE' : 'SINGLE_SAME_NAME_CANDIDATE'; }
    else if (r.ans.resolution === 'unique') motivo = `cheia, rótulo ${({ unique_import: 'import', unique_module: 'import', unique_scope: 'scope', unique_type: 'type' })[r.why]}`;
    if (r.ans.resolution === 'no_candidate_in_project' && outDiscard(r.descarte)) { next = { ...today, certainty: 'full', out: true }; motivo = `cheia para fora (${r.descarte})`; }
    const nextCat = classify(next, c.verdade);
    counts[nextCat] = (counts[nextCat] ?? 0) + 1;
    if (todayCat !== old.categoria) changes.push(`${c.id}: HOJE DIFERE DA BASE ${old.categoria} vs ${todayCat}`);
    if (nextCat !== old.categoria) changes.push(`| ${c.id} | ${c.local} | \`${c.texto.slice(0, 50)}\` | ${old.resposta} | ${old.categoria} → **${nextCat}** | ${motivo} | ${JSON.stringify(c.verdade).slice(0, 70)} |`);
    else if (motivo && !motivo.startsWith('cheia, rótulo')) changes.push(`(mesma categoria) ${c.id} ${old.categoria} ${motivo}`);
  }
  out[l] = { counts, base: base.projetos[l].amostra_contagem, changes };
}
for (const [l, o] of Object.entries(out)) { console.log(`## ${l}`, JSON.stringify(o.counts), 'base', JSON.stringify(o.base)); for (const c of o.changes) console.log(c); }
