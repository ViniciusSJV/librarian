// Simulates each candidate cause of the stuck page and shows the signature each one leaves in the battery's page()
// (tela-24d0.js:15-25): where it throws (goto, line 22, or the wait, line 23) and what the page has.
//   node sonda-simula.js
const path = require('path'), fs = require('fs'), os = require('os');
const L = require('C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/lib.js');
const { chromium } = require(L.playwright());
const REPO = L.REPO;
const HOOK = "window.__t = { state, studio, t, STRINGS, selectNode, openPath }; if (location.hash === '#debug')";
const CASOS = [
  { nome: 'nada simulado', fn: async () => { } },
  { nome: 'CDN falha (three.module.js abortado)', fn: p => p.route(/three\.module\.js/, r => r.abort('failed')) },
  { nome: 'CDN falha (OrbitControls abortado)', fn: p => p.route(/OrbitControls/, r => r.abort('failed')) },
  { nome: 'CDN lento (three.module.js 40 s)', fn: p => p.route(/three\.module\.js/, async r => { await new Promise(z => setTimeout(z, 40000)); r.continue().catch(() => { }); }) },
  { nome: '/api/status falha (abortado)', fn: p => p.route(u => new URL(u).pathname === '/api/status', r => r.abort('failed')) },
  { nome: '/api/status 500', fn: p => p.route(u => new URL(u).pathname === '/api/status', r => r.fulfill({ status: 500, body: '{}' })) },
];
(async () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'sonda-simula-'));
  fs.cpSync(path.join(REPO, 'modelfiles'), path.join(root, 'modelfiles'), { recursive: true });
  fs.mkdirSync(path.join(root, 'crates/librarian-studio/web'), { recursive: true });
  fs.copyFileSync(path.join(REPO, 'crates/librarian-studio/web/index.html'), path.join(root, 'crates/librarian-studio/web/index.html'));
  const bin = L.prepareBinaries(path.join(REPO, 'target/release'));
  const s = await L.startStudio(bin.pasta, root);
  const base = `http://127.0.0.1:${s.port}`;
  const browser = await chromium.launch({ executablePath: 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true });
  for (const c of CASOS) {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, locale: 'pt-BR' });
    const p = await context.newPage(), errs = [];
    p.on('pageerror', e => errs.push('pageerror: ' + e.message));
    p.on('console', m => { if (m.type() === 'error') errs.push('console: ' + m.text().slice(0, 160)); });
    await c.fn(p);
    await p.route(u => new URL(u).pathname === '/', async r => { const x = await r.fetch(); r.fulfill({ response: x, body: (await x.text()).replace("if (location.hash === '#debug')", HOOK) }); });
    const t0 = Date.now();
    let onde = 'pronta';
    try { await p.goto(`${base}/`); } catch (e) { onde = `goto (linha 22): ${e.message.split('\n')[0]}`; }
    if (onde === 'pronta') {
      try { await p.waitForFunction(() => window.__t && __t.studio.status, null, { timeout: 20000 }); }
      catch (e) { onde = `espera (linha 23): ${e.message.split('\n')[0]}`; }
    }
    const estado = await p.evaluate(() => ({ __t: !!window.__t, status: !!window.__t?.studio?.status })).catch(e => e.message);
    console.log(`${c.nome}\n   onde: ${onde} (${Date.now() - t0} ms)\n   página: ${JSON.stringify(estado)}\n   erros: ${errs.join(' | ').slice(0, 400)}`);
    await context.close();
  }
  await browser.close(); s.stop();
})().catch(e => { console.error(e); process.exit(1); });
