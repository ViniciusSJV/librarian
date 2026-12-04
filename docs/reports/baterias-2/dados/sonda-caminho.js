// Probe (passo pequeno das baterias 2, Parada 1): repeats, N times, the sequence that failed with "linha não desenhada"
// in tela-24a.js:161-176, tela-24c.js:235-250 and tela-24d0.js:224-241: a new context (as page() does), the same route
// that patches the HTML, open the Healthchecks project (open()), then "o que chama?" from Channel.notify with the waits of
// edge() (the seed's /api/calls answer, #pathNote leaving "Seguindo", 600 ms), and the same search for the line.
// Logs per round: the ELK request to the CDN (time, failure), the /api/calls time, the time until the line is in the SVG
// (a MutationObserver set before openPath), whether it was there when the battery checks, and the note.
// Only reads; works on a copy of .studio (L.copyStudio), as the batteries do.
//   node sonda-caminho.js <N> <saida.jsonl> [--simula]
// --simula: 6 rounds that force the candidates (2 with the ELK request failing by DNS, 2 with the ELK 70 s late,
// 2 with /api/calls 5 s late) and show the signature each one leaves.
const path = require('path'), fs = require('fs'), os = require('os');
const L = require('C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/lib.js');
const { chromium } = require(L.playwright());
const REPO = L.REPO;
const N = Number(process.argv[2] ?? 10), OUTF = process.argv[3] ?? path.join(os.tmpdir(), 'sonda-caminho.jsonl');
const SIMULA = process.argv.includes('--simula');
const HC = 'C:/Users/beatl/Documents/Projetos/pilotos/healthchecks';
const HOOK = "window.__t = { state, studio, t, STRINGS, selectNode, openPath }; if (location.hash === '#debug')";
const SEEDS = require(path.join(REPO, 'docs/reports/fase-2/dados/2.4c/seeds.json'));
const W = 'hc/api/models.py:1173', SEED = SEEDS[W].seed, TEXT = SEEDS[W].text;
const isElk = u => /elkjs/.test(u);

