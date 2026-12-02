// Step 3, Parada 2 (read only): the identities a v10 graph records, checked.
//   node confere-v10.js <graph-v2.json> <rust|python> [--scip <defs.json>] [--parada1 <run dir of the reference run>] [<fixture>...]
// - symbols: every one has an identity; repeated identities only among order-marked ones;
// - occurrences: every one has an identity; (owner, family, callee_text, order) never repeats;
// - with --scip (Rust): each symbol's descriptors against the SCIP definition inside it (the file path prefix removed);
// - with --parada1: the identities against those ident.js computed in Parada 1 over the reference run
//   (Python modules written with backticks since RD-109);
// - fixtures: each distinct occKey falls on exactly one call and on a distinct identity (RD-115).
'use strict';
const fs = require('fs'), path = require('path');
const args = process.argv.slice(2);
const [GRAPH, LANG] = args;
const opt = k => { const i = args.indexOf(k); return i < 0 ? null : args.splice(i, 2)[1]; };
const SCIP = opt('--scip'), P1 = opt('--parada1');
const FIX = args.slice(2);
const g = JSON.parse(fs.readFileSync(GRAPH, 'utf8'));
const CALLS = new Set(['call_observed', 'method_call_observed']);
const nodes = Object.values(g.nodes).filter(n => n.language === LANG);
const syms = nodes.filter(n => n.category === 'symbol'), occs = nodes.filter(n => n.category === 'occurrence');
const declared = {}; for (const e of g.edges) if (e.kind === 'declares') declared[e.to] = e.evidence;
const observed = {}; for (const e of g.edges) if (e.kind === 'observes') observed[e.to] = e.evidence;

const out = [];
const say = s => { out.push(s); console.log(s); };
const missing = syms.filter(n => !n.identity).length;
const byId = {}; for (const n of syms) (byId[n.identity] = byId[n.identity] || []).push(n);
const repeated = Object.values(byId).filter(v => v.length > 1);
say(`${LANG}: ${syms.length} symbols; without identity ${missing}; distinct ${Object.keys(byId).length}; repeated identities ${repeated.length}; order-marked ${syms.filter(n => n.order_dependent).length}`);
for (const n of syms.filter(n => n.order_dependent)) say(`   order: ${declared[n.id].path}:${declared[n.id].start_line} ${n.kind} ${n.identity}`);

const key = n => JSON.stringify([n.occurrence.owner, CALLS.has(n.kind) ? 'call' : n.kind, n.occurrence.callee_text, n.occurrence.order]);
const occMissing = occs.filter(n => !n.occurrence).length;
const ok = {}; for (const n of occs.filter(n => n.occurrence)) (ok[key(n)] = ok[key(n)] || []).push(n);
const calls = occs.filter(n => CALLS.has(n.kind));
const marked = calls.filter(n => n.order_dependent).length;
say(`occurrences: ${occs.length} (calls ${calls.length}); without identity ${occMissing}; repeated identities ${Object.values(ok).filter(v => v.length > 1).length}; calls with the order mark ${marked} (${(100 * marked / calls.length).toFixed(1)} %); inside a lambda or closure: ${occs.filter(n => n.inside_lambda).length} (calls ${calls.filter(n => n.inside_lambda).length})`);

