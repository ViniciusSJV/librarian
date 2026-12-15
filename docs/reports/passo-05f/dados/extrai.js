// Passo 5f, sessão de validação: a parte mecânica das fichas (spec-05f, item 2), para as 201 da amostra do 5e.
// Só lê: a amostra (docs/reports/passo-05e/dados/amostra-5f.json), o clone do Polar, o grafo e a edição do recorte,
// o medidor do recorte e o do inteiro (passo-05e/final3) e a edição do inteiro. Não escreve nada fora de <saida>.
//
// Uso: node extrai.js <server> <run do recorte> <run do inteiro> <final3> <saida.json>
//   <run …>: a pasta do run (com graph-v2.json e edition/).
//
// Para cada chamada: o id PL-NNN (a ordem da amostra), a ocorrência inteira (os bytes da occKey), o trecho do fonte
// com a linha marcada, o dono (o nó que observa a ocorrência no grafo do recorte), os alvos do recorte como o portão
// os mostra (Rótulo (caminho:start_line), lib.js:87 e portao.js:28) a partir dos ids do medidor, os do inteiro pelo
// id do alvo (RD-226; não pelo rótulo), a classe e as bases em volta (leitura do texto, não do grafo) e as marcas
// de "fonte obrigatório" (RD-231) e dos arquivos não lidos (RD-227).
'use strict';
const fs = require('fs'), path = require('path');
const [SERVER, RUN_R, RUN_I, FINAL3, OUT] = process.argv.slice(2);
const REPO = path.resolve(__dirname, '../../../..');
const jsonl = f => fs.readFileSync(f, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l));
const amostra = JSON.parse(fs.readFileSync(path.join(REPO, 'docs/reports/passo-05e/dados/amostra-5f.json'), 'utf8')).chamadas;
const as47 = JSON.parse(fs.readFileSync(path.join(REPO, 'docs/reports/documentacao-5f/dados/as47.json'), 'utf8')).as47;

// ---- the source ----
const cache = new Map();
const file = p => { if (!cache.has(p)) { const b = fs.readFileSync(path.join(SERVER, p)); const st = [0]; for (let i = 0; i < b.length; i++) if (b[i] === 10) st.push(i + 1); cache.set(p, { b, st, lines: b.toString('utf8').split('\n').map(l => l.replace(/\r$/, '')) }); } return cache.get(p); };
const lineOf = (p, byte) => { const s = file(p).st; let lo = 0, hi = s.length - 1; while (lo < hi) { const m = (lo + hi + 1) >> 1; if (s[m] <= byte) lo = m; else hi = m - 1; } return lo + 1; };
const indent = l => l.match(/^\s*/)[0].length;

