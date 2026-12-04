// Passo 5c, Parada 2: sonda de tela do que as baterias não fazem (nenhuma delas cria pergunta): o modo da página
// mandando answer_permissions em cada pergunta (D4), a query lida por GET /api/query e conferida ao mostrar e ao
// copiar (D5), e o modo que não vai para o perfil nem para o navegador.
// Trabalha numa cópia da .studio (só o ray tracer), com o target/release; confere ao fim que a original não mudou.
//   node docs/reports/passo-05c/dados/sonda-perguntas.js
// O que esta sonda NÃO faz: colar resposta, mandar a modelo, perguntas da cadeia (/api/continue) e do lote
// (/api/gathered-question); essas mandam answerPermissions(mode) pelo mesmo caminho (index.html), mas não são exercidas aqui.
'use strict';
const path = require('path'), fs = require('fs');
const L = require('../../../../tools/precisao/lib.js');
const { chromium } = require(L.playwright());
const ROOT = 'C:\\Users\\beatl\\Documents\\Projetos\\renderer';
const HOOK = "window.__t = { studio, get mode() { return mode; } }; if (location.hash === '#debug')";
let ok = 0, falhas = 0;
const check = (nome, cond, info = '') => { cond ? ok++ : falhas++; console.log(`${cond ? 'ok   ' : 'FALHA'} ${nome}${cond || !info ? '' : ` -- ${info}`}`); };

