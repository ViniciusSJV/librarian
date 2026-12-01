// Tests the new opening (RD-73) taken verbatim from tela-21.js: opened(), page() and pageOnce(), with faults injected.
const path = require('path'), fs = require('fs'), os = require('os');
const L = require('C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/lib.js');
const { chromium } = require(L.playwright());
const src = fs.readFileSync(path.join(L.REPO, 'docs/reports/fase-2/dados/2.1/tela-21.js'), 'utf8');
const code = src.slice(src.indexOf('// RD-73: opening the page.'), src.indexOf('async function open(p, root)'));
const HOOK = "window.__t = { state, studio, t, STRINGS, selectNode, openPath }; if (location.hash === '#debug')";
let fault = null; // injected on each new context
const realNewContext = (b) => b.newContext.bind(b);
(async () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'testa-abertura-'));
  fs.cpSync(path.join(L.REPO, 'modelfiles'), path.join(root, 'modelfiles'), { recursive: true });
  fs.mkdirSync(path.join(root, 'crates/librarian-studio/web'), { recursive: true });
  fs.copyFileSync(path.join(L.REPO, 'crates/librarian-studio/web/index.html'), path.join(root, 'crates/librarian-studio/web/index.html'));
  const s = await L.startStudio(L.prepareBinaries(path.join(L.REPO, 'target/release')).pasta, root);
  const base = `http://127.0.0.1:${s.port}`;
  const real = await chromium.launch({ executablePath: 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true });
  let n = 0;
  // A browser whose contexts get the fault of the case (the code under test calls browser.newContext).
  const browser = { newContext: async o => { const c = await real.newContext(o); n++; if (fault) await fault(c, n); return c; } };
  const page = new Function('HOOK', 'require', code + '; return page;')(HOOK, require);
  const CASOS = [
    ['nada', null, 'abre'],
    ['CDN falha na 1a abertura', (c, i) => i === 1 && c.route(/cdn\.jsdelivr\.net/, r => r.abort('namenotresolved')), 'abre na 2a'],
    ['CDN falha sempre', c => c.route(/cdn\.jsdelivr\.net/, r => r.abort('namenotresolved')), 'erro após 4'],
    ['/api/status 500', c => c.route(u => new URL(u).pathname === '/api/status', r => r.fulfill({ status: 500, body: '{}' })), 'erro na hora, sem nova tentativa'],
    ['/api/status abortado', c => c.route(u => new URL(u).pathname === '/api/status', r => r.abort('failed')), 'erro na hora, sem nova tentativa'],
    ['erro de script', c => c.addInitScript(() => setTimeout(() => { throw new Error('quebra simulada'); }, 0)), 'erro na hora, sem nova tentativa'],
    // The CDN fails first and the /api/status fails after it, in the same opening. With the CDN down the page's module
    // never asks for /api/status (index.html:3042 is inside it), so the ask is injected here, answered 500 after 1 s.
    ['CDN e depois /api/status, na mesma abertura', async c => {
      await c.route(/cdn\.jsdelivr\.net/, r => r.abort('namenotresolved'));
      await c.route(u => new URL(u).pathname === '/api/status', async r => { await new Promise(z => setTimeout(z, 1000)); r.fulfill({ status: 500, body: '{}' }); });
      await c.addInitScript(() => setTimeout(() => fetch('/api/status').catch(() => { }), 300));
    }, 'erro na hora, sem nova tentativa (as duas falhas no erro)'],
    ['só o CDN, os dois pedidos (como no DNS real)', (c, i) => i === 1 && c.route(/cdn\.jsdelivr\.net/, async r => { await new Promise(z => setTimeout(z, 200)); r.abort('namenotresolved'); }), 'abre na 2a, as duas falhas na linha'],
  ];
  for (const [nome, f, espera] of CASOS) {
    fault = f; n = 0;
    const t0 = Date.now();
    const log = console.log, linhas = []; console.log = (...a) => linhas.push(a.join(' '));
    let res;
    try { const r = await page(browser, base, { lang: 'pt' }); res = `abriu (__t ${await r.p.evaluate(() => !!window.__t)})`; await r.context.close(); }
    catch (e) { res = `erro: ${e.message.split('\n')[0].slice(0, 400)}`; }
    console.log = log;
    console.log(`${nome} [esperado: ${espera}]\n   ${res}; ${n} abertura(s); ${Date.now() - t0} ms${linhas.map(l => '\n   saída: ' + l.slice(0, 400)).join('')}`);
  }
  await real.close(); s.stop();
})().catch(e => { console.error(e); process.exit(1); });
