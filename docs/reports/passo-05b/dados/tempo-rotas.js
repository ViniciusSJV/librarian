// Pergunta /api/calls e /api/used-by de cada símbolo dos runs novos da cópia e conta o que o 5b declararia.
const fs = require('fs');
const L = require('C:/Users/beatl/Documents/Projetos/librarian/tools/precisao/lib.js');
const RUNS = { healthchecks: '20261203-112111', raytracer: '20261203-112118' };
const depths = (process.argv[3] || '1').split(',').map(Number);
(async () => { const t0 = Date.now();
  const root = process.argv[2];
  const s = await L.startStudio(process.env.BIN, root);
  try {
    for (const [key, run] of Object.entries(RUNS)) {
      const g = JSON.parse(fs.readFileSync(`${root}/.studio/projects/${key}/runs/${run}/graph-v2.json`, 'utf8'));
      const syms = Object.entries(g.nodes).filter(([, n]) => n.category === 'symbol').map(([id]) => id).slice(0, key === 'healthchecks' ? Number(process.env.LIM_HC || 1e9) : 1e9);
      for (const depth of depths) { const tk = Date.now();
        const r = { depth, simbolos: syms.length, calls: { respostas_truncadas: 0, node_limit: 0, no_candidate: 0, above_limit: 0, out_of_project: 0, links: 0, links_com_selo: 0, unresolved_com_selo: 0, getattr_etc: {} },
          avisos_calls: {}, avisos_used_by: {}, selos_nos: 0, used_by: { respostas_truncadas: 0, links: 0, links_com_selo: 0, above_limit: 0 } };
        const occSeal = id => g.nodes[id] && (g.nodes[id].order_dependent || g.nodes[id].inside_lambda);
        for (const id of syms) {
          const c = await s.api('POST', '/api/calls', { key, run, node: id, depth, chosen: {} });
          if (c.truncated) r.calls.respostas_truncadas++; for (const n of c.notices||[]) r.avisos_calls[n.id]=(r.avisos_calls[n.id]||0)+1;
          r.calls.links += c.links.length; r.calls.links_com_selo += c.links.filter(l => occSeal(l.occurrence)).length;
          r.calls.out_of_project += c.out_of_project.length;
          for (const u of c.unresolved) {
            if (u.reason === 'NODE_LIMIT') r.calls.node_limit++; else if (u.reason === 'NO_CANDIDATE_IN_PROJECT') r.calls.no_candidate++; else if (u.reason === 'ABOVE_CANDIDATE_LIMIT') r.calls.above_limit++;
            if (occSeal(u.occurrence)) r.calls.unresolved_com_selo++;
          }
          if (depth === 1) for (const x of [...c.links.map(l => ['link', l]), ...c.unresolved.map(u => [u.reason, u]), ...c.out_of_project.map(o => ['out_of_project:' + o.basis, o])]) {
            if (/^(getattr|setattr|hasattr|delattr|import_module)$/.test(x[1].text)) { const k = `${x[1].text} -> ${x[0]}`; r.calls.getattr_etc[k] = (r.calls.getattr_etc[k] || 0) + 1; }
          }
          const u = await s.api('GET', `/api/used-by?key=${key}&run=${run}&node=${encodeURIComponent(id)}&depth=${depth}`);
          if (u.truncated) r.used_by.respostas_truncadas++; for (const n of u.notices||[]) r.avisos_used_by[n.id]=(r.avisos_used_by[n.id]||0)+1;
          r.used_by.links += u.links.length; r.used_by.links_com_selo += u.links.filter(l => occSeal(l.occurrence)).length; r.used_by.above_limit += u.above_limit.length;
        }
        r.ms = Date.now() - tk; console.log(key, JSON.stringify(r));
      }
    }
  } finally { s.stop(); console.log("ms", Date.now() - t0); }
})().catch(e => { console.error(e); process.exit(1); });
