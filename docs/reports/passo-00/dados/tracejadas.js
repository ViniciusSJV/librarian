// Step 0, item 5 (RD-36): the dashed links of the validated truth, by cause. Measure only.
// Population: the calls of the validated fixtures (amostra-hc, amostra-rt, estrato-unique; the calls of the 40 `pares`
// of amostra-usos) whose answer TODAY (librarian-<p>.json of a gabarito run) is dashed: `homonym`, or a full link with
// two or more targets. "By type" when the answer's basis is `type` (a type rule: self, cls, property...), else "by name".
// Cause, from the type ruler (Python: mypy, tipos-hc.jsonl; Rust: the rust-analyzer SCIP index), matched to the
// occurrence as medir.js matches it (matchSpan; the reference at the called name's byte):
//   a  the ruler gives a project target: the type is there for the checker, and the rule did not read it
//   a' dispatch: (a), but the ruler's target is not the one body that runs. Rust: the target is a trait method (a
//      descriptor without `impl#`). Python: the validated truth is ambiguous (several bodies) and lists the mypy target
//      or a subclass of the mypy target's class (the class headers of the --hc copy).
//      Also (a'), with the note 'despacho por Protocol': the mypy target's class is a typing Protocol (bodies match it
//      by form, not by inheritance).
//   a≠ (a), but the validated truth is ambiguous and lists neither: ruler and truth disagree (for the user to decide)
//   b  the ruler gives only targets outside the project: the type is external, but known
//   c  the ruler has no type: mypy `any`/`sem_tipo`; Rust: no reference at the called name
//   -  the ruler does not say: mypy `nao_ref`/`sem_no`/a variable, or no ruler line for the occurrence
// The execution ruler and the validated truth go along as columns, for the user to judge; they do not set the cause.
//
//   node docs/reports/passo-00/dados/tracejadas.js --saida <gabarito saida> --rt <ray tracer copy> --hc <Healthchecks copy> --out <json> [--md <md>]
'use strict';
const fs = require('fs'), path = require('path');
const L = require('../../../../tools/precisao/lib');
const { parse: parseScip } = require('../../../../tools/precisao/gabarito/scip');

const opt = L.parseArgs(process.argv.slice(2));
const OUT = path.resolve(opt.saida);
const FX = f => JSON.parse(fs.readFileSync(path.join(L.REPO, 'tools/precisao/fixtures', f), 'utf8'));
const jsonl = f => fs.readFileSync(path.join(OUT, f), 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l));
const isAbs = p => /^[A-Za-z]:[\\/]|^\//.test(p ?? '');
const LINKED = new Set(['unique', 'receiver', 'type', 'trait_default', 'import', 'scope', 'chosen']); // portao.js, medir.js

function load(lang) {
  const D = JSON.parse(fs.readFileSync(path.join(OUT, `librarian-${lang}.json`), 'utf8'));
  const decl = new Map(D.declaracoes.map(d => [d.id, d]));
  const byKey = new Map(D.ocorrencias.map(o => [o.chave, o]));
  const byStart = new Map();
  for (const o of D.ocorrencias) { const k = `${o.path}@${o.start_byte}`; (byStart.get(k) ?? byStart.set(k, []).get(k)).push(o); }
  const byte = (p, line, col) => { const t = D.linhas[p]; return t && line >= 1 && line <= t.length ? t[line - 1] + col : null; };
  const matchSpan = (p, s, e) => { // medir.js:88-95
    const xs = byStart.get(`${p}@${s}`) ?? [];
    return xs.find(o => o.kind === 'method_call_observed' && o.end_byte === e) ?? xs.find(o => o.kind === 'call_observed' && o.end_byte <= e)
      ?? xs.find(o => o.end_byte === e) ?? null;
  };
  return { D, decl, byKey, byte, matchSpan };
}
const LB = { hc: load('hc'), rt: load('rt') };
const label = (lang, id) => { const d = LB[lang].decl.get(id); return d ? `${d.label} (${d.path}:${d.start_line})` : id; };

