// DEC-30 check of step 2.4a in the flowchart ("o que chama?"): a plain call settled by the scope (`scope`,
// Python and Rust, one of them an instantiation that runs its `__init__`), one settled by an import of the file
// (`import`, above the limit) and a `unique` the scope confirms, on the real page against a studio over a copy of
// .studio (isolated root), compared with the /api/calls answer the page itself received; the inventory's step
// text. PT and EN, light and dark theme, narrow screen. Nothing is written. (From tela-23b.js.)
//   node tela-24a.js   (needs seeds.json, written by seeds24a.js)
const path = require('path');
const fs = require('fs');
const L = require('C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/lib.js');
const { chromium } = require(L.playwright());
const REPO = 'C:/Users/beatl/Documents/Projetos/librarian';
const OUT = process.env.TELA_OUT || path.join(require('os').tmpdir(), 'tela-24a');
fs.mkdirSync(OUT, { recursive: true });
const RT = 'C:/Users/beatl/Documents/Projetos/renderer', HC = 'C:/Users/beatl/Documents/Projetos/pilotos/healthchecks';
const HOOK = "window.__t = { state, studio, t, STRINGS, selectNode, openPath, loadElk }; if (location.hash === '#debug')";
// RD-170: set when the Path view shows path.elkFailed; the battery stops with it.
let elkStop = null;
let fails = 0, passes = 0;
const ok = (n, pass, d = '') => { console.log(`${pass ? 'PASSA' : 'FALHA'}  ${n}${d ? '  -> ' + String(d).slice(0, 1200) : ''}`); if (pass) passes++; else { fails++; process.exitCode = 1; } };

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
async function pageOnce(browser, base, { locale = 'pt-BR', width = 1440, height = 900, lang } = {}) {
  const context = await browser.newContext({ viewport: { width, height }, locale });
  if (lang) await context.addInitScript(l => { try { localStorage.setItem('librarian.lang', l); } catch { } }, lang);
  const p = await context.newPage(), errors = [], writes = [];
  p.on('pageerror', e => errors.push(e.message));
  p.on('request', r => { const u = new URL(r.url()); if (r.method() !== 'GET' && !['/api/calls', '/api/project'].includes(u.pathname)) writes.push(`${r.method()} ${u.pathname}`); });
  await p.route(u => new URL(u).pathname === '/', async r => { const x = await r.fetch(); r.fulfill({ response: x, body: (await x.text()).replace("if (location.hash === '#debug')", HOOK) }); });
  // RD-170: if the Path view ever says the ELK did not load, the battery stops, saying so, instead of failing a drawing check.
  await p.exposeFunction('__elkStop', text => { if (elkStop) return; elkStop = `PARA  o ELK não carregou: a vista Caminho mostrou "${text}" (RD-170)`; console.log(elkStop); process.exitCode = 1; context.close().catch(() => { }); });
  const why = await opened(p, `${base}/`);
  if (why) { await context.close(); if (why.cdn) return why; throw new Error(`a página não abriu: ${why.other}`); }
  await p.evaluate(() => { const note = document.querySelector('#pathNote'), said = __t.STRINGS['path.elkFailed'];
    new MutationObserver(() => { if (said.includes(note.textContent)) window.__elkStop(note.textContent); }).observe(note, { childList: true, characterData: true, subtree: true }); });
  return { p, errors, writes, context };
}
async function open(p, root) {
  await p.evaluate(r => { document.querySelector('#projectPath').value = r; document.querySelector('#openProject').click(); }, root);
  await p.waitForFunction(() => __t.studio.run && __t.state.nodes.length && !document.querySelector('#openProject').disabled, null, { timeout: 180000 });
  await p.waitForTimeout(800);
}
// Opens "o que chama?" from the symbol, waits for the page's own /api/calls answer and clicks (a real mouse
// click) the drawn line whose call is `text` at `where`. Returns the detail text and the link the API gave.
async function edge(p, seed, text, where) {
  if (!(await p.evaluate(id => __t.state.index.has(id), seed))) return { error: `semente fora do grafo: ${seed}` };
  await p.evaluate(() => { document.querySelector('#pathDepth').value = '1'; });
  // A call written in test code is hidden by default ("sem testes"): by its file (Python) or by its
  // owner's `mod tests_*` (Rust, src/world.rs).
  const dono = Object.values(SEEDS).find(s => s.seed === seed)?.dono ?? '';
  await p.evaluate(test => { document.querySelector('#pathNoTests').checked = !test; }, /(^|\/)tests?\/|(^|\/)test_/.test(where) || /tests_|TestCase/.test(dono));
  const answer = p.waitForResponse(r => new URL(r.url()).pathname === '/api/calls' && r.request().method() === 'POST', { timeout: 60000 });
  await p.evaluate(id => __t.openPath(id, 'calls'), seed);
  const body = await (await answer).json();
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
    return { x: s.x, y: s.y, dashed: line.classList.contains('dashed') || (line.getAttribute('stroke-dasharray') ?? '') !== '' };
  }, [text, where]);
  if (!at) return { error: 'linha não desenhada', link };
  await p.mouse.click(at.x, at.y);
  await p.waitForTimeout(300);
  const detail = await p.evaluate(() => { const b = document.querySelector('#pathDetail'); return b.hidden ? null : b.innerText; });
  return { link, detail, dashed: at.dashed };
}
const said = (p, key, n) => p.evaluate(([k, n]) => __t.t(k, { n }), [key, n]);
const styleOf = p => p.evaluate(() => { const li = document.querySelector('#pathDetail li .muted:last-child'), b = document.querySelector('#pathDetail');
  const cs = getComputedStyle(li ?? b), bs = getComputedStyle(b); return { color: cs.color, bg: bs.backgroundColor, theme: document.documentElement.dataset.theme ?? '(sistema)',
    overflow: document.documentElement.scrollWidth > innerWidth, detailRight: b.getBoundingClientRect().right, width: innerWidth }; });

