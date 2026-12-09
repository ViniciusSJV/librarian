// RD-197: os nomes simples que a regra manda "para fora" pelo escopo (basis scope), por projeto, com a contagem.
const fs = require('fs');
const dir = process.argv[2], arquivo = process.argv[3] || 'final';
for (const p of ['hc', 'rt']) {
  const rows = fs.readFileSync(`${dir}/med/${p}-${arquivo}.jsonl`, 'utf8').trim().split('\n').map(l => JSON.parse(l));
  const conta = {};
  for (const r of rows) if (r.a.out === 'scope') { const n = r.text.split('(')[0].trim(); conta[n] = (conta[n] || 0) + 1; }
  const nomes = Object.keys(conta).sort();
  console.log(p, 'chamadas', Object.values(conta).reduce((a, b) => a + b, 0), 'nomes', nomes.length);
  console.log(JSON.stringify(conta));
}
