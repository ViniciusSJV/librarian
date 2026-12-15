// Passo 5f: preenche as duas colunas do usuário num lote-N.md, a pedido dele, e confere (todas preenchidas; nenhuma
// "fonte obrigatório" como tabela; nada mais mudou; as categorias, com os artefatos da RD-226).
// Uso: node preenche.js <lote-N.md> [id,id,… conferidas pela tabela | nao-obrigatorias | nenhuma] ['{"PL-NNN":"correção"}']
'use strict';
const fs = require('fs');
const [P, T = 'nenhuma', K = '{}'] = process.argv.slice(2);
const corr = JSON.parse(K);
const old = fs.readFileSync(P, 'utf8'), ids = new Set(T.split(','));
const ROW = /^\| \d+ \| (PL-\d+) \| (\*\*F\*\*|—)/, END = ' |  |  |';
const now = old.split('\n').map(l => {
  const m = l.match(ROW); if (!m) return l;
  if (!l.endsWith(END)) throw new Error(`já preenchida: ${m[1]}`);
  const tab = T === 'nao-obrigatorias' ? m[2] === '—' : ids.has(m[1]);
  if (tab && m[2] !== '—') throw new Error(`fonte obrigatório como tabela: ${m[1]}`);
  return `${l.slice(0, -END.length)} | ${corr[m[1]] ?? 'ok'} | ${tab ? 'tabela' : 'fonte'} |`;
}).join('\n');
fs.writeFileSync(P, now);
const rows = now.split('\n').filter(l => ROW.test(l)), cats = {};
for (const m of now.matchAll(/^### \d+\. (PL-\d+) · (E\d+)[\s\S]*?\*\*(\w+)\*\* no recorte, \*\*(\w+)\*\* no inteiro/gm)) (cats[`${m[2]} ${m[3]}${m[3] !== m[4] ? ` (artefato: ${m[4]} no inteiro)` : ''}`] ??= []).push(m[1]);
console.log(JSON.stringify({ linhas: rows.length, fonte: rows.filter(l => l.endsWith(' | fonte |')).length, tabela: rows.filter(l => l.endsWith(' | tabela |')).length, ok: rows.filter(l => / \| ok \| \w+ \|$/.test(l)).length, corrigidas: Object.keys(corr),
  resto_igual: now.split('\n').map(l => ROW.test(l) ? l.replace(/ \| [^|]+ \| (fonte|tabela) \|$/, END) : l).join('\n') === old }));
for (const k of Object.keys(cats).sort()) console.log(k, cats[k].length, cats[k].join(' '));
