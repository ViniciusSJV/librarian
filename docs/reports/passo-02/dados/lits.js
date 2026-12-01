// Refeito do metodo do relatorio 09: literais de texto e codigo nos .rs de crates/, sem testes.
// Uso: node lits.js <raiz> <saida.json> [ref-git]   (com ref, le os arquivos do commit)
const { execSync } = require('child_process');
const fs = require('fs');
const root = process.argv[2];
const ref = process.argv[4];
const list = ref ? execSync(`git ls-tree -r --name-only ${ref} crates/`, { cwd: root }) : execSync('git ls-files "crates/*.rs"', { cwd: root });
const files = list.toString().split('\n').filter(f => f.endsWith('.rs') && !/\/tests\//.test(f) && !/\/examples\//.test(f) && !/build\.rs$/.test(f));
const PT = /[ãõçáéíóúâêôà]|\b(não|pergunta|arquivo|nada|foi|uma|está|com|sem|para|ainda|já|da|do|das|dos|na|no|é|de|em|ou)\b/i;
const EN = /\b(the|not|is|must|of|and|or|to|with|no|was|has|are)\b/i;
const BS = String.fromCharCode(92);
const out = [];
for (const f of files) {
  let src = ref ? execSync(`git show ${ref}:${f}`, { cwd: root, maxBuffer: 1 << 28 }).toString() : fs.readFileSync(root + '/' + f, 'utf8');
  const m = src.match(/#\[cfg\(test\)\]\s*\n\s*(pub\s+)?mod\s+\w+\s*\{/);
  if (m) src = src.slice(0, m.index);
  let i = 0, line = 1;
  while (i < src.length) {
    const c = src[i];
    if (c === '\n') { line++; i++; continue; }
    if (c === '/' && src[i + 1] === '/') { while (i < src.length && src[i] !== '\n') i++; continue; }
    if (c === '/' && src[i + 1] === '*') { i += 2; while (i < src.length && !(src[i] === '*' && src[i + 1] === '/')) { if (src[i] === '\n') line++; i++; } i += 2; continue; }
    if (c === "'") {
      if (src[i + 1] === BS) { const j = src.indexOf("'", i + 3); i = j + 1; continue; }
      if (src[i + 2] === "'") { i += 3; continue; }
      i++; continue;
    }
    let raw = null;
    if ((c === 'r' || (c === 'b' && src[i + 1] === 'r')) && !/[A-Za-z0-9_]/.test(src[i - 1] || '')) {
      let j = i + (c === 'b' ? 2 : 1), h = 0;
      if (src[j] === '"' || src[j] === '#') {
        while (src[j] === '#') { h++; j++; }
        if (src[j] === '"') {
          const end = '"' + '#'.repeat(h); const k = src.indexOf(end, j + 1);
          raw = { start: line, text: src.slice(j + 1, k) };
          for (const ch of raw.text) if (ch === '\n') line++;
          i = k + end.length;
        }
      }
    }
    if (!raw && c === '"') {
      const startLine = line;
      let j = i + 1, t = '';
      while (j < src.length && src[j] !== '"') {
        if (src[j] === BS) { if (src[j + 1] === '\n') line++; t += src[j] + src[j + 1]; j += 2; continue; }
        if (src[j] === '\n') line++;
        t += src[j]; j++;
      }
      raw = { start: startLine, text: t }; i = j + 1;
    }
    if (raw) {
      const t = raw.text;
      const isText = /\s/.test(t.trim()) && (t.match(/[A-Za-zÀ-ú]{2,}/g) || []).length >= 2;
      const isCode = /^[a-z][a-z0-9_]*_[a-z0-9_]+$/.test(t) || /^[A-Z][A-Z0-9_]*_[A-Z0-9_]+$/.test(t);
      if (isText || isCode) {
        const lang = isText ? (PT.test(t) && EN.test(t) ? 'mix' : PT.test(t) ? 'pt' : EN.test(t) ? 'en' : '?') : 'code';
        out.push({ f, line: raw.start, kind: isText ? 'text' : 'code', lang, t: t.replace(/\s+/g, ' ').slice(0, 200) });
      }
      continue;
    }
    i++;
  }
}
fs.writeFileSync(process.argv[3], JSON.stringify(out, null, 1));
const by = (arr, k) => arr.reduce((a, o) => (a[k(o)] = (a[k(o)] || 0) + 1, a), {});
console.log('files', files.length, 'total', out.length, by(out, o => o.kind));
const texts = out.filter(o => o.kind === 'text');
console.log('lang texts', by(texts, o => o.lang));
const distinct = new Set(texts.map(o => o.f + '|' + o.t)); console.log('distinct texts by file', distinct.size);