async function round(browser, base, i, sim) {
  const t0 = Date.now(), rec = { i, sim: sim ?? null, elk: [], openingFailed: [], errors: [] };
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, locale: 'pt-BR' });
  await context.addInitScript(() => { try { localStorage.setItem('librarian.lang', 'pt'); } catch { } });
  const p = await context.newPage();
  const starts = new Map();
  p.on('request', r => starts.set(r, Date.now()));
  p.on('requestfinished', async r => { if (isElk(r.url())) { const x = await r.response().catch(() => null); rec.elk.push({ ms: Date.now() - starts.get(r), status: x?.status(), at: starts.get(r) - t0 }); } });
  p.on('requestfailed', r => {
    const f = { url: r.url().replace(/^.*npm\//, ''), ms: Date.now() - starts.get(r), error: r.failure()?.errorText };
    if (isElk(r.url())) rec.elk.push({ ...f, failed: true }); else rec.openingFailed.push(f);
  });
  p.on('pageerror', e => rec.errors.push(e.message));
  await p.route(u => new URL(u).pathname === '/', async r => { const x = await r.fetch(); r.fulfill({ response: x, body: (await x.text()).replace("if (location.hash === '#debug')", HOOK) }); });
  if (sim === 'elk-dns') await p.route(isElk, r => r.abort('namenotresolved'));
  if (sim === 'elk-lento') await p.route(isElk, async r => { await new Promise(z => setTimeout(z, 70000)); r.continue().catch(() => { }); });
  if (sim === 'calls-lento') await p.route(u => new URL(u).pathname === '/api/calls', async r => { await new Promise(z => setTimeout(z, 5000)); r.continue(); });
  try {
    await p.goto(`${base}/`);
    await p.waitForFunction(() => window.__t && __t.studio.status, null, { timeout: 60000 });
    rec.ready = Date.now() - t0;
    // open(): tela-24c.js:63-67
    await p.evaluate(r => { document.querySelector('#projectPath').value = r; document.querySelector('#openProject').click(); }, HC);
    await p.waitForFunction(() => __t.studio.run && __t.state.nodes.length && !document.querySelector('#openProject').disabled, null, { timeout: 180000 });
    await p.waitForTimeout(800);
    rec.projectOpen = Date.now() - t0;
    // edge(): tela-24c.js:70-95, with timings.
    await p.evaluate(() => { document.querySelector('#pathDepth').value = '1'; document.querySelector('#pathNoTests').checked = true; });
    await p.evaluate(([text, where]) => {
      window.__probe = { line: null };
      const has = () => [...document.querySelectorAll('#pathCanvas polyline.edge')].some(pl => pl.querySelector('title')?.textContent.split('\n').some(s => s.startsWith(text.slice(0, 80)) && s.endsWith(where)));
      const t = performance.now();
      new MutationObserver((_, o) => { if (has()) { __probe.line = performance.now() - t; o.disconnect(); } }).observe(document.querySelector('#pathCanvas'), { childList: true, subtree: true });
      __probe.t = t;
    }, [TEXT, W]);
    const tOpen = Date.now();
    const answer = p.waitForResponse(r => new URL(r.url()).pathname === '/api/calls' && r.request().method() === 'POST' && JSON.parse(r.request().postData() ?? '{}').node === SEED, { timeout: 60000 });
    await p.evaluate(id => __t.openPath(id, 'calls'), SEED);
    await answer;
    rec.calls = Date.now() - tOpen;
    await p.waitForFunction(() => { const n = document.querySelector('#pathNote').textContent; return n && !/Seguindo|Following/.test(n); }, null, { timeout: 60000 });
    rec.noteDone = Date.now() - tOpen;
    await p.waitForTimeout(600);
    // The battery checks here (tela-24c.js:85-95).
    rec.lineAtCheck = await p.evaluate(([text, where]) => [...document.querySelectorAll('#pathCanvas polyline.edge')].some(pl => pl.querySelector('title')?.textContent.split('\n').some(s => s.startsWith(text.slice(0, 80)) && s.endsWith(where))), [TEXT, W]);
    rec.checkAt = Date.now() - tOpen;
    // Then waits 10 s more: does the line come late, or never?
    if (!rec.lineAtCheck) await p.waitForFunction(() => __probe.line != null, null, { timeout: 10000 }).catch(() => { });
    rec.lineMs = await p.evaluate(() => __probe.line == null ? null : Math.round(__probe.line));
    rec.note = (await p.evaluate(() => document.querySelector('#pathNote').textContent)).slice(0, 160);
    rec.elkFailedNote = rec.note === await p.evaluate(() => __t.t('path.elkFailed'));
  } catch (e) { rec.exception = e.message.split('\n')[0]; rec.at = Date.now() - t0; }
  await context.close();
  return rec;
}

(async () => {
  const studio = path.join(REPO, '.studio');
  const before = L.hashProject(studio, 'healthchecks').sha256;
  const root = L.copyStudio(studio, ['healthchecks']);
  fs.mkdirSync(path.join(root, 'crates/librarian-studio/web'), { recursive: true });
  fs.copyFileSync(path.join(REPO, 'crates/librarian-studio/web/index.html'), path.join(root, 'crates/librarian-studio/web/index.html'));
  const bin = L.prepareBinaries(path.join(REPO, 'target/release'));
  console.log(`binário: ${L.binaryLine(bin)}`);
  const s = await L.startStudio(bin.pasta, root);
  const base = `http://127.0.0.1:${s.port}`;
  const { key } = await s.api('POST', '/api/project', { root: HC });
  const { id } = await s.api('POST', '/api/generate', { key });
  console.log(`run novo ${key}: ${id}`);
  const browser = await chromium.launch({ executablePath: 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true });
  const plan = SIMULA ? ['elk-dns', 'elk-dns', 'elk-lento', 'elk-lento', 'calls-lento', 'calls-lento'] : Array(N).fill(null);
  let missing = 0;
  try {
    for (let i = 0; i < plan.length; i++) {
      const rec = await round(browser, base, i, plan[i]);
      rec.when = new Date().toISOString();
      if (!rec.lineAtCheck) missing++;
      fs.appendFileSync(OUTF, JSON.stringify(rec) + '\n');
      const elk = rec.elk.map(e => e.failed ? `FALHOU ${e.error} ${e.ms}ms` : `${e.ms}ms`).join('/');
      console.log(`${i}${rec.sim ? ' [' + rec.sim + ']' : ''} ${rec.lineAtCheck ? 'linha' : 'SEM LINHA'} elk=${elk || '-'} calls=${rec.calls ?? '-'} nota=${rec.noteDone ?? '-'} linha=${rec.lineMs ?? '-'} elkFailed=${rec.elkFailedNote ?? '-'} erros=${rec.errors.length}${rec.exception ? ' EXCEÇÃO ' + rec.exception : ''}${rec.openingFailed.length ? ' abertura=' + JSON.stringify(rec.openingFailed) : ''}`);
    }
  } finally { await browser.close(); s.stop(); }
  const after = L.hashProject(studio, 'healthchecks').sha256;
  console.log(`\n${plan.length} rodadas, ${missing} sem a linha na hora da conferência; .studio original ${before === after ? 'igual' : 'MUDOU'} (${after.slice(0, 12)})`);
})().catch(e => { console.error(e); process.exit(1); });