// ---------- the type rulers, per occurrence id ----------
const types = { hc: new Map(), rt: new Map() };
for (const r of jsonl('tipos-hc.jsonl')) {
  const H = LB.hc, [l1, c1, l2, c2] = r.chamada;
  const s = H.byte(r.arquivo, l1, c1), e = H.byte(r.arquivo, l2, c2);
  if (s === null) continue;
  const o = H.matchSpan(r.arquivo, s, e);
  if (!o) continue;
  const g = types.hc.get(o.id) ?? types.hc.set(o.id, { projeto: [], fora: [], motivos: [] }).get(o.id);
  // A mypy Var (a callable held in a name or field) is dropped by medir.js (:207-208); here, for the cause, an outside
  // Var with a full name is still a known outside type (b), marked '(Var)'; a project Var says nothing.
  if (!r.alvos.length) g.motivos.push(r.motivo);
  for (const a of r.alvos) {
    const fora = !a.arquivo || isAbs(a.arquivo);
    if (a.tipo === 'Var') { if (fora) g.fora.push(a.fullname + ' (Var)'); else g.motivos.push('variavel_do_projeto'); }
    else (fora ? g.fora : g.projeto).push(a.fullname);
  }
}
{ // Rust: references at the called name's byte (medir.js:229-289)
  const callName = text => {
    let head = text.replace(/\s+$/, '');
    const close = (open, ch) => { let depth = 0; for (let i = head.length - 1; i >= 0; i--) { if (head[i] === ch) depth++; else if (head[i] === open) { depth--; if (depth === 0) return i; } } return -1; };
    if (head.endsWith(')')) { const i = close('(', ')'); if (i < 0) return null; head = head.slice(0, i); }
    head = head.replace(/\s+$/, '');
    if (head.endsWith('>')) { const i = close('<', '>'); if (i >= 0) head = head.slice(0, i).replace(/::$/, ''); }
    const name = head.match(/[\p{L}\p{N}_]+$/u)?.[0];
    return name ? { name, offset: Buffer.byteLength(head) - Buffer.byteLength(name) } : null;
  };
  const R = LB.rt, refs = new Map();
  for (const d of parseScip(path.join(OUT, 'renderer.scip')).documents)
    for (const o of d.occurrences) {
      if (!o.symbol || o.symbol.startsWith('local ') || (o.roles & 1)) continue;
      const b = R.byte(d.path, o.line + 1, o.start);
      if (b !== null) refs.set(`${d.path}@${b}`, o.symbol);
    }
  const src = {};
  for (const o of R.D.ocorrencias) {
    const t = (src[o.path] ??= fs.readFileSync(path.join(opt.rt, o.path))).toString('utf8', o.start_byte, o.end_byte);
    const cn = callName(t);
    const s = cn && refs.get(`${o.path}@${o.start_byte + cn.offset}`);
    const g = { projeto: [], fora: [], motivos: [] };
    if (!s) g.motivos.push(cn ? 'sem_referencia' : 'sem_nome_chamado');
    else (/^rust-analyzer cargo renderer /.test(s) ? g.projeto : g.fora).push(s.replace(/^rust-analyzer cargo (renderer 0\.1\.0 )?/, ''));
    types.rt.set(o.id, g);
  }
}
// ---------- the execution rulers (a column only): what ran, per occurrence (HC by span; RT not per call site) ----------
const ran = new Map();
for (const r of jsonl('execucao-hc.jsonl')) {
  if (r.tipo !== 'chamada' || !r.pos) continue;
  const H = LB.hc, s = H.byte(r.chamador, r.pos[0], r.pos[2]), e = H.byte(r.chamador, r.pos[1], r.pos[3]);
  const o = s === null ? null : H.matchSpan(r.chamador, s, e);
  if (!o) continue;
  const t = r.alvo[r.alvo.length - 1] ?? {};
  // A '<frozen ...>' file is the standard library, outside the project (as medir.js:113 reads it).
  const k = t.duble ? `duble:${t.nome}` : t.externo !== undefined ? `fora:${t.externo}.${t.nome}` : t.classe ? `classe:${t.classe}` : /site-packages/.test(t.arquivo ?? '') || (t.arquivo ?? '').startsWith('<') ? `fora:${t.nome}` : `projeto:${t.nome} (${t.arquivo}:${t.linha})`;
  (ran.get(o.id) ?? ran.set(o.id, new Set()).get(o.id)).add(k);
}