const SEEDS = require('./seeds.json');
const CASES = [
  { name: 'Response (escopo: classe do próprio arquivo, instancia e roda o __init__)', root: HC, where: 'hc/lib/curl.py:206', res: 'scope', to: /^Response$/, basis: 'scope', relation: 'instantiates', runs: /^Response\.__init__$/ },
  { name: 'setup_mock (escopo: def do próprio arquivo, em teste)', root: HC, where: 'hc/integrations/signal/tests/test_signal_captcha.py:66', res: 'scope', to: /^setup_mock$/, basis: 'scope', relation: 'calls' },
  { name: 'notify (import do arquivo, acima do teto, em teste)', root: HC, where: 'hc/api/tests/test_sendalerts.py:116', res: 'import', to: /^notify$/, basis: 'import', relation: 'calls', edgeNull: true },
  // Passo 4 (RD-121): o escopo que confirmava o `unique` passa a dar o rótulo e o `basis`.
  { name: 'create_check → _lookup (confirmado pelo escopo; rótulo do escopo desde o passo 4)', root: HC, where: 'hc/api/views.py:463', res: 'scope', to: /^_lookup$/, basis: 'scope', relation: 'calls' },
  { name: 'create_default_world (Rust: escopo, função do próprio mod tests)', root: RT, where: 'src/world.rs:192', res: 'scope', to: /^tests_world::create_default_world$/, basis: 'scope', relation: 'calls' },
];

