// Passo 5f2 (RD-241): as duas categorias da lacuna acima do limite, com o código do portão (classify, aboveLimit e
// estimate do portao.js; projectFiles do lib.js). Nenhuma chamada da amostra exercita hoje a fatia de fora nem a mista.
// Não roda no CI (que só roda o cargo test): é prova da P1, para rodar de novo na P3. Leva segundos; não sobe o
// studio nem escreve nada. Precisa dos três projetos no disco e da .studio, como o portão; a raiz de cada run
// tem de ficar dentro do clone do próprio projeto, com o `.git` dele: numa cópia sem `.git` dentro de outro repositório,
// a lista de arquivos seria a do repositório de fora.
// Uso, na raiz: node docs/reports/passo-05f2/dados/testa-categorias.js     (saída 0: tudo como esperado)
'use strict';
const assert = require('assert'), fs = require('fs'), path = require('path');
const T = path.join(__dirname, '../../../../tools/precisao');
const L = require(path.join(T, 'lib')), { classify, aboveLimit, estimate } = require(path.join(T, 'portao'));
const json = f => JSON.parse(fs.readFileSync(f, 'utf8'));
const P = 'lacuna_acima_do_limite_projeto', F = 'lacuna_acima_do_limite_fora';

// 1. A regra, com verdades montadas. `lib` tem caminho e linha, e não é do projeto.
const files = new Set(['a/b.py']);
const ours = 'X.y (a/b.py:1)', lib = 'sqlalchemy: Executable.options (sqlalchemy/sql/base.py:1553)', bare = 'Django: OutputWrapper.write';
const gap = { resolution: 'above_candidate_limit', candidates: 9, targets: [] };
for (const [name, truth, category, mixed] of [
  ['alvo do projeto', { alvo: ours }, P, false],
  ['externo', { externo: bare }, F, false],
  ['ambigua só do projeto', { ambigua: [ours, ours] }, P, false],
  ['ambigua mista, o de fora sem caminho', { ambigua: [ours, bare] }, P, true],
  ['ambigua mista, o de fora com caminho e linha', { ambigua: [ours, lib] }, P, true],
  ['ambigua só de fora, com e sem caminho', { ambigua: [lib, bare] }, F, false],
  ['ambigua só de fora, um só, com caminho e linha', { ambigua: [lib] }, F, false],
]) {
  assert.equal(classify(gap, truth, files), category, name);
  assert.equal(aboveLimit(truth, files).mixed, mixed, name);
  console.log(`ok  ${name}: ${category}${mixed ? ', mista' : ''}`);
}
assert.equal(classify({ ...gap, resolution: 'no_candidate_in_project' }, { alvo: ours }, files), 'sem_candidato');
console.log('ok  sem candidata continua sem_candidato');

// 2. O mínimo de 5 por fatia, e o N só das chamadas de um estrato que pesa.
const rows = (n, estrato = 's') => Array.from({ length: 10 }, (_, i) => ({ estrato, categoria: i < n ? P : 'correta' }));
const four = estimate([...rows(4), ...rows(10, 'fora da conta')], { s: 100 }), five = estimate(rows(5), { s: 100 });
assert.deepEqual([four.estimativa_populacao[P], four.estimativa_n_lacunas[P]], [null, 4]);
assert.deepEqual([five.estimativa_populacao[P], five.estimativa_n_lacunas[P], five.estimativa_populacao[F]], [50, 5, null]);
console.log('ok  4 na amostra não projeta, 5 projeta, e o estrato fora da conta não entra no N');

// 3. Os corpos das verdades `ambigua` de hoje: os que têm a forma `Nome (caminho:linha)` são arquivo do projeto, e a
// declaração está no grafo do run de referência, no mesmo caminho e na mesma linha.
let form = 0, without = [];
for (const [lang, ref] of Object.entries(L.DEFAULTS)) {
  const [key, run] = ref.split('/');
  const tracked = L.projectFiles(json(path.join(L.REPO, '.studio/projects', key, 'runs', run, 'run.json')).root);
  const G = L.loadGraph(L.REPO, key, run), declared = new Set(Object.keys(G.declared).map(id => `${G.g.nodes[id].label} (${G.where(id)})`));
  const truths = json(path.join(T, `fixtures/amostra-${lang}.json`)).chamadas.map(c => [c.id, c.verdade]);
  if (lang === 'hc') for (const f of json(path.join(T, 'fixtures/fatos.json')).fatos) for (const c of f.chamadas) truths.push([f.id, c.verdade]);
  for (const [id, truth] of truths) {
    for (const body of truth.ambigua ?? []) {
      const at = / \(([^()]+):\d+\)$/.exec(body)?.[1];
      if (!at) { without.push(`${id}: ${body}`); continue; }
      form++;
      assert(tracked.has(at), `${id}: ${body} não é arquivo do projeto`);
      assert(declared.has(body), `${id}: ${body} não está declarado no grafo`);
    }
    // The field says the project; the path has to agree.
    if (truth.alvo) assert(tracked.has(/ \(([^()]+):\d+\)$/.exec(truth.alvo)?.[1]), `${id}: o alvo ${truth.alvo} não é arquivo do projeto`);
  }
}
console.log(`ok  ${form} corpos de verdade ambigua com a forma, todos arquivo do projeto e declarados no grafo; sem a forma: ${without.join('; ')}`);
