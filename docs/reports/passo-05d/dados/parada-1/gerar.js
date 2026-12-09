// Passo 5d, Parada 1: copia os dois projetos da .studio, sobe o studio de `bin` sobre a cópia e gera um run novo
// de cada. Uso: node gerar.js <repo> <bin> <saida.json>
const L = require(process.argv[2] + '/tools/precisao/lib.js'), fs = require('fs');
(async () => {
  const keys = ['healthchecks', 'raytracer'];
  const root = L.copyStudio(process.argv[2] + '/.studio', keys);
  const s = await L.startStudio(process.argv[3], root);
  const out = { root };
  try { for (const k of keys) { const r = await s.api('POST', '/api/generate', { key: k }); out[k] = r.id; process.stderr.write(`${k}: ${r.id}\n`); } }
  finally { s.stop(); }
  fs.writeFileSync(process.argv[4], JSON.stringify(out, null, 1)); console.log(JSON.stringify(out));
})().catch(e => { console.error(e); process.exit(1); });
