// Compara o resultado do portão com a linha de base: níveis, usos (amostra), fatos e população.
const [R, B] = process.argv.slice(2); const r = require(R), b = require(B);
const S = JSON.stringify;
const diff = (name, x, y) => { const ks = new Set([...Object.keys(x ?? {}), ...Object.keys(y ?? {})]); const d = [...ks].filter(k => S(x?.[k]) !== S(y?.[k])); console.log(name, d.length ? 'DIFERENTE: ' + d.slice(0, 20).join(', ') : 'igual'); return d; };
const asMap = v => Array.isArray(v) ? Object.fromEntries(v.map((e, i) => [e.id ?? e.caso ?? i, e])) : v;
diff('niveis', asMap(r.niveis), asMap(b.niveis));
for (const p of ['hc', 'rt']) {
  diff(`${p}.usos`, asMap(r.projetos[p].usos), asMap(b.projetos[p].usos));
  for (const k of ['populacao', 'amostra_contagem', 'executores']) diff(`${p}.${k}`, { v: r.projetos[p][k] }, { v: b.projetos[p][k] });
}
const fd = diff('fatos', asMap(r.fatos), asMap(b.fatos));
for (const k of fd) console.log('  fato', k, S(b.fatos[k] ?? asMap(b.fatos)[k]).slice(0, 160), '->', S(r.fatos[k] ?? asMap(r.fatos)[k]).slice(0, 160));
console.log('hc.populacao antes', S(b.projetos.hc.populacao).slice(0, 300)); console.log('hc.populacao agora', S(r.projetos.hc.populacao).slice(0, 300));
console.log('rt.populacao antes', S(b.projetos.rt.populacao).slice(0, 300)); console.log('rt.populacao agora', S(r.projetos.rt.populacao).slice(0, 300));
