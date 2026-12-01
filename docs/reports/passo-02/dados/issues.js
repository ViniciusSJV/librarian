// The page's texts for the claims check's refusals (the ISSUES table of index.html), with the code in
// UPPER_SNAKE as the catalog names it, and the codes the page has no text for.
// Use: node docs/reports/passo-02/dados/issues.js crates/librarian-studio/web/index.html
const fs = require('fs');
const lines = fs.readFileSync(process.argv[2], 'utf8').split('\n');
const start = lines.findIndex(l => l.startsWith('const ISSUES = {'));
const end = lines.findIndex((l, i) => i > start && l.startsWith('};'));
if (start < 0 || end < 0) throw new Error('ISSUES table not found');
let code = null;
const found = [];
for (let i = start + 1; i < end; i++) {
  const m = lines[i].match(/^ {2}([a-z_]+): \{/);
  if (m) code = m[1];
  const e = lines[i].match(/^\s+en: \['([^']*)'/);
  if (e && code) { found.push(code); console.log(`${i + 1} ${code.toUpperCase()} | ${e[1]}`); code = null; }
}
console.log(`${found.length} codes with a text, lines ${start + 1}-${end + 1}`);
