// G3 in the flowchart ("o que chama?"): the calls not shown, by reason. Fixed on 25/11/2026 (user's decision on the old
// batteries): it starts its own studio on the synthetic project, versioned here, in PT and EN. The part over the
// Healthchecks, whose counts were those of 18/11, is retired (crates/librarian-studio/tests/tela/APOSENTADAS.md).
'use strict';
const path = require('path'), fs = require('fs'), os = require('os');
const L = require('../../../../../tools/precisao/lib.js');
const { chromium } = require(L.playwright());
const OUT = process.env.TELA_OUT || path.join(os.tmpdir(), 'tela-g3');
fs.mkdirSync(OUT, { recursive: true });
const HOOK = "window.__t = { state, studio, t, STRINGS, selectNode, openPath, loadElk }; if (location.hash === '#debug')";
// RD-170: set when the Path view shows path.elkFailed; the battery stops with it.
let elkStop = null;
let fails = 0, passes = 0;
const ok = (n, pass, d = '') => { console.log(`${pass ? 'PASSA' : 'FALHA'}  ${n}${d !== '' ? '  -> ' + String(d).slice(0, 400) : ''}`); if (pass) passes++; else { fails++; process.exitCode = 1; } };

// RD-73: opening the page. A failed request, a script error or a /api/status that is not 2xx fails the opening.
// On the first one, the page is left to settle (no request for 500 ms, at most 10 s) and every failure of this
// opening is taken. Only when ALL of them are requests to the CDN (cdn.jsdelivr.net: the page imports three.js and
// the ELK from there) is it the network, not the page: it comes back as { cdn } and the page is opened again, at most
// 3 more times, each one written out. Any other failure among them fails the opening at once.
async function opened(p, url) {
  const failures = [];
  let fail;
  const failed = new Promise(r => { fail = r; });
  const add = (cdn, why) => { failures.push({ cdn, why }); fail(); };
  p.on('requestfailed', r => add(new URL(r.url()).hostname === 'cdn.jsdelivr.net', `${r.url()} ${r.failure()?.errorText ?? ''}`));
  p.on('response', x => { if (new URL(x.url()).pathname === '/api/status' && !x.ok()) add(false, `/api/status ${x.status()}`); });
  p.on('pageerror', e => add(false, `erro de script: ${e.message}`));
  await p.goto(url);
  const ready = p.waitForFunction(() => window.__t && __t.studio.status, null, { timeout: 180000 }).then(() => 'ready');
  ready.catch(() => { });
  let elk = null;
  if (await Promise.race([ready, failed]) === 'ready') {
    // RD-170: the ELK is part of the opening. The page asks the CDN for it on the first Path view drawing
    // (index.html:6889-6895); asked here, a failure of it falls under the rule above.
    elk = await p.evaluate(() => __t.loadElk().then(() => null, e => e.message));
    if (elk === null) return null;
  }
  await p.waitForLoadState('networkidle', { timeout: 10000 }).catch(() => { });
  const all = [...failures];
  // The ELK refused with no failed request (a 404 is an answer, not the network): it is not the CDN failing.
  if (elk !== null && !all.length) all.push({ cdn: false, why: `o ELK não carregou, sem pedido falho: ${elk}` });
  const list = all.map(f => f.why).join(' | ');
  return all.every(f => f.cdn) ? { cdn: list } : { other: list };
}
async function page(...args) {
  for (let i = 1; ; i++) {
    const r = await pageOnce(...args);
    if (!r.cdn) return r;
    if (i === 4) throw new Error(/elkjs/.test(r.cdn) ? `o ELK não carregou: a página abriu 4 vezes e o CDN falhou em todas (${r.cdn})` : `a página não abriu em 4 tentativas: o CDN falhou (${r.cdn})`);
    console.log(`NOVA TENTATIVA  a abertura ${i} de 4 falhou no CDN (${r.cdn}); abre de novo`);
  }
}
async function pageOnce(browser, base, lang) {
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, locale: lang === 'pt' ? 'pt-BR' : 'en-US' });
  await context.addInitScript(l => { try { localStorage.setItem('librarian.lang', l); } catch { } }, lang);
  const p = await context.newPage(), errors = [];
  p.on('pageerror', e => errors.push(e.message));
  await p.route(u => new URL(u).pathname === '/', async r => { const x = await r.fetch(); r.fulfill({ response: x, body: (await x.text()).replace("if (location.hash === '#debug')", HOOK) }); });
  // RD-170: if the Path view ever says the ELK did not load, the battery stops, saying so, instead of failing a drawing check.
  await p.exposeFunction('__elkStop', text => { if (elkStop) return; elkStop = `PARA  o ELK não carregou: a vista Caminho mostrou "${text}" (RD-170)`; console.log(elkStop); process.exitCode = 1; context.close().catch(() => { }); });
  const why = await opened(p, `${base}/`);
  if (why) { await context.close(); if (why.cdn) return why; throw new Error(`a página não abriu: ${why.other}`); }
  await p.evaluate(() => { const note = document.querySelector('#pathNote'), said = __t.STRINGS['path.elkFailed'];
    new MutationObserver(() => { if (said.includes(note.textContent)) window.__elkStop(note.textContent); }).observe(note, { childList: true, characterData: true, subtree: true }); });
  return { p, errors, context };
}

