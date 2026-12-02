const L = require('C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/lib.js');
const path = require('path');
(async () => {
  const root = 'C:/Users/beatl/AppData/Local/Temp/librarian-precisao-UNTJns';
  const s = await L.startStudio(path.resolve('C:/Users/beatl/Documents/Projetos/librarian/target/release'), root);
  try { for (const p of ['py', 'rs']) { const { key } = await s.api('POST', '/api/project', { root: path.join('C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/sinteticos', p), key: `sintetico-${p}` }); const r = await s.api('POST', '/api/generate', { key }); console.log(key, r.id); } }
  finally { s.stop(); }
})().catch(e => { console.error(e); process.exit(1); });
