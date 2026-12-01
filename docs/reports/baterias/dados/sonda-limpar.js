// Probe for tela-24c.js:173. Same setup as the battery (copy of .studio, new runs, page with the same route), then
// repeats the battery's "one box" sequence (edge → click the box → choose → "limpar as escolhas") K times per case
// and per language, and measures, from the click on #pathResetChoices:
//   resp: ms until the /api/calls answer the reset asked for;  box: ms until the box is back on the canvas;
//   at900: whether the box was back at 900 ms (what the battery checks).
// After each round, runs the battery's next step (edge for fix_asterisks) and says whether the /api/calls answer
// edge() caught has the fix_asterisks link (the TypeError at :180 when not).
//   node sonda-limpar.js <K> <saida.jsonl>
const path = require('path'), fs = require('fs'), os = require('os');
const L = require('C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/lib.js');
const { chromium } = require(L.playwright());
const REPO = L.REPO, DIR = path.join(REPO, 'docs/reports/fase-2/dados/2.4c');
const K = Number(process.argv[2] ?? 5), OUTF = process.argv[3] ?? path.join(os.tmpdir(), 'sonda-limpar.jsonl');
const RT = 'C:/Users/beatl/Documents/Projetos/renderer', HC = 'C:/Users/beatl/Documents/Projetos/pilotos/healthchecks';
const HOOK = "window.__t = { state, studio, t, STRINGS, selectNode, openPath }; if (location.hash === '#debug')";
const SEEDS = require(path.join(DIR, 'seeds.json'));
const MANY = [
  { name: 'notify (abstrato)', where: 'hc/api/models.py:1173', n: 30, pick: 'Slackalike.notify' },
  { name: 'raise_for_response', where: 'hc/api/transports.py:162', n: 12, pick: 'Discord.raise_for_response' },
  { name: 'is_noop', where: 'hc/api/models.py:1153', n: 14, pick: 'Webhook.is_noop' },
];
async function page(browser, base, lang) {
  for (let i = 1; ; i++) {
    const r = await page1(browser, base, lang).catch(e => ({ e }));
    if (!r.e) return r;
    console.log(JSON.stringify({ abertura: 'travou', tentativa: i, falhas: r.e.falhas, erro: String(r.e.message).split('\n')[0] }));
    if (i === 3) throw r.e;
  }
}
async function page1(browser, base, lang) {
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, locale: lang === 'pt' ? 'pt-BR' : 'en-US' });
  await context.addInitScript(l => { try { localStorage.setItem('librarian.lang', l); } catch { } }, lang);
  const p = await context.newPage(), falhas = [];
  p.on('requestfailed', r => falhas.push(`${r.url()} ${r.failure()?.errorText}`));
  await p.route(u => new URL(u).pathname === '/', async r => { const x = await r.fetch(); r.fulfill({ response: x, body: (await x.text()).replace("if (location.hash === '#debug')", HOOK) }); });
  try {
    await p.goto(`${base}/`);
    await p.waitForFunction(() => window.__t && __t.studio.status, null, { timeout: 30000 });
  } catch (e) { await context.close(); e.falhas = falhas; throw e; }
  return { p, context };
}
async function open(p, root) {
  await p.evaluate(r => { document.querySelector('#projectPath').value = r; document.querySelector('#openProject').click(); }, root);
  await p.waitForFunction(() => __t.studio.run && __t.state.nodes.length && !document.querySelector('#openProject').disabled, null, { timeout: 180000 });
  await p.waitForTimeout(800);
}
// tela-24c.js:33-61, the same steps, minus the checks.
async function edge(p, seed, text, where) {
  await p.evaluate(() => { document.querySelector('#pathDepth').value = '1'; });
  await p.evaluate(() => { document.querySelector('#pathNoTests').checked = true; });
  const answer = p.waitForResponse(r => new URL(r.url()).pathname === '/api/calls' && r.request().method() === 'POST', { timeout: 60000 });
  await p.evaluate(id => __t.openPath(id, 'calls'), seed);
  const resp = await answer, body = await resp.json();
  await p.waitForFunction(() => { const n = document.querySelector('#pathNote').textContent; return n && !/Seguindo|Following/.test(n); }, null, { timeout: 60000 });
  await p.waitForTimeout(600);
  const link = body.links.find(l => l.from === seed && l.text === text && `${l.evidence.path}:${l.evidence.start_line}` === where);
  const at = await p.evaluate(([text, where]) => {
    const line = [...document.querySelectorAll('#pathCanvas polyline.edge')].find(pl => pl.querySelector('title')?.textContent.split('\n').some(s => s.startsWith(text.slice(0, 80)) && s.endsWith(where)));
    if (!line) return null;
    line.scrollIntoView({ block: 'center', inline: 'center' });
    const pts = line.getAttribute('points').split(' ').map(s => s.split(',').map(Number));
    const m = line.getScreenCTM(), pt = line.ownerSVGElement.createSVGPoint();
    pt.x = (pts[0][0] + pts[1][0]) / 2; pt.y = (pts[0][1] + pts[1][1]) / 2;
    const s = pt.matrixTransform(m);
    return { x: s.x, y: s.y };
  }, [text, where]);
  if (at) for (const dx of [0, 2, 4, 6]) { await p.mouse.click(at.x + dx, at.y); if (await p.evaluate(() => !document.querySelector('#pathDetail').hidden)) break; }
  await p.waitForTimeout(300);
  return { link, caughtSeed: JSON.parse(resp.request().postData() ?? '{}').node, seed };
}
(async () => {
  const root = L.copyStudio(path.join(REPO, '.studio'), ['renderer-9b78f3a9', 'healthchecks-25597e41']);
  fs.cpSync(path.join(REPO, 'modelfiles'), path.join(root, 'modelfiles'), { recursive: true });
  fs.mkdirSync(path.join(root, 'crates/librarian-studio/web'), { recursive: true });
  fs.copyFileSync(path.join(REPO, 'crates/librarian-studio/web/index.html'), path.join(root, 'crates/librarian-studio/web/index.html'));
  const bin = L.prepareBinaries(path.join(REPO, 'target/release'));
  const s = await L.startStudio(bin.pasta, root);
  const base = `http://127.0.0.1:${s.port}`;
  for (const r of [RT, HC]) { const { key } = await s.api('POST', '/api/project', { root: r }); await s.api('POST', '/api/generate', { key }); }
  const browser = await chromium.launch({ executablePath: 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true });
  let late = 0, total = 0, wrong = 0;
  try {
    for (let k = 0; k < K; k++) for (const lang of ['pt', 'en']) {
      const { p, context } = await page(browser, base, lang);
      await open(p, HC);
      for (const m of MANY) {
        const sd = SEEDS[m.where];
        await edge(p, sd.seed, sd.text, m.where);
        const word = new RegExp('^' + m.n + ' (candidatas|candidates)$');
        await p.evaluate(() => { document.querySelector('#pathDetail').hidden = true; });
        await p.locator('#pathCanvas g.node[data-id^="many:"]', { hasText: word }).click().catch(async () => p.locator('#pathCanvas g.node[data-id^="many:"]', { hasText: m.n + ' ' }).first().click());
        const ans = p.waitForResponse(x => new URL(x.url()).pathname === '/api/calls');
        await p.locator('#pathDetail .many-list li').filter({ has: p.locator('code', { hasText: new RegExp('^' + m.pick.replace('.', '\\.') + '$') }) }).locator('button').click();
        await (await ans).json();
        await p.waitForTimeout(900);
        // The reset, timed: the answer it asks for, and the box back on the canvas.
        let respAt = null;
        const t0 = Date.now();
        const resetAns = p.waitForResponse(x => new URL(x.url()).pathname === '/api/calls', { timeout: 60000 }).then(r => { respAt = Date.now() - t0; return r; });
        await p.click('#pathResetChoices');
        const tClick = Date.now() - t0;
        const boxBack = n => [...document.querySelectorAll('#pathCanvas g.node[data-id^="many:"]')].some(x => x.textContent.includes(n + ' '));
        // Poll the box every 50 ms, recording whether it was there at 900 ms after the click (as the battery checks).
        let at900 = null, boxAt = null;
        for (;;) {
          const now = Date.now() - t0;
          const there = await p.evaluate(boxBack, m.n);
          if (at900 === null && now >= 900 + tClick) at900 = there;
          if (there && boxAt === null) boxAt = now;
          if ((boxAt !== null && at900 !== null) || now > 30000) break;
          await p.waitForTimeout(50);
        }
        await resetAns;
        total++; if (!at900) late++;
        const rec = { k, lang, caso: m.name, clique: tClick, resp: respAt, box: boxAt, at900 };
        // The battery's next step after the last case: edge for fix_asterisks, right after the 900 ms (no extra wait here
        // beyond what the poll took, so this only says something when at900 is false and the answer was still pending).
        fs.appendFileSync(OUTF, JSON.stringify(rec) + '\n');
        console.log(JSON.stringify(rec));
      }
      // Separately: the battery's exact order (reset, 900 ms, edge) once per page, to see which answer edge() catches.
      {
        const m = MANY[1], sd = SEEDS[m.where]; // another seed than the last case: the page skips a same-seed openPath
        await edge(p, sd.seed, sd.text, m.where);
        await p.evaluate(() => { document.querySelector('#pathDetail').hidden = true; });
        await p.locator('#pathCanvas g.node[data-id^="many:"]', { hasText: new RegExp('^' + m.n + ' (candidatas|candidates)$') }).click({ timeout: 5000 }).catch(async () => p.locator('#pathCanvas g.node[data-id^="many:"]', { hasText: m.n + ' ' }).first().click());
        const ans = p.waitForResponse(x => new URL(x.url()).pathname === '/api/calls');
        await p.locator('#pathDetail .many-list li').filter({ has: p.locator('code', { hasText: /^Discord\.raise_for_response$/ }) }).locator('button').click();
        await (await ans).json(); await p.waitForTimeout(900);
        await p.click('#pathResetChoices'); await p.waitForTimeout(900);
        const w = 'hc/integrations/slack/transport.py:72', fx = SEEDS[w];
        const r = await edge(p, fx.seed, fx.text, w);
        const rec = { k, lang, caso: 'ordem da bateria: reset, 900 ms, edge(fix_asterisks)', link: !!r.link, pegou: r.caughtSeed === fx.seed ? 'a resposta do fix_asterisks' : 'a resposta do reset (outra semente)' };
        if (!r.link) wrong++;
        fs.appendFileSync(OUTF, JSON.stringify(rec) + '\n'); console.log(JSON.stringify(rec));
      }
      await context.close();
    }
  } finally { await browser.close(); s.stop(); }
  console.log(`\n${total} limpezas, ${late} sem a caixa aos 900 ms; ${2 * K} vezes a ordem da bateria, ${wrong} com o link vazio`);
})().catch(e => { console.error(e); process.exit(1); });
