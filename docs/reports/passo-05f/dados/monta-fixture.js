// Passo 5f, Parada 6: monta tools/precisao/fixtures/amostra-polar.json (RD-231) a partir dos lotes preenchidos, e
// confere. A verdade vem da coluna "verdade" do usuário no lote-N.md: `ok` aceita a proposta da ficha
// (notas-lote-N.json); outra coisa é a correção dele, que tem de ser a `correcao` registrada na nota.
//   - A marca de artefato (RD-226): a categoria do portão para a resposta do recorte contra a categoria para a do
//     inteiro, com a mesma verdade; o alvo do inteiro pelo id (caminho:linha). O classify é o do texto do portao.js.
//   - As conferências: as 201 na ordem da amostra-5f; toda occKey numa chamada só do grafo do recorte, sem colisão
//     (L.occKeyIdentities); todo alvo de dentro do projeto existe na edição do inteiro, ou está num arquivo não lido.
// Uso: node --max-old-space-size=8000 monta-fixture.js <fichas.json> <api-201-v2.json> <raiz do recorte, com a .studio>
//        <edition do inteiro> <server> <saida.json> <resumo.json>
// Só lê as .studio. Não sobe o studio.
// Desde o passo 5f2 (Parada 4a, 19/12/2026), as marcas de artefato da fixture vêm do leitor novo e das categorias da
// RD-241, por docs/reports/passo-05f2/dados/marca-fixture.js: rodar este script de novo volta às marcas do 5e.
'use strict';
const fs = require('fs'), path = require('path');
const { answerOf } = require('./categoria');
const L = require('../../../../tools/precisao/lib');
const [FICHAS, API, RAIZ, EDICAO, SERVER, OUT, RESUMO] = process.argv.slice(2);
const json = f => JSON.parse(fs.readFileSync(f, 'utf8')), jsonl = f => fs.readFileSync(f, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l));
const src = fs.readFileSync(path.join(__dirname, '../../../../tools/precisao/portao.js'), 'utf8');
const { classify } = new Function(`${src.slice(src.indexOf('const LINKED'), src.indexOf('\n}\n', src.indexOf('function classify(')) + 3)}; return { classify };`)();
const F = new Map(json(FICHAS).map(x => [x.id, x])), A = new Map(json(API).chamadas.map(x => [x.id, x]));
const AM = json(path.join(__dirname, '../../passo-05e/dados/amostra-5f.json'));
const fail = [];

// 1. The user's columns.
const DATA = { 1: '14/12/2026', 2: '14/12/2026', 3: '15/12/2026', 4: '15/12/2026', 5: '15/12/2026' };
const V = new Map();
for (const n of [1, 2, 3, 4, 5]) {
  const N = json(path.join(__dirname, `notas-lote-${n}.json`)), notes = {};
  for (const g of N.grupos ?? []) for (const id of g.ids) notes[id] = g;
  Object.assign(notes, N.chamadas ?? {});
  const fill = (s, x) => s.replace(/\{(\w+)\}/g, (_, k) => x[k] != null ? String(x[k]).replace(/\s+/g, ' ').trim() : `{${k}}`);
  for (const l of fs.readFileSync(path.join(__dirname, `../lote-${n}.md`), 'utf8').split('\n')) {
    const m = l.match(/^\| \d+ \| (PL-\d+) \| (\*\*F\*\*|—).* \| ([^|]+) \| (fonte|tabela) \|$/);
    if (!m) { if (/^\| \d+ \| PL-/.test(l)) fail.push(`lote ${n}: linha sem as duas colunas: ${l.slice(0, 40)}`); continue; }
    const [, id, ob, verdade, como] = m, note = notes[id], x = F.get(id);
    if (ob !== '—' && como !== 'fonte') fail.push(`${id}: fonte obrigatório conferida pela tabela`);
    let v = note.verdade, j = note.justificativa;
    if (verdade !== 'ok') {
      const c = note.correcao;
      const txt = c && (c.verdade.alvo ?? (c.verdade.externo ? `externo: ${c.verdade.externo}` : `ambígua: ${c.verdade.ambigua.join('; ')}`));
      if (txt !== verdade) { fail.push(`${id}: a correção da tabela (${verdade}) não é a da nota (${txt})`); continue; }
      v = c.verdade; j = c.justificativa;
    } else if (note.correcao) fail.push(`${id}: nota com correção e tabela com ok`);
    if (V.has(id)) fail.push(`${id} em dois lotes`);
    V.set(id, { v, certeza: note.certeza, j: fill(j, x), lote: n, como, grupo: note.grupo_47, corrigida: verdade !== 'ok',
      por: `usuário (${DATA[n]}, lote ${n} do 5f; ${como === 'fonte' ? 'conferido no fonte' : 'extraído pelo agente, conferido pelo usuário sobre a tabela'})` });
  }
}

