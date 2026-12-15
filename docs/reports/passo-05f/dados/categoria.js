// Passo 5f: a conta do portão (tools/precisao/portao.js:16-80, copiada sem mudança de regra) sobre a resposta
// gravada na amostra (o medidor do 5e), para dizer a categoria de uma verdade proposta ou validada.
// O portão lê a resposta da API (lib.js:150-170); aqui ela vem do medidor:
//   - "fora" (a.out) é a lista out_of_project da API, linha cheia para fora (RD-123; no Healthchecks, a mesma forma
//     sai fora_certa na linha de base, HC-05), ainda que o medidor grave certainty "dashed";
//   - a relação (DEC-39, DEC-40) não está no medidor: vem da resposta da API (api-201.js, campo `relacoes` de
//     api-201.json), que o adendo da Parada 1 pediu para as 201 (a única diferença era a relação dos decoradores).
//     Sem ela, um alvo único de tipo class é lido como `instantiates` e o resto como `calls`.
'use strict';
const LINKED = new Set(['unique', 'receiver', 'type', 'trait_default', 'import', 'scope', 'chosen']);
const INSTANTIATED = new Set(['class', 'struct', 'variant']);
const show = t => `${t.label} (${t.at})`;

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
    const decora = truth.relacao === 'decora';
    if (decora !== (a.relation === 'decorates')) return 'link_falso';
    const built = a.targets.length === 1 && INSTANTIATED.has(a.targets[0].kind);
    if (!decora && built && a.relation !== 'instantiates') return 'link_falso';
    return shown.length === 1 && right ? 'correta' : 'link_falso';
  }
  throw new Error(`resolução desconhecida: ${a.resolution}`);
}
function certaintyOf(a) {
  if (a.certainty) return a.certainty;
  if (a.resolution === 'no_candidate_in_project' || a.resolution === 'above_candidate_limit') return 'gap';
  if (a.resolution === 'homonym') return 'dashed';
  if (LINKED.has(a.resolution)) return 'full';
  throw new Error(`resolução desconhecida: ${a.resolution}`);
}
function classify(a, truth) {
  const cert = certaintyOf(a), shown = a.targets.map(show);
  if (cert === 'full' && a.out_of_project) return truth.externo ? 'fora_certa' : 'link_falso';
  if (cert === 'gap') return a.resolution === 'above_candidate_limit' ? (truth.ambigua || truth.alvo ? 'ambigua' : 'candidatos_falsos') : 'sem_candidato';
  if (cert === 'dashed') {
    const any = truth.ambigua ? truth.ambigua.some(t => shown.includes(t)) : truth.alvo && shown.includes(truth.alvo);
    return any ? 'ambigua' : 'candidatos_falsos';
  }
  return classifyBefore4({ ...a, resolution: LINKED.has(a.resolution) ? a.resolution : 'chosen' }, truth);
}

const GAP = { NO_CANDIDATE_IN_PROJECT: 'no_candidate_in_project', ABOVE_CANDIDATE_LIMIT: 'above_candidate_limit' };
/** A resposta gravada (recorte: `librarian` da ficha, com `alvos_pelo_grafo` e `alvos_kind`; inteiro: `inteiro`,
 *  com `alvos_com_local`) no formato que o classify lê. `relation`: a da API (`instantiates`, `calls`,
 *  `decorates`), quando há; no inteiro, a do recorte (a mesma ocorrência). */
function answerOf(r, alvos, kinds, relation = null) {
  const targets = (alvos ?? []).map((s, i) => { const m = /^(.*) \((.*)\)$/.exec(s); return { label: m[1], at: m[2], kind: kinds?.[i] ?? null }; });
  if (r.classe === 'fora' || r.out) return { certainty: 'full', out_of_project: true, resolution: 'out_of_project', targets: [] };
  if (r.classe === 'lacuna') return { certainty: 'gap', resolution: GAP[r.gap] ?? r.gap, targets: [] };
  if (r.classe === 'tracejada') return { certainty: 'dashed', resolution: r.resolution, targets };
  const built = targets.length === 1 && INSTANTIATED.has(targets[0].kind);
  return { certainty: 'full', resolution: r.resolution, targets, relation: relation ?? (built ? 'instantiates' : 'calls') };
}
module.exports = { classify, answerOf, show };
