// Cruza os literais do back-end (lits-hoje.json) com arquivos de teste/bateria.
// Uso: node cruza.js <lits.json> <raiz> <arquivo>...
const fs = require('fs');
const [, , litsFile, root, ...files] = process.argv;
const lits = JSON.parse(fs.readFileSync(litsFile));
const BS = String.fromCharCode(92);
// pedacos fixos de cada texto (sem {placeholders}), com 12+ caracteres
const pieces = [];
for (const o of lits) {
  if (o.kind !== 'text') continue;
  const t = o.t.split(BS + 'n').join(' ').split(BS + '"').join('"');
  for (const p of t.split(/\{[^}]*\}/)) {
    const s = p.trim();
    if (s.length >= 12 && /[a-zà-ú]{3}/i.test(s)) pieces.push({ s, src: o.f.replace('crates/', '') + ':' + o.line, lang: o.lang });
  }
}
const codes = ['no_candidate_in_project', 'above_candidate_limit', 'node_limit', 'graph_edge', 'write_not_followed', 'field_without_writer', 'homonym_call', 'homonym_type', 'origin_left_out', 'max_items', 'no_lexical_evidence',
  'parametro', 'anotacao', 'construtor', 'retorno', 'variante', 'propriedade', 'ladder::resolve', 'lacuna_name', 'server_lacuna',
  'quote_mismatch', 'missing_citation', 'inference_not_allowed', 'hypothesis_not_allowed', 'edits_not_allowed', 'patch_not_allowed', 'citation_range_from_quote', 'declaration_citation_added',
  'Portão 1', 'Portão 2', 'H1:', 'H2:', 'H3:', 'H4:'];
for (const f of files) {
  const txt = fs.readFileSync(root + '/' + f, 'utf8');
  const lines = txt.split('\n');
  const hits = [];
  for (const p of pieces) {
    const i = lines.findIndex(l => l.includes(p.s));
    if (i >= 0) hits.push(`  ${f.split('/').pop()}:${i + 1} <- ${p.src} [${p.lang}] "${p.s.slice(0, 70)}"`);
  }
  for (const c of codes) {
    lines.forEach((l, i) => { if (l.includes(c)) hits.push(`  ${f.split('/').pop()}:${i + 1} code ${c}: ${l.trim().slice(0, 130)}`); });
  }
  console.log(`== ${f} (${hits.length})`);
  for (const h of [...new Set(hits)]) console.log(h);
}
