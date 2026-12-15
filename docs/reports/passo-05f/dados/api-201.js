// Passo 5f, Parada 1 (adendo): a resposta da API para as 201, como o portão a pede e a lê, contra a resposta do
// medidor que o categoria.js lê.
//   - Copia a .studio do recorte (lib.js copyStudio; a original só é lida, e o hash dela é conferido antes e depois),
//     sobe o studio do <bin> sobre a cópia (startStudio) e pede o /api/calls de cada dono, com depth 1 e chosen {},
//     pelo L.answers (o mesmo código do portão, que passa pelo readCalls). As respostas cruas ficam guardadas por um
//     invólucro do `api`, para dizer em que lista cada ocorrência cai.
//   - A categoria pela conta do portão: o classify tirado do texto do tools/precisao/portao.js (não a cópia do
//     categoria.js), com a proposta do lote como verdade onde há proposta.
//   - Compara, chamada a chamada, os campos que o classify lê (certeza, out_of_project, resolução, alvos mostrados,
//     tipo do alvo único, relação). Se forem iguais, a categoria é a mesma para qualquer verdade.
// Não apaga a cópia: imprime o caminho, para listar e apagar à mão.
//
// Uso: node api-201.js <.studio do recorte> <bin> <fichas.json> <saida.json> [notas-lote-N.json ...]
'use strict';
const fs = require('fs'), path = require('path');
const L = require('../../../../tools/precisao/lib');
const { answerOf } = require('./categoria');
const [STUDIO, BIN, FICHAS, OUT, ...NOTAS] = process.argv.slice(2);
const KEY = 'polar-d2', RUN = '20261210-054244';

// The gate's own classify, from its text (portao.js: from `const LINKED` to the end of `classify`).
const src = fs.readFileSync(path.join(L.REPO, 'tools/precisao/portao.js'), 'utf8');
const from = src.indexOf('const LINKED'), to = src.indexOf('\n}\n', src.indexOf('function classify(')) + 3;
const gate = new Function(`${src.slice(from, to)}; return { classify, certaintyOf, show };`)();

const F = JSON.parse(fs.readFileSync(FICHAS, 'utf8'));
const truth = {};
for (const f of NOTAS) {
  const N = JSON.parse(fs.readFileSync(f, 'utf8'));
  for (const g of N.grupos ?? []) for (const id of g.ids) truth[id] = { v: g.verdade };
  for (const [id, n] of Object.entries(N.chamadas ?? {})) truth[id] = { v: n.verdade };
}

(async () => {
  const before = L.hashProject(STUDIO, KEY);
  const root = L.copyStudio(STUDIO, [KEY]);
  console.error(`cópia: ${root}`);
  const s = await L.startStudio(BIN, root);
  const raw = new Map(); // owner -> the /api/calls answer after readCalls (readCalls changes it in place)
  const api = async (m, p, body) => { const r = await s.api(m, p, body); if (p === '/api/calls') raw.set(body.node, r); return r; };
  const t0 = Date.now();
  let out;
  try {
    const G = L.loadGraph(root, KEY, RUN);
    const occ = new Map();
    for (const e of G.g.edges) if (e.kind === 'observes' && /call_observed$/.test(G.g.nodes[e.to].kind)) occ.set(L.occKey(e.evidence), { owner: e.from, occ: e.to });
    const owners = new Map();
    for (const x of F) { const o = occ.get(x.occKey); (owners.get(o.owner) ?? owners.set(o.owner, []).get(o.owner)).push(o.occ); }
    const A = await L.answers(api, KEY, RUN, G, owners);
    const rows = [];
    for (const x of F) {
      const o = occ.get(x.occKey), a = A.get(o.occ), c = raw.get(o.owner);
      const lists = [];
      if ((c.out_of_project ?? []).some(y => y.occurrence === o.occ)) lists.push('out_of_project');
      const ls = c.links.filter(y => y.occurrence === o.occ);
      if (ls.length) lists.push(`links(${ls.length})`);
      const un = c.unresolved.filter(y => y.occurrence === o.occ);
      for (const u of un) lists.push(`unresolved:${u.reason}`);
      const m = answerOf(x.librarian, x.librarian.alvos_pelo_grafo, x.librarian.alvos_kind); // sem a relação da API: o que o medidor sozinho dá
      // What the classify reads, on both sides.
      const view = y => ({ cert: gate.certaintyOf(y), out: !!y.out_of_project, res: y.out_of_project ? 'out' : y.resolution,
        alvos: y.targets.map(gate.show).sort(), kind1: y.targets.length === 1 ? y.targets[0].kind : null, rel: gate.certaintyOf(y) === 'full' && !y.out_of_project ? (y.relation ?? 'calls') : null });
      const va = view(a), vm = view(m);
      const dif = Object.keys(va).filter(k => JSON.stringify(va[k]) !== JSON.stringify(vm[k]));
      const t = truth[x.id]?.v;
      rows.push({ id: x.id, estrato: x.estrato, onde: x.onde, listas: lists, candidates_api: a.candidates ?? null, candidates_medidor: x.librarian.candidates, relacoes: [...new Set(ls.map(y => y.relation ?? null))], api: va, medidor: vm, difere_em: dif,
        categoria_api: t ? gate.classify(a, t) : null, categoria_categoria_js: t ? gate.classify(m, t) : null });
    }
    out = { binario: BIN, fontes: L.sourceHash(), studio_original: STUDIO, hash_antes: before, run: RUN, donos: owners.size, segundos: Math.round((Date.now() - t0) / 1000), chamadas: rows };
  } finally { s.stop(); }
  const after = L.hashProject(STUDIO, KEY);
  out.hash_depois = after; out.original_igual = after.sha256 === before.sha256; out.copia = root;
  fs.writeFileSync(OUT, JSON.stringify(out, null, 1));
  const R = out.chamadas, cnt = f => R.reduce((o, r) => (o[f(r)] = (o[f(r)] || 0) + 1, o), {});
  console.log(JSON.stringify({ fontes: out.fontes, donos: out.donos, segundos: out.segundos, original_igual: out.original_igual, hash: after.sha256.slice(0, 12),
    listas: cnt(r => `${r.estrato} ${r.listas.join('+')} rel=${r.relacoes.join('/')}`),
    diferem: R.filter(r => r.difere_em.length).map(r => `${r.id} ${r.difere_em.join(',')} api=${JSON.stringify(r.api)} med=${JSON.stringify(r.medidor)}`),
    categoria_diferente: R.filter(r => r.categoria_api !== r.categoria_categoria_js).map(r => `${r.id} api=${r.categoria_api} js=${r.categoria_categoria_js}`),
    categorias_lote: cnt(r => r.categoria_api ? `${r.estrato} ${r.categoria_api}` : '-') }, null, 1));
})().catch(e => { console.error(e); process.exit(2); });
