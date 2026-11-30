// Step 0, item 3 (RD-30): is a SCIP index of the ray tracer usable as the ruler? Measure only.
//  (a) diff of two indexes (the renderer.scip of 2.4e and a new one): occurrences as (path, range, symbol, roles);
//  (b) the condition: does the index give the symbol that encloses each occurrence? SCIP says it with
//      `Occurrence.enclosing_range` (field 7) on definitions; for every call occurrence the Librarian measured
//      (librarian-rt.json), the innermost enclosing function in the index is compared with the Librarian's owner.
// Reads scip.proto fields: Document { relative_path 1, occurrences 2, symbols 3, position_encoding 6 },
// Occurrence { range 1, symbol 2, symbol_roles 3, enclosing_range 7 }, SymbolInformation { symbol 1, kind 5,
// display_name 6, enclosing_symbol 8 }.
//
//   node docs/reports/passo-00/dados/scip-rt.js --velho <a.scip> --novo <b.scip> --librarian <librarian-rt.json>
//     --rt <ray tracer folder> --saida <out.json>
'use strict';
const fs = require('fs'), path = require('path');
const L = require('../../../../tools/precisao/lib');

function* fields(b, s, e) {
  let i = s;
  const varint = () => { let r = 0n, sh = 0n, x; do { x = b[i++]; r |= BigInt(x & 0x7f) << sh; sh += 7n; } while (x & 0x80); return r; };
  while (i < e) {
    const tag = Number(varint()), f = tag >> 3, w = tag & 7;
    if (w === 0) yield [f, varint()];
    else if (w === 2) { const n = Number(varint()); yield [f, [i, i + n]]; i += n; }
    else if (w === 1) i += 8; else if (w === 5) i += 4; else throw new Error(`wire ${w}`);
  }
}
function packed(b, [s, e]) { const o = []; let i = s; while (i < e) { let r = 0, sh = 0, x; do { x = b[i++]; r += (x & 0x7f) * 2 ** sh; sh += 7; } while (x & 0x80); o.push(r); } return o; }
const rng = r => r.length === 3 ? [r[0], r[1], r[0], r[2]] : r;
function parse(file) {
  const b = fs.readFileSync(file), docs = [];
  let enc = 0;
  for (const [f, v] of fields(b, 0, b.length)) {
    if (f === 1) for (const [g, w] of fields(b, v[0], v[1])) if (g === 4) enc = Number(w);
    if (f !== 2) continue;
    const d = { path: null, encoding: 0, occ: [], symbols: [] };
    for (const [g, w] of fields(b, v[0], v[1])) {
      if (g === 1) d.path = b.toString('utf8', w[0], w[1]).replace(/\\/g, '/');
      else if (g === 6) d.encoding = Number(w);
      else if (g === 2) {
        const o = { roles: 0, enc: null };
        for (const [h, x] of fields(b, w[0], w[1])) {
          if (h === 1) o.r = rng(packed(b, x)); else if (h === 2) o.symbol = b.toString('utf8', x[0], x[1]);
          else if (h === 3) o.roles = Number(x); else if (h === 7) o.enc = rng(packed(b, x));
        }
        d.occ.push(o);
      } else if (g === 3) {
        const s = {};
        for (const [h, x] of fields(b, w[0], w[1])) {
          if (h === 1) s.symbol = b.toString('utf8', x[0], x[1]); else if (h === 5) s.kind = Number(x);
          else if (h === 6) s.display = b.toString('utf8', x[0], x[1]); else if (h === 8) s.enclosing = b.toString('utf8', x[0], x[1]);
        }
        d.symbols.push(s);
      }
    }
    docs.push(d);
  }
  return { encoding: enc, docs };
}
const key = (p, o) => `${p}|${o.r.join(',')}|${o.symbol}|${o.roles}`;
const before = (a, b) => a[0] < b[0] || (a[0] === b[0] && a[1] <= b[1]);
const contains = (e, l, c) => before([e[0], e[1]], [l, c]) && before([l, c], [e[2], e[3]]);
const isFn = s => /\(\)\.$/.test(s) && !s.startsWith('local ');

