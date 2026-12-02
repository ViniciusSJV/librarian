// Builds the scratch copy of the gate with the proposed step-4 classification (Parada 1 proof only).
const fs = require('fs');
const P = 'C:/Users/beatl/Documents/Projetos/librarian/tools/precisao';
let s = fs.readFileSync(P + '/portao.js', 'utf8');
const rep = (a, b) => { if (!s.includes(a)) throw new Error('não achou: ' + a.slice(0, 60)); s = s.replace(a, b); };
rep("const L = require('./lib');", `const L = require('${P}/lib');`);
rep("const FIX = path.join(__dirname, 'fixtures');", `const FIX = '${P}/fixtures';`);
rep("const CATS = ['correta', 'link_falso', 'candidatos_falsos', 'ambigua', 'sem_candidato'];", "const CATS = ['correta', 'link_falso', 'candidatos_falsos', 'ambigua', 'sem_candidato', 'fora_certa'];");
// The rule before step 4 keeps its body under a new name; `classify` becomes the step-4 one.
rep('function classify(a, truth) {', 'function classifyBefore4(a, truth) {');
rep('/** The rule before DEC-40 (step 2.3a), frozen:', `/** Step 4 (proposed): the certainty the answer gives (\`certainty\`, \`out_of_project\`) or, when absent (before
 *  step 4), the one its resolution meant: a settled resolution is full, a homonym dashed, no candidate and above
 *  the limit a gap. A dashed link is right when the truth is among its candidates (\`ambigua\`); a full link to
 *  OUT_OF_PROJECT is right only against a truth \`externo\` (\`fora_certa\`, RD-62). A full link to the project is
 *  judged as before (DEC-40 included). */
function certaintyOf(a) {
  if (a.certainty) return a.certainty;
  if (a.resolution === 'no_candidate_in_project' || a.resolution === 'above_candidate_limit') return 'gap';
  if (a.resolution === 'homonym') return 'dashed';
  if (LINKED.has(a.resolution)) return 'full';
  throw new Error(\`resolução desconhecida: \${a.resolution}\`);
}
function classify(a, truth) {
  const cert = certaintyOf(a), shown = a.targets.map(show);
  if (cert === 'full' && a.out_of_project) return truth.externo ? 'fora_certa' : 'link_falso';
  if (cert === 'gap') return a.resolution === 'above_candidate_limit' ? (truth.ambigua || truth.alvo ? 'ambigua' : 'candidatos_falsos') : 'sem_candidato';
  if (cert === 'dashed') {
    const any = truth.ambigua ? truth.ambigua.some(t => shown.includes(t)) : truth.alvo && shown.includes(truth.alvo);
    return any ? 'ambigua' : 'candidatos_falsos';
  }
  return classifyBefore4({ ...a, resolution: LINKED.has(a.resolution) ? a.resolution : 'chosen' }, truth);
}

/** The rule before DEC-40 (step 2.3a), frozen:`);
// Facts: a dashed link is read as a homonym.
rep("  if (truth.ambigua && a.resolution !== 'homonym') return 'errado';\n  if (a.resolution === 'homonym') return right ? 'suspeito' : 'errado';",
  "  const dashed = a.resolution === 'homonym' || a.certainty === 'dashed';\n  if (a.certainty === 'full' && a.out_of_project) return truth.externo ? 'correto' : 'errado';\n  if (truth.ambigua && !dashed) return 'errado';\n  if (dashed) return right ? 'suspeito' : 'errado';");
