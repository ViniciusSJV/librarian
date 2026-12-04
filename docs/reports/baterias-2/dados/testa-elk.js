// Passo pequeno das baterias 2, Parada 2 (RD-170): tests the opening with the ELK, taken verbatim from tela-24c.js
// (opened(), page(), pageOnce(); the same in the 9 batteries), with faults injected, as baterias/dados/testa-abertura.js
// did for the RD-73. Also the stop when the Path view shows path.elkFailed.
//   node docs/reports/baterias-2/dados/testa-elk.js
const path = require('path'), fs = require('fs'), os = require('os');
const L = require('C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/lib.js');
const { chromium } = require(L.playwright());
const src = fs.readFileSync(path.join(L.REPO, 'docs/reports/fase-2/dados/2.4c/tela-24c.js'), 'utf8');
const HOOK = src.match(/^const HOOK = (".*");$/m)[1];
const code = src.slice(src.indexOf('// RD-73: opening the page.'), src.indexOf('// RD-73: "limpar as escolhas"'));
const ELK = /elkjs/;
let fault = null;
(async () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'testa-elk-'));
  fs.mkdirSync(path.join(root, 'crates/librarian-studio/web'), { recursive: true });
  fs.copyFileSync(path.join(L.REPO, 'crates/librarian-studio/web/index.html'), path.join(root, 'crates/librarian-studio/web/index.html'));
  const bin = L.prepareBinaries(path.join(L.REPO, 'target/release'));
  console.log(`binário: ${L.binaryLine(bin)}`);
  console.log(`HOOK: ${HOOK}`);
  const s = await L.startStudio(bin.pasta, root);
  const base = `http://127.0.0.1:${s.port}`;
  const real = await chromium.launch({ executablePath: 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true });
  let n = 0;
  // A browser whose contexts get the fault of the case (the code under test calls browser.newContext).
  const browser = { newContext: async o => { const c = await real.newContext(o); n++; if (fault) await fault(c, n); return c; } };
  const load = () => new Function('HOOK', 'require', `let elkStop = null;\n${code}\nreturn { page, stop: () => elkStop };`)(JSON.parse(HOOK), require);
  const dns = r => r.abort('namenotresolved');
  const CASOS = [
    ['nada', null, 'abre, com o ELK carregado'],
    ['o ELK falha por DNS na 1a abertura', (c, i) => i === 1 && c.route(ELK, dns), 'abre na 2a, uma NOVA TENTATIVA com o elkjs'],
    ['o ELK falha por DNS nas 2 primeiras', (c, i) => i <= 2 && c.route(ELK, dns), 'abre na 3a, duas NOVA TENTATIVA'],
    ['o ELK falha por DNS sempre', c => c.route(ELK, dns), 'erro após 4 aberturas: "o ELK não carregou: a página abriu 4 vezes…"'],
    ['o ELK falha e outro pedido falha, na mesma abertura', async c => {
      // When the page adds the ELK <script>, it also asks for /falha-simulada, which fails (not the CDN).
      await c.route(ELK, async r => { await new Promise(z => setTimeout(z, 300)); r.abort('namenotresolved'); });
      await c.route(u => new URL(u).pathname === '/falha-simulada', r => r.abort('failed'));
      await c.addInitScript(() => new MutationObserver(() => { if (document.querySelector('script[src*="elkjs"]') && !window.__f) { window.__f = 1; fetch('/falha-simulada').catch(() => { }); } }).observe(document, { childList: true, subtree: true }));
    }, 'erro na hora, sem nova tentativa (as duas falhas no erro)'],
    [// Chrome reports a 404 to a cross-origin script as a failed request (net::ERR_ABORTED): a request to the CDN that
    // failed, so the RD-73 rule retries it, and the 4th says it is the ELK.
    'o CDN responde 404 ao ELK', c => c.route(ELK, r => r.fulfill({ status: 404, body: 'not found' })), 'pela regra da RD-73, pedido ao CDN que falhou: nova tentativa; erro após 4'],
    ['/api/status 500 (o caso da RD-73, para ver que não mudou)', c => c.route(u => new URL(u).pathname === '/api/status', r => r.fulfill({ status: 500, body: '{}' })), 'erro na hora, sem nova tentativa'],
  ];
  for (const [nome, f, espera] of CASOS) {
    fault = f; n = 0;
    const t0 = Date.now(), { page } = load();
    const log = console.log, linhas = []; console.log = (...a) => linhas.push(a.join(' '));
    let res;
    try { const r = await page(browser, base, { lang: 'pt' }); res = `abriu (ELK na página: ${await r.p.evaluate(() => typeof window.ELK === 'function')})`; await r.context.close(); }
    catch (e) { res = `erro: ${e.message.split('\n')[0].slice(0, 500)}`; }
    console.log = log;
    console.log(`${nome} [esperado: ${espera}]\n   ${res}; ${n} abertura(s); ${Date.now() - t0} ms${linhas.map(l => '\n   saída: ' + l.slice(0, 500)).join('')}`);
  }
  // The stop: the page opens with the ELK; then the note says path.elkFailed, as drawPath writes it on a failed ELK
  // (index.html:7051-7054). The ELK cannot fail again once loaded (index.html:6889), so the note is written here.
  for (const lang of ['pt', 'en']) {
    fault = null; n = 0;
    const { page, stop } = load();
    const log = console.log, linhas = []; console.log = (...a) => linhas.push(a.join(' '));
    const r = await page(browser, base, { lang });
    await r.p.evaluate(() => { document.querySelector('#pathNote').textContent = __t.t('path.elkFailed'); });
    await new Promise(z => setTimeout(z, 1000));
    let next;
    try { await r.p.evaluate(() => 1); next = 'a página seguiu aberta'; } catch (e) { next = `o passo seguinte da bateria falha: ${e.message.split('\n')[0].slice(0, 120)}`; }
    console.log = log;
    console.log(`a nota path.elkFailed aparece depois da abertura (${lang}) [esperado: a bateria para com a mensagem]\n   elkStop: ${stop()}\n   ${next}; process.exitCode ${process.exitCode}${linhas.map(l => '\n   saída: ' + l.slice(0, 500)).join('')}`);
    process.exitCode = 0;
  }
  await real.close(); s.stop();
})().catch(e => { console.error(e); process.exit(1); });
