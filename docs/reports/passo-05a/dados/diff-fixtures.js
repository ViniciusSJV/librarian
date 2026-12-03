// Step 5a, Parada 2: what changed in each re-recorded JSON fixture, by path, HEAD against the working tree.
//   node docs/reports/passo-05a/dados/diff-fixtures.js <arquivo.json>...   (paths from the repository root)
// For each file: the paths that left (-), that came (+) and whose value changed (~), arrays by index. A value is
// shown cut at 100 characters. Text kept in a JSON string field (a bundle's query held as text) is parsed too.
'use strict';
const { execFileSync } = require('child_process');
const fs = require('fs');

const show = v => { const s = JSON.stringify(v); return s.length > 100 ? s.slice(0, 97) + '...' : s; };
const parse = t => { try { return JSON.parse(t); } catch { return t.split('\n').filter(l => l.trim()).map(l => JSON.parse(l)); } };
const flat = (v, p, out) => {
  if (v && typeof v === 'object') {
    const keys = Object.keys(v);
    if (!keys.length) out.set(p, v);
    for (const k of keys) flat(v[k], Array.isArray(v) ? `${p}[${k}]` : `${p}.${k}`, out);
  } else out.set(p, v);
  return out;
};
for (const f of process.argv.slice(2)) {
  const before = flat(parse(execFileSync('git', ['show', `HEAD:${f}`], { maxBuffer: 1 << 28 }).toString()), '$', new Map());
  const after = flat(parse(fs.readFileSync(f, 'utf8')), '$', new Map());
  console.log(`\n## ${f}`);
  for (const [p, v] of before) if (!after.has(p)) console.log(`- ${p} = ${show(v)}`);
  for (const [p, v] of after) if (!before.has(p)) console.log(`+ ${p} = ${show(v)}`);
  for (const [p, v] of after) if (before.has(p) && JSON.stringify(before.get(p)) !== JSON.stringify(v)) console.log(`~ ${p}: ${show(before.get(p))} -> ${show(v)}`);
}
