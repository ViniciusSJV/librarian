// SCRATCH (passo 4b, Parada 1): each changed Rust call against the rust-analyzer SCIP index of the 2.4e
// gabarito (the ruler only): the symbol the index references at the called method's name.
//   node scip-check.js <scratch> <mudancas.json> <renderer.scip> <renderer folder>
const fs = require('fs'), path = require('path');
const { parse } = require('C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/gabarito/scip.js');
const [S, MUD, SCIP, RT] = process.argv.slice(2);
const src = {};
const lines = p => (src[p] ??= fs.readFileSync(path.join(RT, p)));
// byte offset of (line, utf8 column)
const lineStarts = {};
const byteOf = (p, line, col) => {
  const b = lines(p);
  const ls = (lineStarts[p] ??= (() => { const a = [0]; for (let i = 0; i < b.length; i++) if (b[i] === 10) a.push(i + 1); return a; })());
  return ls[line] + col;
};
const refs = new Map();
for (const d of parse(SCIP).documents)
  for (const o of d.occurrences) {
    if (!o.symbol || o.symbol.startsWith('local ') || (o.roles & 1)) continue;
    refs.set(`${d.path}@${byteOf(d.path, o.line, o.start)}`, o.symbol);
  }
// the called name's offset in a call's text (as tracejadas.js does)
const callName = t => {
  let head = t;
  const close = (open, ch) => { let depth = 0; for (let i = head.length - 1; i >= 0; i--) { if (head[i] === ch) depth++; else if (head[i] === open) { depth--; if (depth === 0) return i; } } return -1; };
  if (head.endsWith(')')) { const i = close('(', ')'); if (i < 0) return null; head = head.slice(0, i); }
  head = head.replace(/\s+$/, '');
  if (head.endsWith('>')) { const i = close('<', '>'); if (i >= 0) head = head.slice(0, i).replace(/::$/, ''); }
  const name = head.match(/[\p{L}\p{N}_]+$/u)?.[0];
  return name ? { name, offset: Buffer.byteLength(head) - Buffer.byteLength(name) } : null;
};
// "impl Equivalence<f64> for f64::equivalent" -> {type:'f64', trait:'Equivalence', name:'equivalent'}
const fromLabel = l => {
  const m = l.match(/^impl (.+?)::([A-Za-z_0-9]+)$/); if (!m) { const t = l.match(/^([A-Za-z_0-9]+)::([A-Za-z_0-9]+)$/); return t ? { type: null, trait: t[1], name: t[2] } : { raw: l }; }
  const [tr, ty] = m[1].includes(' for ') ? m[1].split(' for ') : [null, m[1]];
  return { type: ty.replace(/\s/g, ''), trait: tr && tr.replace(/<.*$/, ''), name: m[2] };
};
// "renderer 0.1.0 equivalent/impl#[f64][`Equivalence<Self>`]equivalent()." -> same shape
const fromScip = s => {
  const m = s.match(/impl#\[(.+?)\](?:\[(.+?)\])?([A-Za-z_0-9]+)\(\)\.$/); if (!m) { const t = s.match(/\/([A-Za-z_0-9]+)#([A-Za-z_0-9]+)\(\)\.$/); return t ? { type: null, trait: t[1], name: t[2] } : { raw: s }; }
  return { type: m[1].replace(/`/g, '').replace(/\s/g, ''), trait: m[2] && m[2].replace(/`/g, '').replace(/<.*$/, ''), name: m[3] };
};
const mud = JSON.parse(fs.readFileSync(MUD, 'utf8')).rt;
const rows = [];
for (const { a, b } of mud) {
  const t = lines(b.path).toString('utf8', b.start, b.end);
  const cn = callName(t);
  const s = cn && refs.get(`${b.path}@${b.start + cn.offset}`);
  const want = fromLabel(b.targets[0].label), got = s ? fromScip(s) : null;
  const ok = !!got && !want.raw && !got.raw && want.name !== undefined && got.type === want.type && (got.trait ?? null) === (want.trait ?? null) && got.name === want.name;
  rows.push({ at: `${b.path}:${b.line}`, text: b.text.split('\n')[0].slice(0, 70), antes: `${a.res}${a.how ? ':' + a.how : ''} (${a.targets.length})`, depois: b.targets[0].label, scip: s ? s.replace(/^rust-analyzer cargo renderer 0\.1\.0 /, '') : null, confere: ok, usado: b.ptype?.used ?? [], ptype: b.ptype });
}
fs.writeFileSync(path.join(S, 'scip-check.json'), JSON.stringify(rows, null, 1));
console.log('mudancas', rows.length, 'conferem com o SCIP', rows.filter(r => r.confere).length);
for (const r of rows.filter(r => !r.confere)) console.log('NAO CONFERE', JSON.stringify(r));
