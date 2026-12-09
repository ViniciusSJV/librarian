// Passo 5d, Parada 1: o que muda, chamada a chamada, de hoje (base) para cada mudança sozinha e para todas.
// Uso: node analise.js <repo> <pasta med> <saida.json>
const fs = require('fs');
const [REPO, MED, OUT] = process.argv.slice(2);
const read = f => fs.readFileSync(`${MED}/${f}.jsonl`, 'utf8').trim().split('\n').map(JSON.parse);
const label = x => {
  const a = x.a;
  if (a.out) return `fora:${a.out}`;
  if (a.unresolved) return `lacuna:${a.unresolved[0]}`;
  return `${a.certainty}:${a.resolution}/${a.basis}${a.reason ? ':' + a.reason : ''}`;
};
const tg = x => x.a.targets.map(t => t.label).join(' | ');
const out = {};
for (const p of ['hc', 'rt']) {
  const base = read(`${p}-base`);
  const fx = require(`${REPO}/tools/precisao/fixtures/amostra-${p}.json`).chamadas;
  const byOcc = new Map(fx.map(f => [f.ocorrencia, f]));
  const cat = Object.fromEntries(require(`${REPO}/tools/precisao/linha-de-base.json`).projetos[p].amostra.map(x => [x.id, x.categoria]));
  out[p] = {};
  for (const v of ['m1', 'm2', 'm3', 'm4', 'todas']) {
    const novo = read(`${p}-${v}`);
    const changes = [];
    for (let i = 0; i < base.length; i++) {
      const x = base[i], y = novo[i];
      if (x.occ !== y.occ || x.observer !== y.observer) throw new Error('ordem');
      const [l1, l2] = [label(x), label(y)], [t1, t2] = [tg(x), tg(y)];
      if (l1 === l2 && t1 === t2) continue;
      const f = byOcc.get(`${x.path}@${x.start}-${x.end}`);
      changes.push({ local: `${x.path}:${x.line}`, texto: x.text.split('\n')[0].slice(0, 90), antes: l1, depois: l2, alvos_antes: t1, alvos_depois: t2,
        forma: x.d.form, cabeca: x.d.head, cabeca_import: x.d.head_import, nome_import: x.d.plain_import, escopo: x.d.scoped, candidatas: x.d.candidates, teto: x.d.above,
        amostra: f ? { id: f.id, categoria: cat[f.id], verdade: f.verdade } : null, occ: `${x.path}@${x.start}-${x.end}` });
    }
    const resumo = {};
    for (const c of changes) { const k = `${c.antes} -> ${c.depois}`; resumo[k] = (resumo[k] || 0) + 1; }
    out[p][v] = { total: changes.length, resumo, chamadas: changes };
    console.log(`\n### ${p} ${v}: ${changes.length} mudanças`);
    for (const [k, n] of Object.entries(resumo).sort((a, b) => b[1] - a[1])) console.log(`  ${n}  ${k}`);
    for (const c of changes.filter(c => c.amostra)) console.log(`   AMOSTRA ${c.amostra.id} [${c.amostra.categoria}] ${c.antes} -> ${c.depois} | ${c.texto} | ${c.local}`);
  }
}
fs.writeFileSync(OUT, JSON.stringify(out, null, 1));
