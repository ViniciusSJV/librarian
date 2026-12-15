// Passo 5f, Parada 1 (adendo): o categoria.js, com a relação da API (api-201.json), lê cada uma das 201 como o
// portão lê a resposta da API: os campos que o classify usa (certeza, out_of_project, resolução, alvos mostrados,
// tipo do alvo único, relação), com o certaintyOf e o show tirados do texto do tools/precisao/portao.js.
// Uso: node confere-categoria.js <fichas.json> <api-201.json>     (sem studio: só os dois arquivos)
'use strict';
const fs = require('fs'), path = require('path');
const { answerOf } = require('./categoria');
const [FICHAS, API] = process.argv.slice(2);
const src = fs.readFileSync(path.join(__dirname, '../../../../tools/precisao/portao.js'), 'utf8');
const from = src.indexOf('const LINKED'), to = src.indexOf('\n}\n', src.indexOf('function classify(')) + 3;
const g = new Function(`${src.slice(from, to)}; return { certaintyOf, show };`)();
const F = new Map(JSON.parse(fs.readFileSync(FICHAS, 'utf8')).map(x => [x.id, x]));
let dif = 0;
for (const r of JSON.parse(fs.readFileSync(API, 'utf8')).chamadas) {
  const x = F.get(r.id), m = answerOf(x.librarian, x.librarian.alvos_pelo_grafo, x.librarian.alvos_kind, r.relacoes[0] ?? null);
  const v = { cert: g.certaintyOf(m), out: !!m.out_of_project, res: m.out_of_project ? 'out' : m.resolution, alvos: m.targets.map(g.show).sort(),
    kind1: m.targets.length === 1 ? m.targets[0].kind : null, rel: g.certaintyOf(m) === 'full' && !m.out_of_project ? (m.relation ?? 'calls') : null };
  if (JSON.stringify(v) !== JSON.stringify(r.api)) { dif++; console.log(r.id, JSON.stringify(v), JSON.stringify(r.api)); }
}
console.log(`chamadas com leitura diferente da API: ${dif}`);
process.exit(dif ? 1 : 0);