// 2. The reasons of the artifacts (each group of RD-226; three calls have their own, by the user's decision).
const fora = 'o arquivo do alvo está fora do recorte';
const MOTIVO = {
  G2a: r => `${fora}: lá sai lacuna; no inteiro o alvo existe, e sai ${r === 'correta' ? 'linha cheia' : 'tracejada com ele entre as candidatas'}`,
  G2b: (_, n) => `a verdade é de fora do projeto; no recorte não há nenhum homônimo, e sai lacuna; no inteiro há ${n === 1 ? 'um homônimo errado' : 'homônimos errados'}, e sai tracejada sem a verdade`,
  G4: () => 'a verdade é de fora do projeto; no recorte sai lacuna sem candidata; no inteiro há mais homônimos que o limite, e sai lacuna acima do limite',
  G3: () => `${fora}: no recorte a tracejada só tem homônimos errados; no inteiro a lista é maior e tem o alvo`,
  G1: () => `${fora}: no recorte a tracejada só tem homônimos errados; no inteiro há mais candidatas que o limite, e sai lacuna acima do limite`,
};
const SQL = 'duas causas: o limite de candidatas (no recorte as homônimas cabem, e sai tracejada; no inteiro passam do limite, e sai lacuna acima do limite) e o arquivo do alvo não lido pelo leitor de Python (RD-227): a verdade não está entre as candidatas do recorte, nem no grafo do inteiro';
const PROPRIO = { 'PL-080': SQL, 'PL-084': SQL, 'PL-092': SQL,
  'PL-192': 'a classe do receptor (PaymentRepository, polar/payment/repository.py:28) está fora do recorte, e sai tracejada; no inteiro, linha cheia pelo tipo. O alvo (polar/kit/repository/base.py:243) está nos dois' };

// 3. The calls, in the order of the sample.
const chamadas = [], artefatos = [];
AM.chamadas.forEach((s, i) => {
  const id = `PL-${String(i + 1).padStart(3, '0')}`, x = F.get(id), a = A.get(id), u = V.get(id);
  if (!x || x.occKey !== s.occKey) return fail.push(`${id}: a ficha não é a ${i + 1}ª da amostra-5f`);
  if (!u) return fail.push(`${id}: sem verdade do usuário`);
  const rel = a.relacoes[0] ?? null;
  const rec = classify(answerOf(x.librarian, x.librarian.alvos_pelo_grafo, x.librarian.alvos_kind, rel), u.v);
  const int = classify(answerOf(x.inteiro, x.inteiro.alvos_com_local, x.inteiro.alvos_kind, rel), u.v);
  let art = null;
  if (rec !== int) {
    const g = (u.grupo ?? x.grupo_47 ?? '').trim(); // the note wins: PL-192 was moved by hand (documentacao-5f/parada-1.md, section 2.1)
    if (!g) fail.push(`${id}: artefato fora das 47`);
    art = { grupo: g, recorte: rec, inteiro: int, motivo: PROPRIO[id] ?? MOTIVO[g](int, x.inteiro.alvos_com_local.length) };
    artefatos.push({ id, estrato: x.estrato, local: x.onde, ...art });
  } else if (PROPRIO[id]) fail.push(`${id}: devia ser artefato`);
  if (int === 'link_falso' || rec === 'link_falso') fail.push(`${id}: link_falso (RD-232)`);
  const { alvos_com_local, alvos_kind, alvos, ch, ...inteiro } = x.inteiro;
  chamadas.push({ id, parte_c: false, estrato: x.estrato, ocorrencia: x.occKey, local: x.onde, texto: x.texto, dono: x.dono,
    linha_de_base: { resolution: a.api.out ? 'out_of_project' : a.api.res, candidates: a.candidates_api, alvos: x.librarian.alvos_pelo_grafo },
    verdade: u.v, certeza: u.certeza, justificativa: u.j, verdade_validada_por: u.por, artefato_do_recorte: art,
    registro_5e: { mypy: x.mypy ?? null, inteiro: { ...inteiro, alvos: alvos_com_local } } });
  if (JSON.stringify([...x.librarian.alvos_pelo_grafo].sort()) !== JSON.stringify(a.api.alvos)) fail.push(`${id}: alvos da ficha e da API diferem`);
});
if (V.size !== 201 || chamadas.length !== 201) fail.push(`esperava 201: ${V.size} verdades, ${chamadas.length} chamadas`);