(async () => {
  const bin = L.prepareBinaries(path.join(L.REPO, 'target/release'));
  console.log(`binário: ${L.binaryLine(bin)}`);
  await L.withStudio({ studio: path.join(L.REPO, '.studio'), bin: bin.pasta, keys: ['raytracer'] }, async ({ port, root, api }) => {
    const base = `http://127.0.0.1:${port}`;
    // As the batteries do (tela-24c.js:144-153): the studio reads the page from the copy's root, and a run made now.
    fs.mkdirSync(path.join(root, 'crates/librarian-studio/web'), { recursive: true });
    fs.copyFileSync(path.join(L.REPO, 'crates/librarian-studio/web/index.html'), path.join(root, 'crates/librarian-studio/web/index.html'));
    const { key: made } = await api('POST', '/api/project', { root: ROOT });
    console.log(`run novo ${made}: ${(await api('POST', '/api/generate', { key: made })).id}`);
    const browser = await chromium.launch({ executablePath: 'C:/Program Files/Google/Chrome/Application/chrome.exe' });
    try {
      const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, locale: 'pt-BR' });
      await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: base });
      await context.addInitScript(() => { try { localStorage.setItem('librarian.lang', 'pt'); } catch { } });
      const p = await context.newPage();
      const errors = [], asks = [], queries = [], puts = [];
      p.on('pageerror', e => errors.push(e.message));
      p.on('request', r => {
        const u = new URL(r.url());
        if (u.pathname === '/api/ask') asks.push(JSON.parse(r.postData() ?? '{}'));
        if (u.pathname === '/api/query') queries.push(u.search);
        if (u.pathname === '/api/project' && r.method() === 'PUT') puts.push(r.postData());
      });
      await p.route(u => new URL(u).pathname === '/', async r => { const x = await r.fetch(); r.fulfill({ response: x, body: (await x.text()).replace("if (location.hash === '#debug')", HOOK) }); });
      const open = async () => {
        await p.goto(`${base}/`);
        await p.waitForFunction(() => window.__t && __t.studio.status, null, { timeout: 180000 }).catch(e => { throw new Error(`a página não ficou pronta: ${errors.join(' | ')} ${e.message}`); });
        await p.evaluate(r => { document.querySelector('#projectPath').value = r; document.querySelector('#openProject').click(); }, ROOT);
        await p.waitForFunction(() => __t.studio.run && !document.querySelector('#openProject').disabled, null, { timeout: 180000 });
      };
      await open();
      const key = await p.evaluate(() => __t.studio.project.key), run = await p.evaluate(() => __t.studio.run);
      const turnFile = id => path.join(root, '.studio', 'projects', key, 'runs', run, 'turns', id, 'claims', 'query.json');
      check('ao abrir o projeto, o modo é Localizar', await p.evaluate(() => __t.mode) === 'locate'
        && await p.getAttribute('#modeSeg [data-mode=locate]', 'aria-pressed') === 'true');
      check('o perfil do projeto não tem allow_*', await p.evaluate(() => !Object.keys(__t.studio.project.settings).some(k => k.startsWith('allow_'))));

      const ask = async question => {
        await p.fill('#question', question);
        await p.waitForFunction(() => !document.querySelector('#ask').disabled, null, { timeout: 30000 });
        const answer = p.waitForResponse(r => new URL(r.url()).pathname === '/api/ask', { timeout: 120000 });
        await p.click('#ask');
        return (await answer).json();
      };
      // 1. Localizar: nenhuma permissão.
      const t1 = await ask('Onde a câmera gera os raios?');
      check('Localizar manda answer_permissions todo falso', JSON.stringify(asks.at(-1)?.answer_permissions) === '{"inference":false,"hypothesis":false,"edits":false}', JSON.stringify(asks.at(-1)));
      check('a resposta de /api/ask não leva a query, só has_query', t1.has_query === true && !('query' in t1), JSON.stringify(Object.keys(t1)));
      await p.waitForFunction(id => document.querySelector('.rv-query')?.textContent.includes('"answer_permissions"'), t1.id, { timeout: 30000 });
      check('a query mostrada veio de GET /api/query', queries.some(q => q.includes(`turn=${t1.id}`)), queries.join(' '));
      const shown1 = await p.textContent('.rv-query');
      check('a query mostrada é o arquivo gravado, byte a byte', shown1 === fs.readFileSync(turnFile(t1.id), 'utf8'));

      // 2. Melhorar: trocar o modo não grava nada e a próxima pergunta leva hipótese e edições.
      await p.click('#modeSeg [data-mode=improve]');
      await p.waitForFunction(() => __t.mode === 'improve', null, { timeout: 10000 });
      check('trocar o modo não chama PUT /api/project', puts.length === 0, puts.join(' '));
      check('o modo não vai para o navegador', await p.evaluate(() => !Object.entries(localStorage).some(([k, v]) => /allow_/.test(v) || (k.startsWith('librarian.nav') && /"mode"/.test(v)))));
      const t2 = await ask('Onde a câmera gera os raios?');
      check('Melhorar manda hipótese e edições', JSON.stringify(asks.at(-1)?.answer_permissions) === '{"inference":false,"hypothesis":true,"edits":true}', JSON.stringify(asks.at(-1)));
      check('a 2ª pergunta foi preparada', t2.has_query === true, JSON.stringify({ id: t2.id, has_query: t2.has_query, prepare_error: t2.prepare_error, claims_error: t2.claims_error }));
      const q2 = JSON.parse(fs.readFileSync(turnFile(t2.id), 'utf8'));
      const a2 = q2.answer_permissions ?? {};
      check('a query gravada da 2ª pergunta tem as permissões pedidas', a2.inference === false && a2.hypothesis === true && a2.edits === true && Object.keys(a2).length === 3, JSON.stringify(a2));

      // 3. Copiar relê a query; com o arquivo mudado depois de preparar, recusa e não copia.
      const copyOf = async id => {
        const before = queries.length;
        await p.evaluate(() => document.querySelector('#centerReviewClose')?.click());
        await p.evaluate(id => __t.studio.turns.forEach(x => { if (String(x.id) === String(id)) x.expanded = true; }), id);
        const button = p.locator(`[data-turn="${id}"] button`, { hasText: 'Copiar query' }).first();
        await button.click();
        await p.waitForTimeout(800);
        return queries.slice(before);
      };
      await p.evaluate(() => navigator.clipboard.writeText('antes'));
      const asked2 = await copyOf(t2.id);
      check('copiar faz um GET /api/query na hora', asked2.some(q => q.includes(`turn=${t2.id}`)), asked2.join(' '));
      const copied = await p.evaluate(() => navigator.clipboard.readText()), file2 = fs.readFileSync(turnFile(t2.id), 'utf8');
      // The Windows clipboard writes LF as CRLF; the text is the same with the line ends normalized.
      const crlf = (copied.match(/\r\n/g) ?? []).length;
      check(`o que foi copiado é a query gravada (quebras normalizadas; o Windows gravou ${crlf} CRLF)`, copied.replace(/\r\n/g, '\n') === file2,
        JSON.stringify({ copied: copied.slice(0, 60), len: copied.length, file: file2.slice(0, 60), flen: file2.length }));
      fs.writeFileSync(turnFile(t1.id), fs.readFileSync(turnFile(t1.id), 'utf8').replace('"hypothesis": false', '"hypothesis": true'));
      await p.evaluate(() => navigator.clipboard.writeText('antes'));
      await copyOf(t1.id);
      check('mudada depois de preparar, a query não é copiada', await p.evaluate(() => navigator.clipboard.readText()) === 'antes');
      const said = await p.textContent(`[data-turn="${t1.id}"]`);
      check('e a página diz que a query não passou na conferência', /não passou na conferência e não é mostrada nem copiada/.test(said ?? ''), (said ?? '').slice(0, 300));

      // 4. Recarregar: o modo volta a Localizar.
      await open();
      check('ao abrir de novo, o modo volta a Localizar', await p.evaluate(() => __t.mode) === 'locate');
      check('nenhum erro de script', errors.length === 0, errors.join(' | '));
    } finally { await browser.close(); }
  });
  console.log(`\n${ok} passam, ${falhas} falham; a .studio original inalterada (withStudio confere)`);
  process.exit(falhas ? 1 : 0);
})().catch(e => { console.error(e); process.exit(2); });
