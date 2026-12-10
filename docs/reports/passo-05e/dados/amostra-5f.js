// Passo 5e, Parada 2 (RD-207, RD-209): a amostra do recorte do Polar para o 5f. Sorteia, com semente fixa, pela
// ocorrencia (occKey = path@inicio-fim, RD-119), de cada estrato E1 a E11 (os da secao 9 da documentacao 5e; a regra de
// cada um em `estrato` do tipos5e.js), sobre as respostas do binario final do 5e no recorte gerado de novo. Cada chamada
// vai com a resposta do Librarian, a do gabarito de tipos (o mypy sobre o Polar inteiro) e a do Polar inteiro gerado de
// novo com o mesmo binario (o mesmo arquivo, os mesmos bytes, o mesmo commit). "difere_do_inteiro" e o que o 5f usa
// para marcar o artefato do recorte (RD-209). O 5e sorteia e entrega; a verdade e do 5f (RD-208).
//
// Uso: node amostra-5f.js <recorte-por-chamada.jsonl> <inteiro-medidor.jsonl> <saida.json> <semente>
//   recorte-por-chamada.jsonl: a saida TIPOS5E_POR_CHAMADA do tipos5e.js; inteiro-medidor.jsonl: o medidor no inteiro.
'use strict';
const fs = require('fs');
const [REC, INT, OUT, SEED] = process.argv.slice(2);
const jsonl = f => fs.readFileSync(f, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l));
const N = { E1: 30, E2: 25, E3: 20, E4: 20, E5: 25, E6: 15, E7: 15, E8: 25, E9: 10, E10: 15, E11: 1 };
// mulberry32, como no sorteio do 5d (docs/reports/passo-05d/dados/parada-1/sorteio.js).
function mulberry32(a) { return () => { a |= 0; a = a + 0x6D2B79F5 | 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; }; }
const rnd = mulberry32(Number(SEED));
// Fisher-Yates parcial sobre a populacao ordenada pela occKey (ordem de bytes).
const draw = (pop, n) => { const a = [...pop].sort((x, y) => Buffer.compare(Buffer.from(x.occKey), Buffer.from(y.occKey))); n = Math.min(n, a.length); for (let i = 0; i < n; i++) { const j = i + Math.floor(rnd() * (a.length - i)); [a[i], a[j]] = [a[j], a[i]]; } return a.slice(0, n); };
const classe = x => x.a.out ? 'fora' : x.a.unresolved ? 'lacuna' : ({ full: 'cheia', dashed: 'tracejada', gap: 'lacuna' }[x.a.certainty] ?? '?');
const resumo = x => ({ classe: classe(x), certainty: x.a.certainty, resolution: x.a.resolution, basis: x.a.basis, reason: x.a.reason, gap: x.a.unresolved?.[0] ?? null, out: x.a.out, alvos: (x.a.targets || []).map(t => t.label).sort() });
const rec = jsonl(REC);
const inteiro = new Map();
const repetidas = new Set();
for (const x of jsonl(INT)) { const k = `${x.path.replace(/\\/g, '/')}@${x.start}-${x.end}`; if (inteiro.has(k)) repetidas.add(k); inteiro.set(k, x); }
const pop = {}; for (const r of rec) (pop[r.estrato] ??= []).push(r);
const out = { semente: Number(SEED), gerador: 'mulberry32; Fisher-Yates parcial sobre a populacao de cada estrato ordenada pela occKey; os estratos sorteados na ordem E1 a E11',
  tamanhos: N, populacao: Object.fromEntries(Object.keys(N).map(e => [e, pop[e]?.length ?? 0])), sorteadas: 0, difere_do_inteiro: 0, difere_por: {}, chamadas: [] };
for (const E of Object.keys(N)) {
  for (const r of draw(pop[E] ?? [], N[E])) {
    const y = repetidas.has(r.occKey) ? null : inteiro.get(r.occKey);
    const lib = { classe: r.classe, ...r.librarian, alvos: [...r.librarian.alvos].sort() };
    const int = y ? resumo(y) : null;
    // Os campos em que a resposta do recorte difere da do inteiro (o alvo, a certeza, o motivo...).
    const difere_em = !int ? null : ['classe', 'certainty', 'resolution', 'basis', 'reason', 'gap', 'out'].filter(k => (int[k] ?? null) !== (lib[k] ?? null))
      .concat(JSON.stringify(int.alvos) === JSON.stringify(lib.alvos.map(a => a.replace(/ \([^)]*\)$/, '')).sort()) ? [] : ['alvos']);
    const mesmo = int && difere_em.length === 0;
    const c = { estrato: E, occKey: r.occKey, onde: r.onde, texto: r.texto, forma: r.forma, librarian: lib, mypy: r.mypy, inteiro: int, difere_do_inteiro: int ? !mesmo : null, difere_em, verdade: null };
    if (c.difere_do_inteiro) { out.difere_do_inteiro++; const k = difere_em.includes('alvos') || difere_em.includes('classe') ? 'a classe ou os alvos' : 'so a base ou o motivo'; out.difere_por[k] = (out.difere_por[k] || 0) + 1; }
    out.chamadas.push(c);
  }
}
out.sorteadas = out.chamadas.length;
fs.writeFileSync(OUT, JSON.stringify(out, null, 1) + '\n');
console.log(JSON.stringify({ ...out, chamadas: undefined, por_estrato: Object.fromEntries(Object.keys(N).map(e => [e, out.chamadas.filter(c => c.estrato === e).length])) }, null, 1));
