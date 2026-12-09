// Custo da RD-189: o "quem chama" de ShortHexTimestampSigner.sign/.unsign, com o binário de BIN (pasta).
const fs = require('fs');
const L = require('C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/lib.js');
(async () => {
  const root = process.argv[2], key = 'healthchecks', run = '20261209-133407';
  const g = JSON.parse(fs.readFileSync(`${root}/.studio/projects/${key}/runs/${run}/graph-v2.json`, 'utf8'));
  const ids = Object.entries(g.nodes).filter(([, n]) => n.category === 'symbol' && /^ShortHexTimestampSigner\.(sign|unsign)$/.test(n.label));
  const s = await L.startStudio(process.env.BIN, root);
  const out = {};
  try {
    for (const [id, n] of ids) {
      const u = await s.api('GET', `/api/used-by?key=${key}&run=${run}&node=${encodeURIComponent(id)}&depth=1`);
      out[n.label] = u.links.map(l => `${l.certainty}:${l.resolution}:${l.reason ?? ''} ${l.evidence?.path}:${l.evidence?.start_line} ${l.text}`).sort();
    }
  } finally { s.stop(); }
  for (const [k, v] of Object.entries(out)) { console.log(k, v.length); v.forEach(x => console.log('  ', x)); }
})().catch(e => { console.error(e); process.exit(1); });
