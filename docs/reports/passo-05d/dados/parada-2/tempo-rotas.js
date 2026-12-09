// Passo 5d, Parada 2: o tempo e o tamanho de /api/calls e /api/used-by (profundidade 1) de cada símbolo,
// com o binário de BIN, sobre a cópia da .studio da Parada 1. Método do 5b (docs/reports/passo-05b/parada-2.md, 4.2).
// Uso: BIN=<librarian_studio.exe> node tempo-rotas.js <raiz da cópia> [limite do Healthchecks]
const fs = require('fs');
const L = require('C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/lib.js');
const RUNS = { healthchecks: '20261209-133407', raytracer: '20261209-133416' };
(async () => {
  const root = process.argv[2], lim = Number(process.argv[3] || 300);
  const s = await L.startStudio(process.env.BIN, root);
  const out = {};
  try {
    for (const [key, run] of Object.entries(RUNS)) {
      const g = JSON.parse(fs.readFileSync(`${root}/.studio/projects/${key}/runs/${run}/graph-v2.json`, 'utf8'));
      const syms = Object.entries(g.nodes).filter(([, n]) => n.category === 'symbol').map(([id]) => id).slice(0, key === 'healthchecks' ? lim : 1e9);
      const r = { simbolos: syms.length, pedidos: 2 * syms.length, calls_bytes: 0, used_by_bytes: 0, links: 0, unresolved: 0, out_of_project: 0, used_by_links: 0 };
      const t = Date.now();
      for (const id of syms) {
        const c = await s.api('POST', '/api/calls', { key, run, node: id, depth: 1, chosen: {} });
        r.calls_bytes += Buffer.byteLength(JSON.stringify(c));
        r.links += c.links.length; r.unresolved += c.unresolved.length; r.out_of_project += c.out_of_project.length;
        const u = await s.api('GET', `/api/used-by?key=${key}&run=${run}&node=${encodeURIComponent(id)}&depth=1`);
        r.used_by_bytes += Buffer.byteLength(JSON.stringify(u)); r.used_by_links += u.links.length;
      }
      r.ms = Date.now() - t;
      out[key] = r;
    }
  } finally { s.stop(); }
  console.log(JSON.stringify(out));
})().catch(e => { console.error(e); process.exit(1); });