// ---------- the project's class headers (Python), for a' ----------
// `class Name(Base1, Base2):` read from the source of the Healthchecks copy (--hc), by name only (a name declared twice
// keeps both base lists). What this does not catch: bases given by a dotted path are cut to the last name.
const bases = new Map();
const walk = d => { for (const e of fs.readdirSync(d, { withFileTypes: true })) {
  const p = path.join(d, e.name);
  if (e.isDirectory()) { if (!['node_modules', '.git', 'static'].includes(e.name)) walk(p); }
  else if (e.name.endsWith('.py')) for (const m of fs.readFileSync(p, 'utf8').matchAll(/^\s*class\s+(\w+)\s*\(([^)]*)\)\s*:/gm))
    (bases.get(m[1]) ?? bases.set(m[1], []).get(m[1])).push(...m[2].split(',').map(s => s.trim().split('.').pop()).filter(Boolean));
} };
walk(path.resolve(opt.hc));
const inherits = (cls, anc, seen = new Set()) => cls === anc || (!seen.has(cls) && seen.add(cls) && (bases.get(cls) ?? []).some(b => inherits(b, anc, seen)));

// ---------- the population ----------
const cases = [];
const add = (lang, fid, o, verdade) => {
  if (!o?.resposta) return;
  const r = o.resposta, n = r.alvos?.length ?? 0;
  const dashed = r.resolution === 'homonym' || (LINKED.has(r.resolution) && n >= 2);
  if (!dashed || cases.some(c => c.occ === o.id)) { if (dashed) cases.find(c => c.occ === o.id).fixtures.push(fid); return; }
  const g = types[lang].get(o.id) ?? { projeto: [], fora: [], motivos: ['sem_linha_da_regua'] };
  let nota = null;
  let causa = g.projeto.length ? 'a' : g.fora.length ? 'b'
    : g.motivos.some(m => ['any', 'sem_tipo', 'sem_referencia'].includes(m)) ? 'c' : '-';
  if (causa === 'a' && lang === 'rt' && g.projeto.some(s => !s.includes('impl#'))) causa = "a'";
  if (causa === 'a' && lang === 'hc' && verdade?.ambigua) {
    const names = verdade.ambigua.map(x => x.replace(/ \(.*\)$/, '').replace(/^.*: /, ''));
    const listed = g.projeto.some(f => names.some(n => f.endsWith('.' + n)));
    const base = g.projeto.map(f => f.split('.').slice(-2)[0]); // the class of the mypy target
    const sub = names.some(n => base.some(b => inherits(n.split('.')[0], b)));
    causa = listed || sub ? "a'" : 'a≠';
    // A Protocol (typing) is a type by shape, with no written inheritance: the bodies that run match it by form.
    // HC-79 (validated by the user, Parada 2): dispatch through a Protocol, (a') with a note.
    if (causa === 'a≠' && base.some(b => (bases.get(b) ?? []).includes('Protocol'))) { causa = "a'"; nota = 'despacho por Protocol'; }
  }
  cases.push({ lang, fixtures: [fid], occ: o.id, local: `${o.path}:${o.start_line}`, texto: o.texto, por: r.basis === 'type' || r.type_rule ? `tipo (${r.type_rule ?? r.resolution})` : 'nome',
    candidatas: r.candidates, alvos: (r.alvos ?? []).map(a => label(lang, a)), causa, nota, regua_tipos: g,
    execucao: lang === 'hc' ? [...(ran.get(o.id) ?? [])] : null, verdade });
};
for (const [lang, f] of [['hc', 'amostra-hc.json'], ['rt', 'amostra-rt.json']]) for (const c of FX(f).chamadas) add(lang, c.id, LB[lang].byKey.get(c.ocorrencia), c.verdade);
for (const c of FX('estrato-unique.json').chamadas) add(c.projeto, c.id, LB[c.projeto].byKey.get(c.ocorrencia), c.verdade);
for (const p of FX('amostra-usos.json').pares) {
  const [f, l] = [p.chamada.slice(0, p.chamada.lastIndexOf(':')), +p.chamada.slice(p.chamada.lastIndexOf(':') + 1)];
  const xs = LB[p.projeto].D.ocorrencias.filter(o => o.path === f && o.start_line === l && o.texto.startsWith(p.texto));
  if (xs.length === 1) add(p.projeto, p.id, xs[0], { par: `${p.simbolo}: ${p.pode_rodar ? 'pode rodar' : 'não pode rodar'}` });
}

