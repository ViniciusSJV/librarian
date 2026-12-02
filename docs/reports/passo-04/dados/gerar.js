// Generates fresh runs of both projects on a copy of .studio with the release studio; keeps the copy.
const L = require('C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/lib.js');
const path = require('path'), fs = require('fs');
(async () => {
  const studio = path.resolve('C:/Users/beatl/Documents/Projetos/librarian/.studio');
  const keys = ['healthchecks', 'raytracer'];
  const before = Object.fromEntries(keys.map(k => [k, L.hashProject(studio, k)]));
  const root = L.copyStudio(studio, keys);
  const s = await L.startStudio(path.resolve('C:/Users/beatl/Documents/Projetos/librarian/target/release'), root);
  const out = { root, runs: {} };
  try { for (const k of keys) { const r = await s.api('POST', '/api/generate', { key: k }); out.runs[k] = { id: r.id, graph_sha256: r.graph_sha256 }; } }
  finally { s.stop(); }
  const after = Object.fromEntries(keys.map(k => [k, L.hashProject(studio, k)]));
  out.original_inalterada = keys.every(k => before[k].sha256 === after[k].sha256);
  out.before = before;
  fs.writeFileSync(process.argv[2], JSON.stringify(out, null, 1));
  console.log(JSON.stringify(out, null, 1));
})().catch(e => { console.error(e); process.exit(1); });
