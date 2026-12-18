// Passo 5f2, Parada 2 (RD-236, RD-240): as duas listas de diagnosticos conhecidos, sem a rodada inteira do portao.
// Versao do docs/reports/passo-05f/dados/testa-run-novo.js para as duas listas. Usa o codigo do portao:
//   - o studio sobre uma copia da .studio e o /api/generate (L.withStudio), como o portao.js;
//   - L.newRunDiagnostics sobre o run novo, com a lista do run novo, e L.verifyGraph sobre a edicao guardada, com a
//     lista da edicao guardada, as duas linhas que o portao.js chama;
//   - gate() do proprio portao.js, com o resultado.json de uma rodada aprovada: so trocam os campos que essas funcoes
//     produzem. O que nao se mede de novo e a populacao, a amostra e o used_by.
// Os casos:
//   1. as duas listas do repositorio (aprova): a edicao guardada com os 7, o run novo com 0;
//   2. a lista antiga, unica, tambem para o run novo (reprova: os 7 faltam no run novo, que agora os le);
//   3. a lista do run novo com um falso (reprova: a menos);
//   4. a lista da edicao guardada menos um (reprova a edicao guardada: a mais);
//   5. com as listas do repositorio, um run novo de verdade sobre uma copia do clone com uma t-string num arquivo lido
//      (reprova: a mais, python_construct_not_supported);
//   6. idem, com um erro de sintaxe (reprova: a mais, python_parse_error).
// Precisa do target/release compilado com o codigo em teste (o perfil v12). Nao chama o projectFiles; a copia do clone
// leva o .git (RD-243, item 4).
// Uso: node testa-run-novo.js <resultado.json aprovado> <pasta nova para a copia do clone>
'use strict';
const fs = require('fs'), path = require('path');
const { execFileSync } = require('child_process');
const T = path.join(__dirname, '../../../../tools/precisao');
const L = require(path.join(T, 'lib')), { gate } = require(path.join(T, 'portao'));
const json = f => JSON.parse(fs.readFileSync(f, 'utf8'));
const [RES, CLONE] = process.argv.slice(2);
if (!RES || !CLONE || fs.existsSync(CLONE)) { console.error('uso: node testa-run-novo.js <resultado.json aprovado> <pasta nova>'); process.exit(2); }
const lists = json(path.join(T, 'diagnosticos-conhecidos.json')), base = json(path.join(T, 'linha-de-base.json'));
const guardada = lists.edicao_guardada.polar, novo = lists.run_novo.polar;
const [KEY, RUN] = L.DEFAULTS.polar.split('/'), bin = path.join(L.REPO, 'target/release');
const exe = path.join(bin, process.platform === 'win32' ? 'librarian_ingest.exe' : 'librarian_ingest');
const falso = { code: 'python_parse_error', path: 'polar/auth/service.py' };
let erros = 0;
// espera: null (aprova) ou [onde, texto]: o unico motivo de reprovar, no run novo ou na edicao guardada.
function caso(nome, espera, root, run, listaGuardada, listaNovo) {
  const now = json(RES), antiga = L.verifyGraph(exe, path.join(root, '.studio/projects', KEY, 'runs', RUN), listaGuardada);
  Object.assign(now.editions.find(e => e.projeto === KEY && e.run === RUN), antiga);
  const diag = L.newRunDiagnostics(root, KEY, run, listaNovo);
  delete now.projetos.polar.diagnosticos_do_run_novo;
  if (diag) now.projetos.polar.diagnosticos_do_run_novo = diag;
  const fail = gate(now, base);
  const certo = espera ? fail.length === 1 && fail[0].includes(espera[0]) && fail[0].includes(espera[1]) : !fail.length;
  if (!certo) erros++;
  console.log(`\n== ${nome} (edição guardada: ${antiga.ok ? `passa, com ${antiga.diagnosticos?.length ?? 0} diagnósticos` : antiga.detalhe}) [${certo ? 'como esperado' : 'NÃO ESPERADO'}]`);
  console.log(fail.length ? `**REPROVADO**\n\n${fail.map(f => `- ${f}`).join('\n')}` : '**APROVADO** contra a linha de base.');
}
L.withStudio({ studio: path.join(L.REPO, '.studio'), bin, keys: [KEY] }, async ({ api, root }) => {
  const gera = async () => (await api('POST', '/api/generate', { key: KEY })).id;
  const r1 = await gera();
  const ed = json(path.join(root, '.studio/projects', KEY, 'runs', r1, 'edition/manifest.json'));
  console.log(`run novo ${r1}: perfil ${ed.extractor}; ${ed.diagnostic_count} diagnósticos; ${ed.source_count} fontes`);
  caso('1. as duas listas do repositório', null, root, r1, guardada, novo);
  caso('2. a lista antiga, única, também para o run novo', ['run novo', `a menos: python_parse_error ${guardada[0].path}`], root, r1, guardada, guardada);
  caso('3. a lista do run novo com um falso', ['run novo', `a menos: python_parse_error ${falso.path}`], root, r1, guardada, [...novo, falso]);
  caso('4. a lista da edição guardada menos um', ['edition antiga', `a mais: python_parse_error ${guardada.at(-1).path}`], root, r1, guardada.slice(0, -1), novo);
  // Runs novos de verdade, com o fonte mudado numa copia do clone.
  const pj = path.join(root, '.studio/projects', KEY, 'project.json'), conf = json(pj);
  const top = L.gitHead(conf.root) && execFileSync('git', ['-C', conf.root, 'rev-parse', '--show-toplevel'], { encoding: 'utf8' }).trim();
  fs.cpSync(top, CLONE, { recursive: true }); // a copy: the clone is partial, and `git clone` of it misses blobs
  const server = path.join(CLONE, path.relative(top, conf.root));
  fs.writeFileSync(pj, JSON.stringify({ ...conf, root: server }, null, 2));
  const lido = path.join(server, 'polar/kit/utils.py'), antes = fs.readFileSync(lido);
  fs.appendFileSync(lido, '\nvalor = t"{antes}"\n');
  await new Promise(r => setTimeout(r, 1100));
  caso('5. uma t-string num arquivo lido (polar/kit/utils.py), com as listas do repositório', ['run novo', 'a mais: python_construct_not_supported polar/kit/utils.py'], root, await gera(), guardada, novo);
  fs.writeFileSync(lido, Buffer.concat([antes, Buffer.from('\ndef quebrado(:\n    pass\n')]));
  await new Promise(r => setTimeout(r, 1100));
  caso('6. um erro de sintaxe num arquivo lido (polar/kit/utils.py), com as listas do repositório', ['run novo', 'a mais: python_parse_error polar/kit/utils.py'], root, await gera(), guardada, novo);
  fs.writeFileSync(lido, antes);
}).then(() => { console.log(`\n${erros ? erros + ' caso(s) fora do esperado' : 'os 6 casos como esperado'}; a .studio original inalterada (withStudio confere)`); process.exit(erros ? 1 : 0); }, e => { console.error(e); process.exit(2); });
