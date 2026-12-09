// Compara dois resultado.json do portão: lista todo caminho que difere.
const fs = require('fs');
const [a, b] = process.argv.slice(2).map(p => JSON.parse(fs.readFileSync(p, 'utf8')));
const out = [];
const walk = (x, y, p) => {
  if (JSON.stringify(x) === JSON.stringify(y)) return;
  if (x && y && typeof x === 'object' && typeof y === 'object') {
    for (const k of new Set([...Object.keys(x), ...Object.keys(y)])) walk(x[k], y[k], `${p}.${k}`);
  } else out.push(`${p}: ${JSON.stringify(x)} -> ${JSON.stringify(y)}`);
};
walk(a, b, '');
console.log(out.length ? out.join('\n') : '(iguais)');
