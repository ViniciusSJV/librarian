const fs = require('fs');
const G = 'C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/gabarito';
let m = fs.readFileSync(G + '/medir.js', 'utf8');
m = m.replace("require('./scip')", `require('${G}/scip')`).replace("require('../lib')", `require('${G}/../lib')`);
const anchor = '  result.projetos[lang] = {\n';
if (!m.includes(anchor)) throw new Error('anchor');
m = m.replace(anchor, "  fs.writeFileSync(path.join(OUT, `lf42-${lang}.json`), JSON.stringify(prod.filter(o => ['link_falso_candidato', 'discorda_polimorfica'].includes(cls.get(o.id).combinado)).map(o => ({ k: `${o.path}@${o.start_byte}-${o.end_byte}`, at: `${o.path}:${o.start_line}`, texto: o.texto.slice(0, 60), res: o.resposta?.resolution }))));\n" + anchor);
fs.writeFileSync(process.argv[2], m);
