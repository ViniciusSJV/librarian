// Mudança 4: onde o tipo escrito do receptor (receiver_types) muda, mesmo sem mudar a resposta.
const fs = require('fs'); const S = process.argv[2];
const read = f => fs.readFileSync(`${S}/med/${f}.jsonl`, 'utf8').trim().split('\n').map(JSON.parse);
for (const p of ['hc', 'rt']) {
  const a = read(`${p}-base`), b = read(`${p}-m4`); let n = 0;
  for (let i = 0; i < a.length; i++) if (JSON.stringify(a[i].d.rtypes) !== JSON.stringify(b[i].d.rtypes)) { n++; console.log(p, `${a[i].path}:${a[i].line}`, a[i].text.split('\n')[0].slice(0, 50), JSON.stringify(a[i].d.rtypes), '->', JSON.stringify(b[i].d.rtypes), '| resposta:', a[i].a.unresolved ? 'lacuna:' + a[i].a.unresolved[0] : a[i].a.certainty + ':' + a[i].a.resolution); }
  console.log(p, 'tipo do receptor muda em', n);
}
