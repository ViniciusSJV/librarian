// Step 3, Parada 1 (read only): the definitions of a SCIP index (roles & 1), written to <out.json>.
//   node defs.js <index.scip> <out.json>
const { parse } = require(require('path').join(__dirname, '../../../../tools/precisao/gabarito/scip.js'));
const idx = parse(process.argv[2]);
const out = [];
for (const d of idx.documents) for (const o of d.occurrences) if (o.roles & 1) out.push({ path: d.path, line: o.line + 1, start: o.start, symbol: o.symbol });
require('fs').writeFileSync(process.argv[3], JSON.stringify(out, null, 0));
console.log(out.length, 'definitions,', idx.documents.length, 'docs');
