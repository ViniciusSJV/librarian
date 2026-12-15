// Passo 5f, Parada 7b (RD-236): o caso perigoso no run novo, sem a rodada inteira do portão. Usa o código do portão:
//   - o studio sobre uma cópia da .studio e o /api/generate (L.withStudio), como o portao.js;
//   - L.newRunDiagnostics, a linha que o portao.js chama sobre o run novo, e L.verifyGraph, sobre a edição guardada;
//   - gate() do próprio portao.js, com o resultado.json de uma rodada aprovada: só trocam os dois campos que essas
//     funções produzem. O que não se mede de novo é a população, a amostra e o used_by.
// Os casos: a lista do repositório (aprova); a lista menos um e mais um falso, só para o run novo; e, com a lista do
// repositório intacta, dois runs novos de verdade sobre uma cópia do clone: um arquivo que deixa de ser lido e um dos 7
// que passa a ser lido.
// Uso: node testa-run-novo.js <resultado.json aprovado> <pasta nova para a cópia do clone>
'use strict';
const fs = require('fs'), path = require('path');
const { execFileSync } = require('child_process');
const T = path.join(__dirname, '../../../../tools/precisao');
const L = require(path.join(T, 'lib')), { gate } = require(path.join(T, 'portao'));
const json = f => JSON.parse(fs.readFileSync(f, 'utf8'));
const [RES, CLONE] = process.argv.slice(2);
const known = json(path.join(T, 'diagnosticos-conhecidos.json')).polar, base = json(path.join(T, 'linha-de-base.json'));
const [KEY, RUN] = L.DEFAULTS.polar.split('/'), bin = path.join(L.REPO, 'target/release');
const exe = path.join(bin, process.platform === 'win32' ? 'librarian_ingest.exe' : 'librarian_ingest');
const falso = { code: 'python_parse_error', path: 'polar/auth/service.py' };
let erros = 0;
function caso(nome, espera, root, run, lista) {
  const now = json(RES), antiga = L.verifyGraph(exe, path.join(root, '.studio/projects', KEY, 'runs', RUN), known);
  Object.assign(now.editions.find(e => e.projeto === KEY), antiga);
  const diag = L.newRunDiagnostics(root, KEY, run, lista);
  delete now.projetos.polar.diagnosticos_do_run_novo;
  if (diag) now.projetos.polar.diagnosticos_do_run_novo = diag;
  const fail = gate(now, base), certo = espera ? fail.length === 1 && fail[0].includes('run novo') && fail[0].includes(espera) : !fail.length;
  if (!certo) erros++;
  console.log(`\n== ${nome} (edição guardada: ${antiga.ok ? 'passa' : antiga.detalhe}) [${certo ? 'como esperado' : 'NÃO ESPERADO'}]`);
  console.log(fail.length ? `**REPROVADO**\n\n${fail.map(f => `- ${f}`).join('\n')}` : '**APROVADO** contra a linha de base.');
}
L.withStudio({ studio: path.join(L.REPO, '.studio'), bin, keys: [KEY] }, async ({ api, root }) => {
  const gera = async () => (await api('POST', '/api/generate', { key: KEY })).id;
  const r1 = await gera();
  caso('a lista do repositório', null, root, r1, known);
  caso('a lista menos um', `a mais: python_parse_error ${known.at(-1).path}`, root, r1, known.slice(0, -1));
  caso('a lista mais um falso', `a menos: python_parse_error ${falso.path}`, root, r1, [...known, falso]);
  // Runs novos de verdade, com o fonte mudado numa cópia do clone.
  const pj = path.join(root, '.studio/projects', KEY, 'project.json'), conf = json(pj);
  const top = L.gitHead(conf.root) && execFileSync('git', ['-C', conf.root, 'rev-parse', '--show-toplevel'], { encoding: 'utf8' }).trim();
  fs.cpSync(top, CLONE, { recursive: true }); // a copy: the clone is partial, and `git clone` of it misses blobs
  const server = path.join(CLONE, path.relative(top, conf.root));
  fs.writeFileSync(pj, JSON.stringify({ ...conf, root: server }, null, 2));
  const lido = path.join(server, 'polar/kit/utils.py'), antes = fs.readFileSync(lido);
  fs.appendFileSync(lido, '\ntry:\n    pass\nexcept KeyError, ValueError:\n    pass\n');
  await new Promise(r => setTimeout(r, 1100));
  caso('um arquivo deixa de ser lido (polar/kit/utils.py), com a lista do repositório', 'a mais: python_parse_error polar/kit/utils.py', root, await gera(), known);
  fs.writeFileSync(lido, antes);
  const sete = path.join(server, 'polar/kit/http.py'), txt = fs.readFileSync(sete, 'utf8');
  fs.writeFileSync(sete, txt.replace(/except ([A-Za-z_.]+(?:, *[A-Za-z_.]+)+)( as \w+)?:/g, 'except ($1)$2:'));
  await new Promise(r => setTimeout(r, 1100));
  caso('um dos 7 passa a ser lido (polar/kit/http.py), com a lista do repositório', 'a menos: python_parse_error polar/kit/http.py', root, await gera(), known);
}).then(() => { console.log(`\n${erros ? erros + ' caso(s) fora do esperado' : 'os 5 casos como esperado'}; a .studio original inalterada (withStudio confere)`); process.exit(erros ? 1 : 0); }, e => { console.error(e); process.exit(2); });
