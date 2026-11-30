// node manifesto.js <dir> <saida.txt>
// Lists "sha256  relpath" for every file under <dir> (relpath with "/"), sorted by bytes,
// writes it to <saida.txt> and prints the file count and the sha256 of the list.
const fs = require('fs'), path = require('path'), crypto = require('crypto');
const [dir, out] = process.argv.slice(2);
const lines = [];
const walk = d => {
  for (const e of fs.readdirSync(d, { withFileTypes: true })) {
    const f = path.join(d, e.name);
    if (e.isDirectory()) walk(f);
    else if (e.isFile()) lines.push(`${crypto.createHash('sha256').update(fs.readFileSync(f)).digest('hex')}  ${path.relative(dir, f).split(path.sep).join('/')}`);
    else lines.push(`OUTRO(${e.isSymbolicLink() ? 'link' : 'tipo'})  ${path.relative(dir, f).split(path.sep).join('/')}`);
  }
};
walk(dir);
lines.sort((a, b) => Buffer.compare(Buffer.from(a.slice(66)), Buffer.from(b.slice(66))));
const text = lines.map(l => l + '\n').join('');
if (out) fs.writeFileSync(out, text);
console.log(JSON.stringify({ dir, arquivos: lines.length, sha256: crypto.createHash('sha256').update(text).digest('hex'), outros: lines.filter(l => l.startsWith('OUTRO')).length }));
