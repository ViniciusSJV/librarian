// Step 3, Parada 1 (read only): each Librarian symbol of a Rust edition and the SCIP definition inside its chunk whose
// descriptor ends with its name, by kind. Reads defs.json from the working folder; writes rows.json there.
//   node match.js <edition dir>
const fs = require('fs');
const E = process.argv[2];
const rd = f => fs.readFileSync(E + '/' + f, 'utf8').trim().split('\n').map(JSON.parse);
const src = Object.fromEntries(rd('sources.jsonl').map(s => [s.id, s]));
const chunks = Object.fromEntries(rd('chunks.jsonl').map(c => [c.id, c]));
const syms = rd('symbols.jsonl');
const D = s => s.split(' ').slice(4).join(' ');
const defs = JSON.parse(fs.readFileSync('defs.json', 'utf8')).filter(d => !d.symbol.startsWith('local '));
const byPath = {};
for (const d of defs) (byPath[d.path] ||= []).push(d);
const esc = s => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const suffix = (k, n) => ({
  function: `(^|/)${n}\\(\\)\\.$`, method: `\\]${n}\\(\\)\\.$`, trait_method: `#${n}\\(\\)\\.$`,
  field: `#${n}\\.$`, variant: `#${n}#$`, module: `(^|/)${n}/$`, const: `(^|/)${n}\\.$`, static: `(^|/)${n}\\.$`,
}[k] || `(^|/)${n}#$`);
const rows = [];
for (const s of syms) {
  const c = chunks[s.chunk_id], p = src[s.source_id].path;
  const re = new RegExp(suffix(s.kind, esc(s.name)));
  const cands = (byPath[p] || []).filter(d => d.line >= c.start_line && d.line <= c.end_line && re.test(D(d.symbol))).sort((a, b) => a.line - b.line);
  rows.push({ path: p, line: c.start_line, start: c.start_byte, kind: s.kind, q: s.qualified_name, name: s.name, scip: cands[0] ? D(cands[0].symbol) : null, scipLine: cands[0] && cands[0].line });
}
fs.writeFileSync('rows.json', JSON.stringify(rows, null, 1));
const k = {};
for (const r of rows) { k[r.kind] = k[r.kind] || [0, 0]; k[r.kind][0]++; if (r.scip) k[r.kind][1]++; }
console.log(k);
for (const r of rows.filter(r => !r.scip && r.kind !== 'impl')) console.log('NO', r.path + ':' + r.line, r.kind, r.q);
// SCIP symbols defined in more than one place
const seen = {};
for (const d of defs) (seen[D(d.symbol)] = seen[D(d.symbol)] || new Set()).add(d.path + ':' + d.line);
const dup = Object.entries(seen).filter(([, v]) => v.size > 1);
console.log('SCIP descriptors defined at more than one place:', dup.length);
for (const [s, v] of dup) console.log('  ', s, v.size, [...v].slice(0, 3).join(' '));