if (SCIP) {
  const defs = JSON.parse(fs.readFileSync(SCIP, 'utf8')).filter(d => !d.symbol.startsWith('local '));
  const D = s => s.split(' ').slice(4).join(' ');
  const byPath = {}; for (const d of defs) (byPath[d.path] = byPath[d.path] || []).push(d);
  let same = 0, none = 0; const diff = [];
  for (const n of syms) {
    const ev = declared[n.id], mine = n.identity.replace(/^`[^`]*`\//, '');
    const cands = (byPath[ev.path] || []).filter(d => d.line >= ev.start_line && d.line <= ev.end_line);
    if (cands.some(d => D(d.symbol) === mine)) { same++; continue; }
    // the definition of this symbol: same name at the end of the descriptor, in its range
    const name = n.label.split('::').pop();
    const own = cands.filter(d => D(d.symbol).includes(name));
    if (!own.length || n.kind === 'impl') { none++; continue; }
    diff.push(`${ev.path}:${ev.start_line} ${n.kind} mine=${mine} scip=${own.map(d => D(d.symbol)).join(' | ')}`);
  }
  say(`against the SCIP index: same ${same}; no definition of its own in the index ${none}; different ${diff.length}`);
  for (const d of diff.slice(0, 30)) say('   ' + d);
}

if (P1) {
  process.argv = [process.argv[0], 'ident.js', P1, LANG, 'k'];
  const log = console.log; console.log = () => {};
  const { identity, occIdentity } = require('./ident.js');
  console.log = log;
  // Parada 1's script wrote two things differently from what was decided: the Python module, escaped per segment
  // (RD-109 escapes the whole dotted name), and the order of an impl block inside its brackets (`impl#[T(+1)]`,
  // now `impl#[T](+1)`). Both are rewritten here before comparing.
  const fix = d => {
    if (LANG === 'python') d = d.replace(/^((?:`[^`]*`|[^/`])+)\//, (m, mod) => { const plain = mod.replace(/`/g, ''); return (/^[A-Za-z0-9_+$-]+$/.test(plain) ? plain : '`' + plain + '`') + '/'; });
    return d.replace(/\[([^\]]*)\(\+(\d+)\)\]/g, '[$1](+$2)');
  };
  // RD-114 changed Parada 1's rule in one point: spaces inside strings stay. A difference only in spaces is expected.
  const onlySpaces = (a, b) => a.replace(/\s+/g, '') === b.replace(/\s+/g, '');
  // the reference run (v8) and the v10 graph have the same symbols by proof id when the sources are the same
  let same = 0, diffs = [], absent = 0;
  for (const [id, full] of identity) {
    const n = g.nodes[id]; if (!n) { absent++; continue; }
    const mine = fix(full.split(' . ')[1]);
    if (n.identity === mine) same++; else diffs.push(`${id.slice(-30)} parada1=${mine} v10=${n.identity}`);
  }
  say(`symbols against Parada 1: same ${same}; different ${diffs.length}; absent from the v10 graph ${absent}`);
  for (const d of diffs.slice(0, 10)) say('   ' + d);
  let osame = 0, spaces = [], odiff = [], oabs = 0;
  for (const [id, j] of occIdentity) {
    const o = JSON.parse(j), n = g.nodes[id]; if (!n || !n.occurrence) { oabs++; continue; }
    const p1 = [fix(o.owner.split(' . ')[1]), o.callee_text, o.order];
    const v10 = [n.occurrence.owner, n.occurrence.callee_text, n.occurrence.order];
    const line = `${n.kind} parada1=${JSON.stringify(p1)} v10=${JSON.stringify(v10)}`;
    if (JSON.stringify(p1) === JSON.stringify(v10)) osame++;
    else if (p1[0] === v10[0] && p1[2] === v10[2] && onlySpaces(p1[1], v10[1])) spaces.push(line);
    else odiff.push(line);
  }
  say(`occurrences against Parada 1: same ${osame}; only spaces inside strings kept (RD-114) ${spaces.length}; other differences ${odiff.length}; absent ${oabs}`);
  for (const d of spaces.slice(0, 4)) say('   spaces: ' + d);
  for (const d of odiff.slice(0, 20)) say('   ' + d);
}

const bySpan = {};
for (const n of calls) { const ev = observed[n.id]; (bySpan[`${ev.path}@${ev.start_byte}-${ev.end_byte}`] = bySpan[`${ev.path}@${ev.start_byte}-${ev.end_byte}`] || []).push(n); }
const paths = new Set(nodes.filter(n => n.category === 'source').map(n => n.label));
for (const f of FIX) {
  const entries = (JSON.parse(fs.readFileSync(f, 'utf8')).chamadas || []).filter(x => x.ocorrencia && paths.has(x.ocorrencia.split('@')[0]));
  const keys = [...new Set(entries.map(x => x.ocorrencia))];
  const repeatedKeys = keys.filter(k => entries.filter(x => x.ocorrencia === k).length > 1).map(k => `${k} (${entries.filter(x => x.ocorrencia === k).map(x => x.id).join(', ')})`);
  const notOne = keys.filter(k => (bySpan[k] || []).length !== 1);
  const ids = {}; for (const k of keys) if ((bySpan[k] || []).length === 1) (ids[key(bySpan[k][0])] = ids[key(bySpan[k][0])] || []).push(k);
  const coll = Object.values(ids).filter(v => v.length > 1);
  say(`${path.basename(f)}: ${entries.length} entries, ${keys.length} distinct occKeys; not on exactly one call ${notOne.length}; collisions ${coll.length}; occKey repeated in the fixture: ${repeatedKeys.join('; ') || 'none'}`);
  for (const c of coll) say('   COLLISION ' + c.join(' '));
}