/** The enclosing `def` and `class` blocks of a line, read from the text by indentation (a reading, not the graph). */
function around(p, line) {
  const L = file(p).lines; let lim = indent(L[line - 1]); const out = [];
  for (let i = line - 2; i >= 0 && lim > 0; i--) {
    // A line that closes a bracket (the ") -> None:" of a header) or a decorator is not a block start.
    const l = L[i]; if (!l.trim() || /^[#)\]}@]/.test(l.trim()) || indent(l) >= lim) continue;
    const m = /^\s*(async\s+def|def|class)\s+(\w+)/.exec(l);
    if (m) {
      let head = l.trim(), j = i; // a header may span lines: up to the ':' that closes it
      while (!/\)\s*(->.*)?:\s*(#.*)?$|^\s*class\s+\w+\s*:/.test(L[j]) && j < i + 25 && j + 1 < L.length) { j++; head += ' ' + L[j].trim(); }
      out.push({ kind: m[1].includes('def') ? 'def' : 'class', name: m[2], line: i + 1, head: head.slice(0, 300) });
    }
    lim = Math.min(lim, indent(l));
  }
  return out;
}

// ---- the recorte: graph (owner, where) ----
process.stderr.write('lendo o grafo do recorte...\n');
const G = JSON.parse(fs.readFileSync(path.join(RUN_R, 'graph-v2.json'), 'utf8'));
const declared = {}, owner = new Map();
for (const e of G.edges) {
  if (e.kind === 'declares') declared[e.to] = e.evidence;
  else if (e.kind === 'observes' && /call_observed$/.test(G.nodes[e.to].kind)) {
    const k = `${e.evidence.path}@${e.evidence.start_byte}-${e.evidence.end_byte}`;
    (owner.get(k) ?? owner.set(k, []).get(k)).push({ owner: G.nodes[e.from].label, owner_kind: G.nodes[e.from].kind, occ: e.to, label: G.nodes[e.to].label });
  }
}
const whereR = id => declared[id] ? `${declared[id].path}:${declared[id].start_line}` : '?';
const showR = id => `${G.nodes[id]?.label} (${whereR(id)})`;

// ---- the measurers (pd2 = recorte, pt = inteiro), by occKey ----
const byKey = f => { const m = new Map(); for (const x of jsonl(f)) m.set(`${x.path.replace(/\\/g, '/')}@${x.start}-${x.end}`, x); return m; };
process.stderr.write('lendo os medidores...\n');
const PD2 = byKey(path.join(FINAL3, 'pd2.jsonl')), PT = byKey(path.join(FINAL3, 'pt.jsonl'));

// ---- the inteiro: the edition, so a target id gives its path and line ----
const srcI = new Map(jsonl(path.join(RUN_I, 'edition', 'sources.jsonl')).map(s => [s.id, s.path]));
const symI = new Map(jsonl(path.join(RUN_I, 'edition', 'symbols.jsonl')).map(s => [s.id, s]));
const showI = t => { const s = symI.get(t.id); const m = /:(\d+):(\d+)$/.exec(t.id); const p = s && srcI.get(s.source_id); return `${t.label} (${p ? `${p}:${lineOf(p, +m[1])}` : '?'})`; };

// ---- the unread files (RD-227; documentação 5f, seção 3) ----
const NAO_LIDOS = ['polar/order/service.py', 'polar/worker/_sqlalchemy.py', 'polar/models/checkout.py', 'polar/kit/http.py', 'polar/order/export.py', 'polar/subscription/export.py', 'polar/worker/_asyncio.py'];

const out = [];
amostra.forEach((x, i) => {
  const id = `PL-${String(i + 1).padStart(3, '0')}`;
  const [p, span] = x.occKey.split('@'); const [s, e] = span.split('-').map(Number);
  const f = file(p), l1 = lineOf(p, s), l2 = lineOf(p, Math.max(s, e - 1));
  const occText = f.b.subarray(s, e).toString('utf8');
  const from = Math.max(1, l1 - 8), to = Math.min(f.lines.length, l2 + 2);
  const trecho = []; for (let n = from; n <= to; n++) trecho.push(`${n === l1 ? '>' : n >= l1 && n <= l2 ? '|' : ' '}${String(n).padStart(5)}  ${f.lines[n - 1]}`);
  const o = owner.get(x.occKey) ?? [];
  const r = PD2.get(x.occKey), t = PT.get(x.occKey);
  const libR = r ? (r.a.targets ?? []).map(tt => showR(tt.id)) : null;
  const libI = t ? (t.a.targets ?? []).map(showI) : null;
  const motivos = [];
  if (x.estrato === 'E1' || x.estrato === 'E7') motivos.push(x.estrato);
  if (x.difere_do_inteiro) motivos.push('das 47');
  const my = x.mypy?.alvos ?? [];
  if (!x.mypy || !my.length) motivos.push('mypy sem alvo');
  else {
    const libSet = x.librarian.classe === 'fora' ? null : new Set(x.librarian.alvos);
    const myExt = my.every(a => a.startsWith('ext:'));
    const concorda = x.librarian.classe === 'fora' ? myExt
      : x.librarian.classe === 'cheia' ? (my.length === libSet.size && my.every(a => libSet.has(a)))
      : my.every(a => libSet.has(a)); // tracejada ou lacuna: o alvo do mypy entre as candidatas
    if (!concorda) motivos.push('Librarian e mypy discordam');
  }
  const naoLido = (x.mypy?.fullnames ?? []).some(n => /^polar\.(order\.service|worker\._sqlalchemy|models\.checkout|kit\.http|order\.export|subscription\.export|worker\._asyncio)\./.test(n))
    || /SQLAlchemyMiddleware\.get\(|^order_service\./.test(x.texto);
  const a47 = as47.find(a => a.onde === x.onde && a.estrato === x.estrato);
  out.push({
    id, estrato: x.estrato, occKey: x.occKey, onde: x.onde, texto: x.texto, forma: x.forma,
    ocorrencia: { linhas: [l1, l2], texto: occText, kind: r?.kind ?? null, no_grafo: o.map(z => z.label) },
    dono: o.length === 1 ? o[0].owner : o.map(z => z.owner), dono_kind: o[0]?.owner_kind ?? null,
    trecho, em_volta: around(p, l1),
    librarian: { ...x.librarian, alvos_pelo_grafo: libR, alvos_kind: r ? (r.a.targets ?? []).map(tt => G.nodes[tt.id]?.kind ?? null) : null, candidates: r?.d?.candidates ?? null, ch: r?.ch ?? null, alvos_iguais: libR ? JSON.stringify(libR) === JSON.stringify(x.librarian.alvos) : null },
    mypy: x.mypy,
    inteiro: { ...x.inteiro, alvos_com_local: libI, alvos_kind: t ? (t.a.targets ?? []).map(tt => symI.get(tt.id)?.kind ?? null) : null, candidates: t?.d?.candidates ?? null },
    difere_do_inteiro: x.difere_do_inteiro, difere_em: x.difere_em, grupo_47: a47 ? a47.grupo.trim() : null,
    obrigatorio: motivos.length > 0, motivos, nao_lido: naoLido,
  });
});
fs.writeFileSync(OUT, JSON.stringify(out, null, 1));
const c = (f) => out.reduce((o, z) => (o[f(z)] = (o[f(z)] || 0) + 1, o), {});
console.log(JSON.stringify({ chamadas: out.length, sem_dono: out.filter(z => !z.dono || (Array.isArray(z.dono) && z.dono.length !== 1)).map(z => z.id), sem_medidor_recorte: out.filter(z => !z.librarian.alvos_pelo_grafo).map(z => z.id), alvos_diferentes_da_amostra: out.filter(z => z.librarian.alvos_iguais === false).map(z => z.id), obrigatorias: out.filter(z => z.obrigatorio).length, por_estrato_obrig: c(z => `${z.estrato} ${z.obrigatorio ? 'obrig' : 'livre'}`), nao_lidos: out.filter(z => z.nao_lido).map(z => z.id + ' ' + z.onde), das47: out.filter(z => z.difere_do_inteiro).length, grupos47: c(z => z.grupo_47 ?? '-') }, null, 1));
