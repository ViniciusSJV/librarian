// SCRATCH (passo 4b, Parada 1, item 5): a sample of the predicted changes outside the validated truth, drawn by
// seed (sha256(SEED | occKey), as RD-119), stratified by the combination of patterns each change needs.
//   node sorteio.js <scratch>
const fs = require('fs'), crypto = require('crypto'), path = require('path');
const S = process.argv[2];
const FIX = 'C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/fixtures';
const SEED = 'passo-4b-parada-1-2026-12-02';
const J = f => JSON.parse(fs.readFileSync(path.join(FIX, f), 'utf8'));
const order = k => crypto.createHash('sha256').update(`${SEED}|${k}`).digest('hex');
// Every call the validated truth names, for the ray tracer: by occKey or by path:line.
const keys = new Set(), lines = new Set();
for (const c of J('amostra-rt.json').chamadas) keys.add(c.ocorrencia);
for (const c of J('estrato-unique.json').chamadas.filter(c => c.projeto === 'rt')) keys.add(c.ocorrencia);
const U = J('amostra-usos.json');
for (const p of U.pares.filter(p => p.projeto === 'rt')) lines.add(p.chamada);
for (const s of U.simbolos.filter(s => s.projeto === 'rt')) for (const l of [...s.verdade.usos, ...(s.verdade.possiveis ?? []), ...(s.verdade.so_nome ?? [])]) lines.add(l);
const calls = new Map(fs.readFileSync(path.join(S, 'calls-rt.jsonl'), 'utf8').trim().split('\n').map(JSON.parse).map(c => [c.observer + '|' + c.occ, c]));
const rows = JSON.parse(fs.readFileSync(path.join(S, 'mudancas-rt.json'), 'utf8')).map(r => {
  const c = calls.get(r.observer + '|' + r.occ);
  const k = `${c.path}@${c.start}-${c.end}`;
  return { ...r, occKey: k, na_verdade: keys.has(k) || lines.has(r.at), estrato: r.padroes.join('+') };
});
const inTruth = rows.filter(r => r.na_verdade), out = rows.filter(r => !r.na_verdade);
const strata = {};
for (const r of out) (strata[r.estrato] ??= []).push(r);
// Size: a stratum of up to 3 whole; above, max(3, 20 %), rounded up.
const sample = [];
for (const [s, list] of Object.entries(strata).sort()) {
  const n = list.length <= 3 ? list.length : Math.max(3, Math.ceil(list.length * 0.2));
  list.sort((a, b) => order(a.occKey).localeCompare(order(b.occKey)));
  sample.push(...list.slice(0, n).map(r => ({ ...r, populacao_do_estrato: list.length })));
}
fs.writeFileSync(path.join(S, 'sorteio.json'), JSON.stringify({ semente: SEED, na_verdade: inTruth.map(r => r.at + ' ' + r.text), fora: out.length, estratos: Object.fromEntries(Object.entries(strata).map(([s, l]) => [s, l.length])), amostra: sample }, null, 1));
console.log('na verdade validada', inTruth.length, '| fora', out.length, '| amostra', sample.length);
console.log(Object.fromEntries(Object.entries(strata).map(([s, l]) => [s, l.length])));
for (const r of inTruth) console.log('VERDADE', r.estrato.padEnd(9), r.at, r.text);
for (const r of sample) console.log('AMOSTRA', r.estrato.padEnd(9), r.at.padEnd(36), r.occKey.padEnd(36), r.text, '->', r.alvo);
