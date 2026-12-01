// Probe: opens the studio page N times, each in a new context (as the batteries do), with the same route that
// patches the HTML. Logs per open: whether __t and studio.status appeared, the CDN requests (time, status,
// failure), page errors and console errors. Only reads; root is a temp copy with modelfiles + index.html.
//   node sonda-abertura.js <N> <saida.jsonl>
const path = require('path'), fs = require('fs'), os = require('os');
const L = require('C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/lib.js');
const { chromium } = require(L.playwright());
const REPO = L.REPO;
const N = Number(process.argv[2] ?? 50), OUTF = process.argv[3] ?? path.join(os.tmpdir(), 'sonda-abertura.jsonl');
const HOOK = "window.__t = { state, studio, t, STRINGS, selectNode, openPath }; if (location.hash === '#debug')";
(async () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'sonda-abertura-'));
  fs.cpSync(path.join(REPO, 'modelfiles'), path.join(root, 'modelfiles'), { recursive: true });
  fs.mkdirSync(path.join(root, 'crates/librarian-studio/web'), { recursive: true });
  fs.copyFileSync(path.join(REPO, 'crates/librarian-studio/web/index.html'), path.join(root, 'crates/librarian-studio/web/index.html'));
  const bin = L.prepareBinaries(path.join(REPO, 'target/release'));
  const s = await L.startStudio(bin.pasta, root);
  const base = `http://127.0.0.1:${s.port}`;
  const browser = await chromium.launch({ executablePath: 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true });
  let bad = 0;
  for (let i = 0; i < N; i++) {
    const t0 = Date.now(), rec = { i, cdn: [], errors: [], console: [], failed: [] };
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, locale: 'pt-BR' });
    const p = await context.newPage();
    const starts = new Map();
    p.on('request', r => starts.set(r, Date.now()));
    p.on('requestfinished', async r => { if (/cdn\.jsdelivr/.test(r.url())) { const resp = await r.response().catch(() => null); rec.cdn.push({ url: r.url().replace(/^.*npm\//, ''), ms: Date.now() - starts.get(r), status: resp?.status() }); } });
    p.on('requestfailed', r => rec.failed.push({ url: r.url().replace(/^.*npm\//, ''), ms: Date.now() - starts.get(r), error: r.failure()?.errorText }));
    p.on('pageerror', e => rec.errors.push(e.message));
    p.on('console', m => { if (m.type() === 'error') rec.console.push(m.text().slice(0, 300)); });
    await p.route(u => new URL(u).pathname === '/', async r => { const x = await r.fetch(); r.fulfill({ response: x, body: (await x.text()).replace("if (location.hash === '#debug')", HOOK) }); });
    try { await p.goto(`${base}/`); rec.goto = Date.now() - t0; } catch (e) { rec.gotoError = e.message.split('\n')[0]; }
    try { await p.waitForFunction(() => window.__t && __t.studio.status, null, { timeout: 40000 }); rec.ready = Date.now() - t0; }
    catch { rec.ready = null; rec.hasT = await p.evaluate(() => !!window.__t).catch(() => 'eval falhou'); rec.status = await p.evaluate(() => !!window.__t?.studio?.status).catch(() => null); }
    if (rec.ready == null) bad++;
    fs.appendFileSync(OUTF, JSON.stringify(rec) + '\n');
    console.log(`${i} ${rec.ready == null ? 'TRAVOU' : 'ok'} pronto=${rec.ready} goto=${rec.goto ?? rec.gotoError} cdn=${rec.cdn.map(c => c.ms).join('/')} falhas=${JSON.stringify(rec.failed)} erros=${JSON.stringify(rec.errors.concat(rec.console)).slice(0, 300)}`);
    await context.close();
  }
  await browser.close(); s.stop();
  console.log(`\n${N} aberturas, ${bad} travadas`);
})().catch(e => { console.error(e); process.exit(1); });
