// RD-196: o DYNAMIC_ACCESS sai quando a resposta é "para fora" ou lacuna (graph/v2.rs:661 e :672).
// Ele só sumiria se uma chamada a getattr/setattr/hasattr/delattr virasse ligação. Compara base e final.
const fs = require('fs');
const dir = process.argv[2];
const load = f => new Map(fs.readFileSync(`${dir}/med/${f}`, 'utf8').trim().split('\n').map(l => JSON.parse(l)).map(r => [r.occ + '|' + r.observer, r]));
const base = load('hc-base.jsonl'), fin = load('hc-final.jsonl');
const kind = a => a.out ? 'out' : a.unresolved ? 'gap' : 'link';
const tally = {};
const sample = Object.keys([...base.values()][0]);
for (const [k, b] of base) {
  const name = (b.text ?? b.label ?? '').split('(')[0].trim();
  if (!['getattr', 'setattr', 'hasattr', 'delattr'].includes(name)) continue;
  const f = fin.get(k);
  const t = `${name}: ${kind(b.a)} -> ${f ? kind(f.a) : 'SUMIU'}`;
  tally[t] = (tally[t] ?? 0) + 1;
}
console.log('campos:', sample.join(','));
console.log(tally);
