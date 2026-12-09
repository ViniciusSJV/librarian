// Passo 5d, Parada 1 (RD-193): a conferência fora da verdade. Sorteia, com semente fixa, 8 + 6 + 6 das chamadas que a
// regra nova manda para fora no Healthchecks e lista as 24 do ray tracer, cada uma com o trecho do import no fonte.
// Uso: node sorteio.js <repo> <mudancas.json> <saida.json> <semente>
const fs = require('fs');
const [REPO, MUD, OUT, SEED] = process.argv.slice(2);
const root = k => require(`${REPO}/.studio/projects/${k}/project.json`).root;
const ROOT = { hc: root('healthchecks'), rt: root('raytracer') };
// mulberry32: um gerador de 32 bits, determinístico pela semente.
function mulberry32(a) { return () => { a |= 0; a = a + 0x6D2B79F5 | 0; let t = Math.imul(a ^ a >>> 15, 1 | a); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; }; }
const rnd = mulberry32(Number(SEED));
// Fisher-Yates parcial sobre a população ordenada pela ocorrência (path@início-fim, ordem de bytes).
const draw = (pop, n) => { const a = [...pop].sort((x, y) => Buffer.compare(Buffer.from(x.occ), Buffer.from(y.occ))); for (let i = 0; i < n; i++) { const j = i + Math.floor(rnd() * (a.length - i)); [a[i], a[j]] = [a[j], a[i]]; } return a.slice(0, n); };
const src = (p, file) => fs.readFileSync(`${ROOT[p]}/${file}`, 'utf8').split(/\r?\n/);
// The import statements of a Python file, each joined to one line, with its first line number.
function pyImports(lines) {
  const out = [];
  for (let i = 0; i < lines.length; i++) {
    if (!/^\s*(from\s+\S+\s+import\b|import\s)/.test(lines[i])) continue;
    let s = lines[i].trim(), j = i;
    while (((s.match(/\(/g) || []).length > (s.match(/\)/g) || []).length || s.endsWith('\\')) && j + 1 < lines.length) s = s.replace(/\\$/, '') + ' ' + lines[++j].trim();
    out.push({ line: i + 1, text: s.replace(/\s+/g, ' ') });
  }
  return out;
}
const esc = s => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
function pyImportOf(p, file, line, binding, local) {
  const m = /^Some\((From|Module)\("([^"]*)"(?:, "([^"]*)")?\)\)$/.exec(binding || '');
  if (!m) return null;
  const st = pyImports(src(p, file)).filter(s => s.line <= line).filter(s => m[1] === 'From'
    ? new RegExp(`^from ${esc(m[2])} import .*\\b${esc(m[3])}\\b`).test(s.text)
    : new RegExp(`^import .*\\b${esc(m[2])}\\b`).test(s.text) && new RegExp(`\\b${esc(local)}\\b`).test(s.text));
  return st.length ? st[st.length - 1] : null;
}
function builtinCheck(p, file, name) {
  const lines = src(p, file), n = esc(name);
  const re = new RegExp(`^\\s*(def|class)\\s+${n}\\b|^\\s*${n}\\s*(:[^=]*)?=[^=]|\\bimport\\b.*\\b${n}\\b|\\bas\\s+${n}\\b|\\bfor\\s+${n}\\b|\\bglobal\\b.*\\b${n}\\b`);
  return lines.map((l, i) => [i + 1, l]).filter(([, l]) => re.test(l)).map(([i, l]) => `${i}: ${l.trim()}`);
}
function rustUse(p, file, name) {
  return src(p, file).map((l, i) => [i + 1, l]).filter(([, l]) => /^\s*use\s/.test(l) && new RegExp(`\\b${esc(name)}\\b`).test(l)).map(([i, l]) => ({ line: i, text: l.trim() }));
}
const mud = JSON.parse(fs.readFileSync(MUD, 'utf8'));
const novas = p => mud[p].todas.chamadas.filter(c => c.depois.startsWith('fora:') && !c.antes.startsWith('fora'));
const hc = novas('hc');
const classes = {
  nome_importado: hc.filter(c => c.forma === 'plain' && c.depois === 'fora:import'),
  receptor_importado: hc.filter(c => c.forma === 'outside'),
  builtin: hc.filter(c => c.forma === 'plain' && c.depois === 'fora:scope'),
};
const n = { nome_importado: 8, receptor_importado: 6, builtin: 6 };
const linha = (p, c, classe) => {
  const [file, l] = c.local.split(':'), line = Number(l);
  const r = { classe, local: c.local, texto: c.texto, antes: c.antes, regra: c.depois, escopo: c.escopo, ligacao: c.nome_import || c.cabeca_import, cabeca: c.cabeca, amostra: c.amostra?.id ?? null };
  if (p === 'hc' && classe === 'builtin') r.no_arquivo = builtinCheck(p, file, c.texto);
  else if (p === 'hc') { const name = classe === 'nome_importado' ? c.texto : c.cabeca; const st = pyImportOf(p, file, line, r.ligacao, name); r.import = st ? `${file}:${st.line} ${st.text}` : null; }
  else { const name = c.texto.split('(')[0]; r.import = rustUse(p, file, name).map(u => `${file}:${u.line} ${u.text}`); }
  return r;
};
const out = { semente: Number(SEED), gerador: 'mulberry32; Fisher-Yates parcial sobre a população ordenada por path@início-fim; as classes sorteadas nesta ordem: nome_importado, receptor_importado, builtin',
  populacao: Object.fromEntries(Object.entries(classes).map(([k, v]) => [k, v.length])), hc: [], rt: [] };
for (const [k, pop] of Object.entries(classes)) for (const c of draw(pop, n[k])) out.hc.push(linha('hc', c, k));
for (const c of novas('rt')) out.rt.push(linha('rt', c, c.depois === 'fora:scope' ? 'preludio' : 'use'));
fs.writeFileSync(OUT, JSON.stringify(out, null, 1));
console.log(JSON.stringify(out.populacao));
for (const r of [...out.hc, ...out.rt]) console.log(r.classe, r.local, '|', r.texto.slice(0, 60), '|', r.regra, r.escopo, r.ligacao ?? '', '|', JSON.stringify(r.import ?? r.no_arquivo));
