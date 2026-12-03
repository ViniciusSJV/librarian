// Gera um run novo de cada projeto com o binário dado e imprime o sha256 do graph-v2.json e de cada arquivo da edition.
const fs = require('fs'), path = require('path'), crypto = require('crypto');
const L = require('C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/lib.js');
const [bin, root, rotulo] = process.argv.slice(2);
const sha = f => crypto.createHash('sha256').update(fs.readFileSync(f)).digest('hex');
const walk = d => fs.readdirSync(d, { withFileTypes: true }).flatMap(e => e.isDirectory() ? walk(path.join(d, e.name)) : [path.join(d, e.name)]);
(async () => {
  const s = await L.startStudio(bin, root);
  const out = {};
  try {
    for (const key of ['healthchecks', 'raytracer']) {
      const fresh = await s.api('POST', '/api/generate', { key });
      const dir = path.join(root, '.studio', 'projects', key, 'runs', fresh.id);
      const ed = path.join(dir, 'edition');
      const files = walk(ed).map(f => [path.relative(ed, f).split(path.sep).join('/'), sha(f)]).sort();
      const all = crypto.createHash('sha256').update(files.map(([f, h]) => `${h}  ${f}\n`).join('')).digest('hex');
      out[key] = { run: fresh.id, graph_v2: sha(path.join(dir, 'graph-v2.json')), edition_arquivos: files.length, edition_lista: all, files };
      console.log(rotulo, key, fresh.id, 'graph-v2', out[key].graph_v2, 'edition', files.length, 'arquivos', all);
    }
  } finally { s.stop(); }
  fs.writeFileSync(path.join(__dirname, `gerados-${rotulo}.json`), JSON.stringify(out, null, 1));
})().catch(e => { console.error(e); process.exit(1); });