(async () => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'librarian-g3-')), syn = path.join(root, 'projeto');
  fs.cpSync(path.join(__dirname, 'synthetic'), syn, { recursive: true });
  fs.mkdirSync(path.join(root, '.studio/projects'), { recursive: true });
  fs.mkdirSync(path.join(root, 'crates/librarian-studio/web'), { recursive: true });
  fs.copyFileSync(path.join(L.REPO, 'crates/librarian-studio/web/index.html'), path.join(root, 'crates/librarian-studio/web/index.html'));
  const bin = L.prepareBinaries(path.join(L.REPO, 'target/release'));
  console.log(`binário: ${L.binaryLine(bin)}`);
  const s = await L.startStudio(bin.pasta, root);
  // Step 3 (RD-116): a new folder gets a key.
  const { key } = await s.api('POST', '/api/project', { root: syn, key: 'sintetico' });
  await s.api('POST', '/api/generate', { key });
  const browser = await chromium.launch({ executablePath: 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true });
  try {
    for (const lang of ['pt', 'en']) {
      const T = (pt, en) => lang === 'pt' ? pt : en, tag = x => `${lang.toUpperCase()} ${x}`;
      const { p, errors, context } = await page(browser, `http://127.0.0.1:${s.port}`, lang);
      await p.evaluate(r => { document.querySelector('#projectPath').value = r; document.querySelector('#openProject').click(); }, syn);
      await p.waitForFunction(() => __t.studio.run && __t.state.nodes.length && !document.querySelector('#openProject').disabled, null, { timeout: 180000 });
      await p.waitForTimeout(800);
      const answer = p.waitForResponse(r => new URL(r.url()).pathname === '/api/calls');
      await p.evaluate(() => { document.querySelector('#pathDepth').value = '1'; __t.openPath(__t.state.nodes.find(n => n.category === 'symbol' && n.label === 'seed').id, 'calls'); });
      const body = await (await answer).json();
      await p.waitForFunction(() => { const n = document.querySelector('#pathNote').textContent; return n && !/Seguindo|Following/.test(n); }, null, { timeout: 60000 });
      await p.waitForTimeout(500);
      const v = await p.evaluate(() => { const box = document.querySelector('#pathUnresolved'); box.open = true; return { note: document.querySelector('#pathNote').textContent, hidden: box.hidden, summary: box.querySelector('summary').textContent,
        groups: [...box.querySelectorAll('h4')].map(h => ({ title: h.textContent, why: h.nextElementSibling.textContent, items: [...h.nextElementSibling.nextElementSibling.querySelectorAll('li')].map(li => li.textContent) })) }; });
      await p.screenshot({ path: path.join(OUT, `${lang}-node-limit.png`) });
      const limited = v.groups.find(g => g.title.startsWith(T('Omitidas pelo limite', 'Left out by the point limit')));
      // The group titles of the page (path.unresolved.title.*), exactly.
      const none = v.groups.find(g => g.title.startsWith(T('Sem candidato no projeto (', 'No candidate in the project (')));
      const count = r => body.unresolved.filter(u => u.reason === r).length;
      ok(tag('a seção mostra a contagem da resposta'), !v.hidden && v.summary.startsWith(T(`Chamadas não apresentadas: ${body.unresolved.length} `, `Calls not shown: ${body.unresolved.length} `)), v.summary);
      ok(tag('node_limit em grupo próprio, 11 itens, como limite de apresentação'), count('NODE_LIMIT') === 11 && limited?.items.length === 11 && T(/não ambiguidade/, /not ambiguity/).test(limited.why) && T(/120 pontos/, /120 points/).test(limited.why), JSON.stringify(limited).slice(0, 300));
      // Since step 2.2 (DEC-38, a34059c) the text of `unique` starts with "entre as declarações que a forma da chamada
      // alcança"; until then it was "seguida: o nome só combina". The end, "o nome só combina com esta", is the same.
      // Since step 4 (RD-121) the scope of the file confirms each fN(): the text is the scope's.
      ok(tag('cada item diz o alvo e a resolução original'), limited?.items.every(i => T(/seria f\d+ · seguida pelo escopo: .*é esta definição/, /would be f\d+ · followed by the scope: .*it is this definition/).test(i)), limited?.items[0]);
      ok(tag('items[0] em sem candidato'), none?.items.some(i => i.startsWith('items[0]')), JSON.stringify(none)?.slice(0, 200));
      ok(tag('sem candidato não se diz externa'), T(/não diz que a chamada é externa/, /does not say the call is external/).test(none?.why ?? ''), none?.why);
      ok(tag('o aviso de truncado continua na nota'), T(/Parou no teto de 120 pontos/, /Stopped at the cap of 120 points/).test(v.note), v.note);
      ok(tag('nenhum erro de página'), !errors.length, errors.join(' | '));
      await context.close();
    }
  } finally {
    await browser.close(); s.stop();
    // The temporary root (a copy of the synthetic project and the studio's run); on Windows the studio may still hold a
    // file for a moment.
    for (let i = 0; i < 20; i++) { try { fs.rmSync(root, { recursive: true, force: true }); break; } catch { await new Promise(z => setTimeout(z, 250)); } }
    if (fs.existsSync(root)) console.log(`aviso: a pasta temporária ficou: ${root}`);
  }
  console.log(`${passes} passam, ${fails} falham. Capturas em ${OUT}`);
})().catch(e => { console.error(elkStop ?? e); process.exit(1); });