// The invariant: a dashed link is a possible use.
rep("  const kindOf = resolution => resolution === 'homonym' ? 'possible' : 'linked';", "  const kindOf = l => l.resolution === 'homonym' || l.certainty === 'dashed' ? 'possible' : 'linked';");
rep("      const kind = kindOf(l.resolution), u = inUses.get(b)?.get(l.occurrence);", "      const kind = kindOf(l), u = inUses.get(b)?.get(l.occurrence);");
// Each call of the sample by both rules, side by side.
rep("categoria: classify(a, c.verdade), categoria_regra_anterior: classifyBefore40(a, c.verdade),", "categoria: classify(a, c.verdade), categoria_antes_do_passo4: classifyBefore4(a, c.verdade), categoria_regra_anterior: classifyBefore40(a, c.verdade),");
// The rule: link_falso does not rise; right answers (full to the project or outside) do not fall, except the changes
// of an approved forecast; with a forecast, every change of category must be in it.
rep("    if ((a.correta ?? 0) < (b.correta ?? 0)) fail.push(`${LANGS[lang]}: corretas caíram de ${b.correta ?? 0} para ${a.correta ?? 0}`);",
`    const prev = now.previsao?.[lang] ?? {}, moved = new Map();
    for (const s of now.projetos[lang].amostra) { const old = base.projetos[lang].amostra.find(x => x.id === s.id); if (old && old.categoria !== s.categoria) moved.set(s.id, [old.categoria, s.categoria]); }
    if (now.previsao) for (const [id, [o, n]] of moved) if (prev[id] !== n) fail.push(\`\${LANGS[lang]}: \${id} mudou de \${o} para \${n}, fora da previsão\${prev[id] ? \` (previsto: \${prev[id]})\` : ''}\`);
    if (now.previsao) for (const id of Object.keys(prev)) if (!moved.has(id)) fail.push(\`\${LANGS[lang]}: \${id} previsto para \${prev[id]} e não mudou\`);
    const right = c => (c.correta ?? 0) + (c.fora_certa ?? 0);
    const allowed = [...moved].filter(([id, [o]]) => now.previsao && prev[id] && ['correta', 'fora_certa'].includes(o)).length;
    if (right(a) + allowed < right(b)) fail.push(\`\${LANGS[lang]}: corretas (cheias certas, no projeto ou para fora) caíram de \${right(b)} para \${right(a)}\`);`);
rep("'| | Corretas | link_falso | candidatos_falsos | Ambíguas | Sem candidato | Não encontradas |', '|---|---|---|---|---|---|---|');\n    const added = {};",
  "'| | Corretas | link_falso | candidatos_falsos | Ambíguas | Sem candidato | Fora certa | Não encontradas |', '|---|---|---|---|---|---|---|---|');\n    const added = {};");
rep("${c.sem_candidato ?? 0}${delta(c.sem_candidato ?? 0, b && (b.sem_candidato ?? 0))} | ${c['ocorrência não encontrada'] ?? 0} |`);\n    }\n    if (Object.keys(added).length) {",
  "${c.sem_candidato ?? 0}${delta(c.sem_candidato ?? 0, b && (b.sem_candidato ?? 0))} | ${c.fora_certa ?? 0}${delta(c.fora_certa ?? 0, b && (b.fora_certa ?? 0))} | ${c['ocorrência não encontrada'] ?? 0} |`);\n    }\n    if (Object.keys(added).length) {");
rep("  // DEC-40: every call of the sample by the rule before it, and the declaration that runs it.",
`  if (r.projetos) {
    const differ = [];
    let all = 0;
    for (const p of Object.values(r.projetos)) for (const s of p.amostra.filter(s => s.categoria_antes_do_passo4)) { all++; if (s.categoria !== s.categoria_antes_do_passo4) differ.push(\`- \${s.id}: \${s.categoria_antes_do_passo4} pela regra anterior → \${s.categoria} pela do passo 4 (\${s.resposta})\`); }
    L1.push('', '## Classificação do passo 4 contra a anterior', '', \`Chamadas classificadas pelas duas: \${all}. Com categoria diferente:\`, '', ...(differ.length ? differ : ['Nenhuma.']));
  }
  // DEC-40: every call of the sample by the rule before it, and the declaration that runs it.`);
rep("  const fail = base ? gate(result, base) : [];", "  if (typeof opt.previsao === 'string') result.previsao = readJson(path.resolve(opt.previsao));\n  const fail = base ? gate(result, base) : [];");
rep("path.join(__dirname, 'sinteticos', p)", `path.join('${P}', 'sinteticos', p)`);
fs.writeFileSync(process.argv[2], s);