(async () => {
  const studio = path.join(REPO, '.studio');
  const before = ['raytracer', 'healthchecks'].map(k => L.hashProject(studio, k).sha256);
  const root = L.copyStudio(studio, ['raytracer', 'healthchecks']);
  fs.mkdirSync(path.join(root, 'crates/librarian-studio/web'), { recursive: true });
  fs.copyFileSync(path.join(REPO, 'crates/librarian-studio/web/index.html'), path.join(root, 'crates/librarian-studio/web/index.html'));
  const bin = L.prepareBinaries(path.join(REPO, 'target/release'));
  console.log(`binário: ${L.binaryLine(bin)}`);
  const s = await L.startStudio(bin.pasta, root);
  const base = `http://127.0.0.1:${s.port}`;
  for (const r of [RT, HC]) {
    const { key } = await s.api('POST', '/api/project', { root: r });
    const { id } = await s.api('POST', '/api/generate', { key });
    console.log(`run novo ${key}: ${id}`);
  }
  const browser = await chromium.launch({ executablePath: 'C:/Program Files/Google/Chrome/Application/chrome.exe', headless: true });
  const labelOf = (p, id) => p.evaluate(id => __t.state.nodes[__t.state.index.get(id)]?.label ?? '', id);
  try {
    for (const lang of ['pt', 'en']) {
      const { p, errors, writes, context } = await page(browser, base, { locale: lang === 'pt' ? 'pt-BR' : 'en-US', lang });
      let opened = null;
      for (const c of CASES) {
        if (opened !== c.root) { await open(p, c.root); opened = c.root; }
        const sd = SEEDS[c.where];
        const r = await edge(p, sd.seed, sd.text, c.where);
        const tag = `${lang.toUpperCase()} ${c.name}`;
        if (r.error) { ok(`${tag}: desenhado e clicável`, false, `${r.error}`); continue; }
        const followedText = await said(p, `path.resolution.${c.res}`, r.link?.candidates);
        ok(`${tag}: o detalhe diz "seguida"/"followed"`, /^(seguida|followed)/m.test(r.detail ?? ''), r.detail);
        ok(`${tag}: linha cheia (seguida), não tracejada`, !r.dashed, r.dashed);
        const toLabel = await labelOf(p, r.link?.to);
        ok(`${tag}: /api/calls dá ${c.res} → ${c.to}`, r.link?.resolution === c.res && c.to.test(toLabel), JSON.stringify(r.link && { resolution: r.link.resolution, to: toLabel, basis: r.link.basis, candidate_edge: r.link.candidate_edge, candidates: r.link.candidates }));
        ok(`${tag}: basis ${c.basis}, candidate_edge ${c.edgeNull ? 'null' : 'presente'}`, r.link?.basis === c.basis && (c.edgeNull ? r.link.candidate_edge === null : typeof r.link.candidate_edge === 'string'), `${r.link?.basis} ${r.link?.candidate_edge}`);
        ok(`${tag}: o detalhe da linha diz o texto da resolução`, r.detail?.includes(followedText), `${followedText} || ${r.detail}`);
        ok(`${tag}: relation ${c.relation}`, (r.link?.relation ?? 'calls') === c.relation, r.link?.relation);
        if (c.runs) {
          const runsLabel = r.link?.runs ? await labelOf(p, r.link.runs) : null;
          ok(`${tag}: runs ${c.runs}`, c.runs.test(runsLabel ?? ''), r.link?.runs);
        }
        ok(`${tag}: nenhuma chave crua nem código sem texto`, !/path\.resolution|path\.relation|undefined|\{n\}|\{init\}/.test(r.detail ?? '') && !new RegExp(`^${c.res}$`, 'm').test(r.detail ?? ''), r.detail);
        const shot = `${lang}-${c.res}-${c.where.replace(/[/:.]/g, '_')}.png`;
        await p.screenshot({ path: path.join(OUT, shot) });
        console.log(`      [${shot}] ${r.detail?.replace(/\n/g, ' ⏎ ')}`);
      }
      const step = await said(p, 'inventory.step.scope'), help = await said(p, 'inventory.step.scope.help');
      if (lang === 'pt') ok('PT: textos novos em português', (await said(p, 'path.resolution.scope')).startsWith('seguida pelo escopo') && step === 'pelo escopo' && help.startsWith('Seguida pelo escopo'), `${step} | ${help}`);
      else ok('EN: textos novos em inglês', (await said(p, 'path.resolution.scope')).startsWith('followed by the scope') && step === 'by scope' && help.startsWith('Followed by the scope'), `${step} | ${help}`);
      ok(`${lang.toUpperCase()}: nenhum erro de página`, !errors.length, errors.join(' | '));
      ok(`${lang.toUpperCase()}: nada além de abrir o projeto (POST /api/project = store.open) e /api/calls`, !writes.length, writes.join(', '));
      await context.close();
    }
    for (const v of [{ name: 'tema escuro', width: 1440, theme: 'dark' }, { name: 'tema claro', width: 1440, theme: 'light' }, { name: 'tela estreita (390 px)', width: 390, height: 844, theme: null }]) {
      const { p, errors, context } = await page(browser, base, { width: v.width, height: v.height ?? 900, lang: 'pt' });
      await open(p, HC);
      if (v.theme) {
        for (let i = 0; i < 2 && (await p.evaluate(() => document.documentElement.dataset.theme ?? null)) !== v.theme; i++) await p.click('#theme');
      }
      const c = CASES[0];
      const r = await edge(p, SEEDS[c.where].seed, SEEDS[c.where].text, c.where);
      const st = await styleOf(p);
      await p.screenshot({ path: path.join(OUT, `pt-escopo-${v.theme ?? 'estreita'}.png`) });
      ok(`${v.name}: o detalhe aparece com o texto do escopo`, r.detail?.includes('seguida pelo escopo'), r.detail ?? r.error);
      if (v.theme) ok(`${v.name}: tema aplicado (${st.theme}), texto ${st.color} sobre ${st.bg}`, st.theme === v.theme && st.color !== st.bg, JSON.stringify(st));
      else ok(`${v.name}: sem rolagem horizontal da página`, !st.overflow, JSON.stringify(st));
      ok(`${v.name}: nenhum erro de página`, !errors.length, errors.join(' | '));
      await context.close();
    }
  } finally {
    await browser.close();
    s.stop();
  }
  const after = ['raytracer', 'healthchecks'].map(k => L.hashProject(studio, k).sha256);
  ok('.studio original igual antes e depois', JSON.stringify(before) === JSON.stringify(after));
  console.log(`\n${passes} passam, ${fails} falham. Capturas em ${OUT}`);
})().catch(e => { console.error(elkStop ?? e); process.exit(1); });
