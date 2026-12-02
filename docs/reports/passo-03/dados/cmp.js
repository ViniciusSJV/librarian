// Step 3, Parada 1 (read only): the proposed Rust identities (ident.js) against the SCIP descriptors of rows.json.
//   RUN=<run dir> node cmp.js   (in the folder holding rows.json)
process.argv = [process.argv[0], 'ident.js', process.env.RUN, 'rust', 'raytracer'];
const log = console.log; console.log = () => {};
const { identity } = require('./ident.js');
console.log = log;
const rows = JSON.parse(require('fs').readFileSync('rows.json', 'utf8'));
const fs = require('fs');
const syms = fs.readFileSync(process.env.RUN + '/edition/symbols.jsonl', 'utf8').trim().split('\n').map(JSON.parse);
const chunks = Object.fromEntries(fs.readFileSync(process.env.RUN + '/edition/chunks.jsonl', 'utf8').trim().split('\n').map(JSON.parse).map(c => [c.id, c]));
let same = 0, diff = [], noScip = 0;
syms.forEach((s, i) => {
  const r = rows[i]; if (r.q !== s.qualified_name) throw new Error('order');
  if (!r.scip) { noScip++; return; }
  const mine = identity.get(s.id).split(' . ')[1].replace(/^`[^`]*`\//, '');
  if (mine === r.scip) same++; else diff.push(`${r.path}:${r.line} ${r.kind} mine=${mine} scip=${r.scip}`);
});
console.log({ same, diff: diff.length, noScip }); diff.forEach(d => console.log(' ', d));