const opt = L.parseArgs(process.argv.slice(2));
const V = parse(opt.velho), N = parse(opt.novo);
const out = { velho: opt.velho, novo: opt.novo, indices: {} };
for (const [n, I] of [['velho', V], ['novo', N]]) {
  const encs = {}; let occ = 0, defs = 0, defsEnc = 0, fnDefs = 0, fnDefsEnc = 0, syms = 0, symsEnc = 0;
  for (const d of I.docs) {
    encs[d.encoding] = (encs[d.encoding] ?? 0) + 1; occ += d.occ.length; syms += d.symbols.length; symsEnc += d.symbols.filter(s => s.enclosing).length;
    for (const o of d.occ) if (o.roles & 1) { defs++; if (o.enc) defsEnc++; if (isFn(o.symbol)) { fnDefs++; if (o.enc) fnDefsEnc++; } }
  }
  out.indices[n] = { metadata_encoding: I.encoding, position_encoding_por_documento: encs, documentos: I.docs.length, ocorrencias: occ,
    definicoes: defs, definicoes_com_enclosing_range: defsEnc, definicoes_de_funcao: fnDefs, definicoes_de_funcao_com_enclosing_range: fnDefsEnc,
    symbol_information: syms, symbol_information_com_enclosing_symbol: symsEnc };
}
// (a) the diff
const setOf = I => new Map(I.docs.flatMap(d => d.occ.map(o => [key(d.path, o), d.path])));
const sv = setOf(V), sn = setOf(N);
const only = (a, b) => [...a.keys()].filter(k => !b.has(k));
const ov = only(sv, sn), on = only(sn, sv);
out.diff = { so_no_velho: ov.length, so_no_novo: on.length, exemplos_so_no_velho: ov.slice(0, 15), exemplos_so_no_novo: on.slice(0, 15),
  documentos_so_no_velho: V.docs.map(d => d.path).filter(p => !N.docs.some(e => e.path === p)),
  documentos_so_no_novo: N.docs.map(d => d.path).filter(p => !V.docs.some(e => e.path === p)) };
// (b) the condition, on the new index: the enclosing function of each Librarian call occurrence
const lib = JSON.parse(fs.readFileSync(opt.librarian, 'utf8'));
const decl = new Map(lib.declaracoes.map(d => [d.id, d]));
const docs = new Map(N.docs.map(d => [d.path, d]));
const src = {};
const col = (p, line0, byte) => { // byte offset in the edition -> column in the index's unit (line0 0-based)
  const ls = lib.linhas[p], s = ls[line0], enc = docs.get(p)?.encoding ?? N.encoding;
  if (enc !== 2 && enc !== 3) return byte - s;
  src[p] ??= fs.readFileSync(path.join(opt.rt, p));
  const t = src[p].toString('utf8', s, byte);
  return enc === 2 ? t.length : [...t].length;
};
const tally = {}, examples = {};
const bump = (k, ex) => { tally[k] = (tally[k] ?? 0) + 1; (examples[k] ??= []).length < 12 && examples[k].push(ex); };
for (const o of lib.ocorrencias) {
  const d = docs.get(o.path), owner = decl.get(o.dono);
  if (!d) { bump('documento_fora_do_indice', o.chave); continue; }
  const l0 = o.start_line - 1, c0 = col(o.path, l0, o.start_byte);
  const encl = d.occ.filter(x => (x.roles & 1) && x.enc && isFn(x.symbol) && contains(x.enc, l0, c0))
    .sort((a, b) => (before([b.enc[0], b.enc[1]], [a.enc[0], a.enc[1]]) ? -1 : 1)); // innermost = latest start
  const inner = encl[0];
  const ex = { ocorrencia: o.chave, texto: o.texto, dono: owner ? `${owner.kind} ${owner.label} (${owner.path}:${owner.start_line})` : o.dono, simbolo: inner?.symbol ?? null };
  if (!inner) { bump(owner ? 'sem_funcao_envolvente' : 'sem_funcao_envolvente_e_sem_dono', ex); continue; }
  if (!owner) { bump('indice_tem_dono_librarian_nao', ex); continue; }
  const defLine = inner.r[0] + 1;
  const name = (inner.symbol.match(/([\p{L}\p{N}_]+|`[^`]+`)\(\)\.$/u) ?? [])[1]?.replace(/`/g, '');
  const lastLabel = (owner.label.match(/[\p{L}\p{N}_]+$/u) ?? [''])[0];
  if (defLine >= owner.start_line && defLine <= owner.end_line && name === lastLabel) bump('mesmo_dono', ex);
  else bump('dono_diferente', ex);
}
out.condicao = { ocorrencias_do_librarian: lib.ocorrencias.length, por_resultado: tally, exemplos: examples };
fs.writeFileSync(opt.saida, JSON.stringify(out, null, 1) + '\n');
console.log(JSON.stringify({ indices: out.indices, diff: { so_no_velho: ov.length, so_no_novo: on.length }, condicao: tally }, null, 1));
