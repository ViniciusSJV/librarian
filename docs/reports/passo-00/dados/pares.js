// Step 0, item 4 (RD-55): are the 40 `pares` of amostra-usos.json identifiable? Measure only.
// For each pair: the call, by `caminho:linha` and text, must be exactly ONE Librarian occurrence (same path, same
// start line, same text); the candidate, by its label `Label (caminho:linha)`, exactly ONE declaration (same label,
// path and start line). Also says whether the candidate is among the Librarian's current targets for that call.
//
//   node docs/reports/passo-00/dados/pares.js --saida <gabarito saida with librarian-hc.json, librarian-rt.json> --out <json>
'use strict';
const fs = require('fs'), path = require('path');
const L = require('../../../../tools/precisao/lib');

const opt = L.parseArgs(process.argv.slice(2));
const fx = JSON.parse(fs.readFileSync(path.join(L.REPO, 'tools/precisao/fixtures/amostra-usos.json'), 'utf8'));
const lib = Object.fromEntries(['hc', 'rt'].map(p => [p, JSON.parse(fs.readFileSync(path.join(opt.saida, `librarian-${p}.json`), 'utf8'))]));
const rows = [];
for (const par of fx.pares) {
  const J = lib[par.projeto];
  const [cp, cl] = [par.chamada.slice(0, par.chamada.lastIndexOf(':')), +par.chamada.slice(par.chamada.lastIndexOf(':') + 1)];
  const exact = J.ocorrencias.filter(o => o.path === cp && o.start_line === cl && o.texto === par.texto);
  // The fixture cuts long texts (70 characters in PH-28, PH-33): a prefix match is reported apart, never mixed.
  const byPrefix = J.ocorrencias.filter(o => o.path === cp && o.start_line === cl && o.texto.startsWith(par.texto));
  const occs = exact.length ? exact : byPrefix;
  const occsLine = J.ocorrencias.filter(o => o.path === cp && o.start_line === cl);
  const m = par.simbolo.match(/^(.*) \((.+):(\d+)\)$/);
  const decls = m ? J.declaracoes.filter(d => d.label === m[1] && d.path === m[2] && d.start_line === +m[3]) : [];
  const occ = occs.length === 1 ? occs[0] : null, decl = decls.length === 1 ? decls[0] : null;
  rows.push({
    id: par.id, projeto: par.projeto, pode_rodar: par.pode_rodar, chamada: `${par.chamada} ${par.texto}`, simbolo: par.simbolo,
    ocorrencias_com_o_texto: exact.length, ocorrencias_com_o_prefixo: byPrefix.length, por_prefixo: !exact.length, ocorrencias_na_linha: occsLine.length, declaracoes_com_o_rotulo: decls.length,
    identificavel: occs.length === 1 && decls.length === 1,
    resposta_hoje: occ?.resposta ? `${occ.resposta.resolution}/${occ.resposta.candidates}` : null,
    candidata_entre_os_alvos_hoje: occ && decl ? (occ.resposta?.alvos ?? []).includes(decl.id) : null,
  });
}
const sum = { pares: rows.length, identificaveis: rows.filter(r => r.identificavel).length,
  identificaveis_so_por_prefixo: rows.filter(r => r.identificavel && r.por_prefixo).length,
  nao_pode_rodar: rows.filter(r => !r.pode_rodar).length, nao_pode_rodar_identificaveis: rows.filter(r => !r.pode_rodar && r.identificavel).length,
  candidata_entre_os_alvos_hoje: rows.filter(r => r.candidata_entre_os_alvos_hoje).length };
fs.writeFileSync(opt.out, JSON.stringify({ resumo: sum, pares: rows }, null, 1) + '\n');
console.log(JSON.stringify(sum));
for (const r of rows) if (!r.identificavel || !r.candidata_entre_os_alvos_hoje) console.log(JSON.stringify(r));
