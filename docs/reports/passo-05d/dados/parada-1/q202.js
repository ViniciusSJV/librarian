// As chamadas do ray tracer com o tipo do receptor pelo retorno (by_return Named/Class), pela resposta.
const fs = require('fs'); const S = process.argv[2];
const read = f => fs.readFileSync(`${S}/med/${f}.jsonl`, 'utf8').trim().split('\n').map(JSON.parse);
for (const p of ['rt', 'hc']) {
  const xs = read(`${p}-base`).filter(x => x.d.by_return && /^(Named|Class)/.test(x.d.by_return));
  const t = {};
  for (const x of xs) { const k = x.a.out ? 'fora' : x.a.unresolved ? 'lacuna' : `${x.a.certainty}:${x.a.resolution}:${x.a.targets.length}${x.a.reason ? ':' + x.a.reason : ''}`; (t[k] ||= []).push(x); }
  console.log(p, 'com tipo pelo retorno:', xs.length);
  for (const [k, v] of Object.entries(t)) { console.log('  ', v.length, k); if (v.length < 6) for (const x of v) console.log('       ', `${x.path}:${x.line}`, x.text.split('\n')[0].slice(0, 70), x.d.by_return, '->', x.a.targets.map(t => t.label).join(' | ')); }
}