// 4. Every truth inside the project exists in the whole edition, at that line, or is in a file the reader does not read.
const sources = jsonl(path.join(EDICAO, 'sources.jsonl')), byId = new Map(sources.map(s => [s.id, s.path])), lido = new Set(), decl = new Set(), lines = new Map();
const lineAt = (p, byte) => { if (!lines.has(p)) lines.set(p, fs.readFileSync(path.join(SERVER, p))); const b = lines.get(p); let n = 1; for (let i = b.indexOf(10); i !== -1 && i < byte; i = b.indexOf(10, i + 1)) n++; return n; };
const want = new Set(chamadas.flatMap(c => c.verdade.alvo ? [c.verdade.alvo] : c.verdade.ambigua ?? []));
const wantPaths = new Set([...want].map(w => w.match(/\((.*):\d+\)$/)[1]));
for (const s of jsonl(path.join(EDICAO, 'symbols.jsonl'))) {
  const p = byId.get(s.source_id); lido.add(p);
  if (wantPaths.has(p)) decl.add(`${s.qualified_name} (${p}:${lineAt(p, Number(s.id.split(':').at(-2)))})`);
}
const naoLidos = [];
for (const w of want) if (!decl.has(w)) (lido.has(w.match(/\((.*):\d+\)$/)[1]) ? fail : naoLidos).push(w);

// 5. The occKeys on the graph of the cut, with the gate's own function, and the owner of each call.
const G = L.loadGraph(RAIZ, 'polar-d2', '20261210-054244');
const occ = L.occKeyIdentities(G, [['amostra-polar', chamadas]]).fixtures['amostra-polar'];
const dono = new Map(); for (const e of G.g.edges) if (e.kind === 'observes' && /call_observed$/.test(G.g.nodes[e.to].kind)) dono.set(L.occKey(e.evidence), G.g.nodes[e.from].label);
for (const c of chamadas) if (dono.get(c.ocorrencia) !== c.dono) fail.push(`${c.id}: dono ${c.dono}, no grafo ${dono.get(c.ocorrencia)}`);
if (occ.entradas !== 201 || occ.fora.length || occ.sem_identidade.length || occ.colisoes.length) fail.push(`occKey: ${JSON.stringify(occ)}`);

const proj = json(path.join(RAIZ, '.studio/projects/polar-d2/project.json'));
const roots = proj.package_roots, pastas = proj.inputs;
const fixture = { projeto: 'polar-d2',
  fonte: `polarsource/polar @ d15f7e7 (server/); o recorte de ${pastas.length} pastas e as ${roots.length} package_roots da RD-216 (run 20261210-054244, project.json da chave polar-d2)`,
  selecao: `docs/reports/passo-05e/dados/amostra-5f.js, semente ${AM.semente}: 201 chamadas sorteadas do recorte, estratos E1 a E11 (tipos5e.js); PL-001 a PL-201 na ordem da amostra-5f.json. A verdade foi validada pelo usuário no passo 5f contra o fonte inteiro (docs/reports/passo-05f/lote-1.md a lote-5.md). artefato_do_recorte: a categoria do portão muda entre a resposta do recorte e a do Polar inteiro, com a mesma verdade (RD-226); essas não contam no portão. registro_5e: o mypy e a resposta do inteiro no passo 5e, só registro`,
  chamadas };
const tab = {}; for (const c of chamadas) { const x = F.get(c.id), rel = A.get(c.id).relacoes[0] ?? null; const cat = classify(answerOf(x.librarian, x.librarian.alvos_pelo_grafo, x.librarian.alvos_kind, rel), c.verdade); const t = tab[c.estrato] ??= { total: 0, artefatos: 0, conta: {} }; t.total++; if (c.artefato_do_recorte) t.artefatos++; else t.conta[cat] = (t.conta[cat] ?? 0) + 1; }
const soma = {}; for (const t of Object.values(tab)) for (const [k, n] of Object.entries(t.conta)) soma[k] = (soma[k] ?? 0) + n;
const resumo = { falhas: fail, chamadas: chamadas.length, corrigidas: [...V].filter(([, u]) => u.corrigida).map(([k]) => k), como: { fonte: [...V.values()].filter(u => u.como === 'fonte').length, tabela: [...V.values()].filter(u => u.como === 'tabela').length }, certeza: [...V.values()].reduce((o, u) => (o[u.certeza] = (o[u.certeza] ?? 0) + 1, o), {}),
  occKey: { entradas: occ.entradas, distintas: occ.occkeys, fora: occ.fora.length, sem_identidade: occ.sem_identidade.length, colisoes: occ.colisoes.length, repetidas: occ.repetidas_na_fixture },
  alvos_do_projeto: want.size, alvos_em_arquivo_nao_lido: naoLidos, estratos: tab, soma_sem_artefatos: soma, artefatos };
fs.writeFileSync(RESUMO, JSON.stringify(resumo, null, 1) + '\n');
console.log(JSON.stringify({ ...resumo, artefatos: artefatos.length }, null, 1));
if (fail.length) { console.error(`NÃO gravei a fixture: ${fail.length} falha(s)`); process.exit(1); }
fs.writeFileSync(OUT, JSON.stringify(fixture, null, 2) + '\n');
