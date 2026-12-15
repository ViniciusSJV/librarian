// Passo 5f: onde um nome é ligado num arquivo do Polar (leitura do texto, para a ficha; não é a regra do Librarian).
// Uso: node vinculo.js <server> <arquivo> <nome> [<nome>...]
// Mostra, com a linha: os imports que trazem o nome (também entre parênteses e com "as"), os def/class com o nome
// em qualquer nível de indentação e as atribuições "nome = ..." em qualquer nível.
'use strict';
const fs = require('fs'), path = require('path');
const [SERVER, FILE, ...NAMES] = process.argv.slice(2);
const L = fs.readFileSync(path.join(SERVER, FILE), 'utf8').split('\n').map(l => l.replace(/\r$/, ''));
for (const name of NAMES) {
  const re = new RegExp(`(^|[^\\w.])${name}($|[^\\w])`);
  const hits = [];
  for (let i = 0; i < L.length; i++) {
    const l = L[i];
    let m = /^(\s*)from\s+(\S+)\s+import\s+(.*)$/.exec(l);
    if (m) {
      // Each imported name with the line where it is written (an import in parentheses spans lines; the line
      // cited is the name's, not the one where the import opens).
      const parts = [[m[3], i]]; let j = i;
      if (m[3].trim().startsWith('(')) while (!parts.some(([t]) => t.includes(')')) && j + 1 < L.length) { j++; parts.push([L[j], j]); }
      for (const [text, at] of parts) for (const n of text.replace(/#.*$/, '').replace(/[()]/g, '').split(',').map(s => s.trim()).filter(Boolean)) {
        const [orig, , alias] = n.split(/\s+/);
        if ((alias ?? orig) === name) hits.push(`${at + 1}: from ${m[2]} import ${n}${at !== i ? ` (no import entre parênteses aberto em :${i + 1})` : ''}${m[1] ? ' (indentado)' : ''}`);
      }
      i = j;
      continue;
    }
    if ((m = /^(\s*)import\s+(.*)$/.exec(l)) && re.test(m[2])) { hits.push(`${i + 1}: ${l.trim()}`); continue; }
    if (new RegExp(`^\\s*(async\\s+def|def|class)\\s+${name}\\b`).test(l)) hits.push(`${i + 1}: ${l.trim().slice(0, 140)}`);
    else if (new RegExp(`^\\s*${name}\\s*(:[^=]*)?=[^=]`).test(l)) hits.push(`${i + 1}: ${l.trim().slice(0, 140)}`);
  }
  console.log(`${FILE} ${name}:\n  ${hits.join('\n  ') || '(nenhum vínculo achado)'}`);
}