const table = {};
for (const c of cases) { const k = `${c.lang}|${c.por === 'nome' ? 'nome' : 'tipo'}`; table[k] ??= { a: 0, "a'": 0, 'a≠': 0, b: 0, c: 0, '-': 0, total: 0 }; table[k][c.causa]++; table[k].total++; }
fs.writeFileSync(opt.out, JSON.stringify({ tabela: table, chamadas: cases }, null, 1) + '\n');
console.log(JSON.stringify(table));
if (opt.md) {
  const v = x => !x ? '' : x.externo ? `fora: ${x.externo}` : x.alvo ? x.alvo : x.ambigua ? `ambígua: ${x.ambigua.join('; ')}` : x.par ? `par: ${x.par}` : JSON.stringify(x);
  const r = g => [...g.projeto.map(x => `projeto: ${x}`), ...g.fora.map(x => `fora: ${x}`), ...g.motivos.map(x => `(${x})`)].slice(0, 3).join('; ');
  const lines = ['# Tracejadas da verdade validada, por causa (passo 0, item 5)', '',
    'Gerado por `docs/reports/passo-00/dados/tracejadas.js` (critérios no cabeçalho do script). Validada pelo usuário em 30/11/2026 (RD-72).', '',
    'Causas: **a** a régua de tipos dá um alvo do projeto (o tipo está lá e a regra não leu); **a\'** despacho: a régua dá o método da base ou do trait, não o corpo que roda; ' +
    '**a≠** a régua dá um alvo do projeto que a verdade validada não lista (a decidir); **b** a régua dá só alvos de fora (tipo externo, conhecido); ' +
    '**c** a régua não tem tipo; **-** a régua não diz.', '',
    '| Projeto | Por | a | a\' | a≠ | b | c | - | Total |', '|---|---|--:|--:|--:|--:|--:|--:|--:|',
    ...Object.entries(table).map(([k, t]) => `| ${k.split('|')[0] === 'hc' ? 'Healthchecks' : 'Ray tracer'} | ${k.split('|')[1]} | ${t.a} | ${t["a'"]} | ${t['a≠']} | ${t.b} | ${t.c} | ${t['-']} | ${t.total} |`), ''];
  const ORDER = ['a', "a'", 'a≠', 'b', 'c', '-'];
  for (const lang of ['hc', 'rt']) {
    lines.push(`## ${lang === 'hc' ? 'Healthchecks (régua de tipos: mypy)' : 'Ray tracer (régua de tipos: índice SCIP do rust-analyzer)'}`, '',
      '| Fixture | Local | Chamada | Por | Cand. | Causa | Régua de tipos | ' + (lang === 'hc' ? 'Execução | ' : '') + 'Verdade validada |',
      '|---|---|---|---|---:|:-:|---|' + (lang === 'hc' ? '---|' : '') + '---|');
    for (const c of cases.filter(x => x.lang === lang).sort((a, b) => ORDER.indexOf(a.causa) - ORDER.indexOf(b.causa) || a.local.localeCompare(b.local)))
      lines.push(`| ${c.fixtures.join(', ')} | \`${c.local}\` | \`${c.texto.slice(0, 60).replace(/\|/g, '\\|')}\` | ${c.por} | ${c.candidatas} | ${c.causa}${c.nota ? ` (${c.nota})` : ''} | ${r(c.regua_tipos).replace(/\|/g, '\\|')} | ` +
        (lang === 'hc' ? `${(c.execucao ?? []).slice(0, 2).join('; ').replace(/\|/g, '\\|') || '(não rodou)'} | ` : '') + `${v(c.verdade).replace(/\|/g, '\\|')} |`);
    lines.push('');
  }
  fs.writeFileSync(opt.md, lines.join('\n'));
}
