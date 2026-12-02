// Proposed identities (step 3, Parada 1) over a stored run: symbols and occurrences, plus the occKey check.
// Read only: reads the edition and graph-v2.json of a run and the fixtures. Usage:
//   node ident.js <run dir> <rust|python> <project key> <fixture...>
'use strict';
const fs = require('fs'), path = require('path');
const [RUN, LANG, KEY, ...FIX] = process.argv.slice(2);
const E = path.join(RUN, 'edition');
const rd = f => fs.readFileSync(path.join(E, f), 'utf8').trim().split('\n').map(JSON.parse);
const src = Object.fromEntries(rd('sources.jsonl').map(s => [s.id, s]));
const chunks = Object.fromEntries(rd('chunks.jsonl').map(c => [c.id, c]));
const syms = rd('symbols.jsonl').filter(s => src[s.source_id].language === LANG);
const snap = {}; const bytes = id => snap[id] || (snap[id] = fs.readFileSync(path.join(E, 'snapshots', src[id].sha256)));
const G = JSON.parse(fs.readFileSync(path.join(RUN, 'graph-v2.json'), 'utf8'));
const ident = s => /^[A-Za-z_][A-Za-z0-9_]*$/.test(s) ? s : '`' + s.replace(/`/g, '``') + '`';

// ---------- symbol descriptors ----------
const OPS_SELF = new Set(['Add', 'Sub', 'Mul', 'Div', 'Rem', 'BitAnd', 'BitOr', 'BitXor', 'Shl', 'Shr',
  'AddAssign', 'SubAssign', 'MulAssign', 'DivAssign', 'RemAssign', 'BitAndAssign', 'BitOrAssign', 'BitXorAssign', 'ShlAssign', 'ShrAssign', 'PartialEq', 'PartialOrd']);
function rustTrait(trait, self) {
  // last path segment, generic arguments as written, the self type written as Self, std defaults Rhs = Self
  const lt = trait.indexOf('<');
  const head = (lt < 0 ? trait : trait.slice(0, lt)).split('::').pop().trim();
  let args = lt < 0 ? null : trait.slice(lt + 1, trait.lastIndexOf('>')).split(',').map(a => a.trim() === self ? 'Self' : a.trim()).join(', ');
  if (args === null && OPS_SELF.has(head)) args = 'Self';
  return args === null ? head : `${head}<${args}>`;
}
function rustRoot(p) {
  // [prefix descriptor, module parts]: the library under src/ (not main.rs, not bin/); every other file is a crate root of its own
  if (/^src\/(main\.rs|bin\/)/.test(p) || !p.startsWith('src/')) return [ident(p) + '/', []];
  const m = p.match(/^src\/(.*)\.rs$/)[1];
  if (m === 'lib') return ['', []];
  const parts = m.split('/'); if (parts[parts.length - 1] === 'mod') parts.pop();
  return ['', parts];
}
function rustDescriptors() {
  const out = new Map();
  // rebuild each symbol's scope chain from containment (chunks of the same file)
  const byFile = {};
  for (const s of syms) (byFile[s.source_id] = byFile[s.source_id] || []).push(s);
  for (const [sid, list] of Object.entries(byFile)) {
    const p = src[sid].path, [prefix, mods] = rustRoot(p);
    const ch = s => chunks[s.chunk_id];
    for (const s of list) {
      const chain = list.filter(o => o !== s && ch(o).start_byte <= ch(s).start_byte && ch(o).end_byte >= ch(s).end_byte && !(ch(o).start_byte === ch(s).start_byte && ch(o).end_byte === ch(s).end_byte))
        .sort((a, b) => (ch(b).end_byte - ch(b).start_byte) - (ch(a).end_byte - ch(a).start_byte));
      chain.push(s);
      let d = prefix + mods.map(m => ident(m) + '/').join('');
      for (let i = 0; i < chain.length; i++) {
        const x = chain[i];
        // rust-analyzer: an item inside a function body belongs to the enclosing module (seen: digest, leaves)
        if (i < chain.length - 1 && /^(function|method|trait_method)$/.test(x.kind)) continue;
        if (x.kind === 'impl') {
          const m = x.name.match(/^impl (.+) for (.+)$/s);
          d += m ? `impl#[${ident(m[2])}][${ident(rustTrait(m[1], m[2]))}]` : `impl#[${ident(x.name.slice(5))}]`;
          continue;
        }
        d += ident(x.name) + ({ module: '/', function: '().', method: '().', trait_method: '().', field: '.', const: '.', static: '.', variant: '#' }[x.kind] || '#');
      }
      out.set(s.id, d);
    }
  }
  return out;
}
function pyDescriptors() {
  const out = new Map();
  const kindAt = {};
  for (const s of syms) (kindAt[src[s.source_id].path] = kindAt[src[s.source_id].path] || {})[s.qualified_name] = s.kind;
  for (const s of syms) {
    const p = src[s.source_id].path, parts = p.replace(/\.py$/, '').split('/');
    if (parts[parts.length - 1] === '__init__') parts.pop();
    let d = parts.map(ident).join('.') + '/';
    const scope = s.qualified_name.split('.');
    for (let i = 0; i < scope.length; i++) {
      const k = i === scope.length - 1 ? s.kind : kindAt[p][scope.slice(0, i + 1).join('.')];
      d += ident(scope[i]) + ({ class: '#', function: '().', method: '().', field: '.', variable: '.' }[k]);
    }
    out.set(s.id, d);
  }
  return out;
}
const desc = LANG === 'rust' ? rustDescriptors() : pyDescriptors();
// role (Python property) and order for repeated descriptors
const role = s => {
  if (LANG !== 'python') return null;
  const c = chunks[s.chunk_id], t = bytes(s.source_id).slice(c.start_byte, c.end_byte).toString('utf8');
  const m = t.match(/^\s*@\w+\.(setter|deleter)\b/m);
  return m ? m[1] : null;
};
const groups = {};
for (const s of syms) {
  const r = role(s), d = r ? desc.get(s.id).replace(/\(\)\.$/, `(${r}).`) : desc.get(s.id);
  (groups[d] = groups[d] || []).push(s);
}
const identity = new Map(), ordered = [];
for (const [d, list] of Object.entries(groups)) {
  list.sort((a, b) => chunks[a.chunk_id].start_byte - chunks[b.chunk_id].start_byte);
  list.forEach((s, i) => {
    const x = i === 0 ? d : d.replace(/(\(\)\.|\.|#|\/|\])$/, m => m === '().' ? `(+${i}).` : `(+${i})${m}`);
    identity.set(s.id, `librarian ${LANG} ${KEY} . ${x}`);
    if (list.length > 1) ordered.push(`${src[s.source_id].path}:${chunks[s.chunk_id].start_line} ${s.kind} ${x}`);
  });
}
const ids = [...identity.values()];
console.log(`${LANG}: ${syms.length} symbols, ${new Set(ids).size} distinct identities; order-dependent (ORDER_DEPENDENT_IDENTITY): ${ordered.length}`);
for (const o of ordered) console.log('   ', o);

// ---------- occurrences ----------
const CALLS = new Set(['call_observed', 'method_call_observed']);
function calleeText(label, kind) {
  if (!CALLS.has(kind)) return label.replace(/\s+/g, ' ').trim();
  // the callee as written: up to the '(' that opens the last argument list, whitespace removed
  let depth = 0, cut = label.length;
  for (let i = label.length - 1; i >= 0; i--) {
    const c = label[i];
    if (c === ')') depth++;
    else if (c === '(') { depth--; if (depth === 0) { cut = i; break; } }
  }
  return label.slice(0, cut).replace(/\s+/g, '');
}
const occ = [];
for (const e of G.edges) if (e.kind === 'observes') occ.push({ id: e.to, owner: e.from, kind: G.nodes[e.to].kind, ev: e.evidence, label: G.nodes[e.to].label });
const byOwner = {};
for (const o of occ) (byOwner[o.owner] = byOwner[o.owner] || []).push(o);
const occIdentity = new Map();
let orderGt1 = 0, callOrderGt1 = 0, noOwnerIdentity = 0;
for (const [owner, list] of Object.entries(byOwner)) {
  list.sort((a, b) => a.ev.start_byte - b.ev.start_byte || a.ev.end_byte - b.ev.end_byte || a.kind.localeCompare(b.kind));
  const seen = {};
  for (const o of list) {
    const text = calleeText(o.label, o.kind), fam = CALLS.has(o.kind) ? 'call' : o.kind;
    const k = fam + '|' + text; seen[k] = (seen[k] || 0) + 1;
    if (!identity.has(owner)) noOwnerIdentity++;
    const oid = JSON.stringify({ owner: identity.get(owner), callee_text: text, order: seen[k], ...(fam === 'call' ? {} : { kind: o.kind }) });
    occIdentity.set(o.id, oid);
    if (seen[k] > 1) { orderGt1++; if (fam === 'call') callOrderGt1++; }
  }
}
const oids = [...occIdentity.values()];
console.log(`occurrences: ${occ.length} (calls ${occ.filter(o => CALLS.has(o.kind)).length}); distinct identities ${new Set(oids).size}; owner without identity ${noOwnerIdentity}; order > 1: ${orderGt1} (calls ${callOrderGt1})`);
// same span observed more than once (occKey ambiguity)
const bySpan = {};
for (const o of occ) (bySpan[`${o.ev.path}@${o.ev.start_byte}-${o.ev.end_byte}`] = bySpan[`${o.ev.path}@${o.ev.start_byte}-${o.ev.end_byte}`] || []).push(o);
const multi = Object.entries(bySpan).filter(([, v]) => v.length > 1);
const multiCalls = multi.filter(([, v]) => v.filter(o => CALLS.has(o.kind)).length > 1);
console.log(`occKeys of the graph with more than one occurrence: ${multi.length} (with more than one call: ${multiCalls.length})`);
for (const [k, v] of multiCalls.slice(0, 5)) console.log('   ', k, v.map(o => o.kind).join(','));

// ---------- the fixtures' occKeys ----------
for (const f of FIX) {
  const fx = JSON.parse(fs.readFileSync(f, 'utf8'));
  const paths = new Set(Object.values(src).map(s => s.path)); const entries = (fx.chamadas || []).filter(x => x.ocorrencia && paths.has(x.ocorrencia.split("@")[0]));
  const res = { total: entries.length, found: 0, notFound: [], calls: 0, ids: new Map() };
  for (const x of entries) {
    const os = (bySpan[x.ocorrencia] || []).filter(o => CALLS.has(o.kind));
    if (!os.length) { res.notFound.push(x.id + ' ' + x.ocorrencia); continue; }
    res.found++;
    const oid = occIdentity.get(os[0].id);
    (res.ids.get(oid) || res.ids.set(oid, []).get(oid)).push(x.id);
    if (os.length > 1) res.calls++;
  }
  const coll = [...res.ids.entries()].filter(([, v]) => v.length > 1);
  console.log(`${path.basename(f)}: ${res.total} entries with occKey; found ${res.found}; not found ${res.notFound.length}; occKey with >1 call ${res.calls}; identity collisions ${coll.length}`);
  for (const n of res.notFound) console.log('    not found', n);
  for (const [k, v] of coll) console.log('    COLLISION', v.join(','), k);
  const order2 = [...res.ids.keys()].filter(k => JSON.parse(k).order > 1);
  console.log(`    entries whose identity has order > 1: ${order2.length}`);
  for (const k of order2.slice(0, 8)) console.log('     ', k, res.ids.get(k).join(','));
}
// examples
const show = q => { for (const [id, v] of identity) { const s = syms.find(x => x.id === id); if (q(s)) console.log('   EX', src[s.source_id].path + ':' + chunks[s.chunk_id].start_line, s.kind, v); } };
module.exports = { identity, occIdentity };
if (process.env.EX) show(s => new RegExp(process.env.EX).test(src[s.source_id].path + ' ' + s.qualified_name));
if (process.env.OCC) for (const o of occ) if (new RegExp(process.env.OCC).test(`${o.ev.path}:${o.ev.start_line}`)) console.log('   OCC', `${o.ev.path}:${o.ev.start_line}`, o.kind, occIdentity.get(o.id));
