// Passo pequeno das baterias 2, Parada 2 (RD-170, D1 = A): the ELK enters the opening of the 9 batteries of docs/reports/,
// under the RD-73 rule, and the battery stops, saying so, if the Path view ever shows path.elkFailed. Applies the same
// edits to each file; every old text must occur exactly once, or nothing is written for that file.
//   node docs/reports/baterias-2/dados/aplica-elk.js
const fs = require('fs'), path = require('path');
const REPO = path.resolve(__dirname, '../../../..');
const FILES = ['2.1/tela-21.js', '2.2/tela-22.js', '2.3/tela-23.js', '2.3b/tela-23b.js', '2.4a/tela-24a.js', '2.4c/tela-24c.js', '2.4d0/tela-24d0.js', '2.4d/tela-24d.js']
  .map(f => `docs/reports/fase-2/dados/${f}`).concat('docs/reports/piloto-1b/dados/g3/tela-g3.js');

const EDITS = [
  // 1. The hook also exposes the page's loadElk (index.html:6889), and the battery keeps why it stopped.
  [/^(const HOOK = "window\.__t = \{ state, studio, t, STRINGS, selectNode, openPath)(.*)$/m, (_, a, b) => `${a}, loadElk${b}\n// RD-170: set when the Path view shows path.elkFailed; the battery stops with it.\nlet elkStop = null;`],
  // 2. opened(): after the page is ready, the ELK is asked for, as part of the opening.
  [`  if (await Promise.race([ready, failed]) === 'ready') return null;
  await p.waitForLoadState('networkidle', { timeout: 10000 }).catch(() => { });
  const all = [...failures], list = all.map(f => f.why).join(' | ');`,
  `  let elk = null;
  if (await Promise.race([ready, failed]) === 'ready') {
    // RD-170: the ELK is part of the opening. The page asks the CDN for it on the first Path view drawing
    // (index.html:6889-6895); asked here, a failure of it falls under the rule above.
    elk = await p.evaluate(() => __t.loadElk().then(() => null, e => e.message));
    if (elk === null) return null;
  }
  await p.waitForLoadState('networkidle', { timeout: 10000 }).catch(() => { });
  const all = [...failures];
  // The ELK refused with no failed request (a 404 is an answer, not the network): it is not the CDN failing.
  if (elk !== null && !all.length) all.push({ cdn: false, why: \`o ELK não carregou, sem pedido falho: \${elk}\` });
  const list = all.map(f => f.why).join(' | ');`],
  // 3. page(): the 4th failure says it is the ELK when it is.
  ["    if (i === 4) throw new Error(`a página não abriu em 4 tentativas: o CDN falhou (${r.cdn})`);",
   "    if (i === 4) throw new Error(/elkjs/.test(r.cdn) ? `o ELK não carregou: a página abriu 4 vezes e o CDN falhou em todas (${r.cdn})` : `a página não abriu em 4 tentativas: o CDN falhou (${r.cdn})`);"],
  // 4. pageOnce(): the binding before opening, the watch on the note after.
  ["  const why = await opened(p, `${base}/`);\n  if (why) { await context.close(); if (why.cdn) return why; throw new Error(`a página não abriu: ${why.other}`); }\n",
   "  // RD-170: if the Path view ever says the ELK did not load, the battery stops, saying so, instead of failing a drawing check.\n"
   + "  await p.exposeFunction('__elkStop', text => { if (elkStop) return; elkStop = `PARA  o ELK não carregou: a vista Caminho mostrou \"${text}\" (RD-170)`; console.log(elkStop); process.exitCode = 1; context.close().catch(() => { }); });\n"
   + "  const why = await opened(p, `${base}/`);\n  if (why) { await context.close(); if (why.cdn) return why; throw new Error(`a página não abriu: ${why.other}`); }\n"
   + "  await p.evaluate(() => { const note = document.querySelector('#pathNote'), said = __t.STRINGS['path.elkFailed'];\n"
   + "    new MutationObserver(() => { if (said.includes(note.textContent)) window.__elkStop(note.textContent); }).observe(note, { childList: true, characterData: true, subtree: true }); });\n"],
  // 5. The last catch says why it stopped.
  [/^\}\)\(\)\.catch\(e => \{ console\.error\(e\); process\.exit\((\d)\); \}\);$/m, (_, n) => `})().catch(e => { console.error(elkStop ?? e); process.exit(${n}); });`],
];

let bad = 0;
for (const f of FILES) {
  const file = path.join(REPO, f);
  let s = fs.readFileSync(file, 'utf8');
  const crlf = s.includes('\r\n');
  if (crlf) s = s.replace(/\r\n/g, '\n');
  const miss = [];
  for (const [from, to] of EDITS) {
    const n = typeof from === 'string' ? s.split(from).length - 1 : (s.match(new RegExp(from.source, 'gm')) ?? []).length;
    if (n !== 1) { miss.push(`${String(from).slice(0, 50)}… ${n}x`); continue; }
    s = typeof from === 'string' ? s.replace(from, () => to) : s.replace(from, to);
  }
  if (miss.length) { bad++; console.log(`NÃO MUDOU ${f}: ${miss.join(' | ')}`); continue; }
  fs.writeFileSync(file, crlf ? s.replace(/\n/g, '\r\n') : s);
  console.log(`mudou ${f}`);
}
process.exit(bad ? 1 : 0);
