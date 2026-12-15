// Passo 5f: monta docs/reports/passo-05f/lote-N.md (spec-05f, itens 2 e 3; RD-231) a partir de
//   - fichas.json (a parte mecânica, de extrai.js) e
//   - notas-lote-N.json (a leitura do fonte pela sessão: o receptor, a classe e as bases, a pergunta que decide e a
//     PROPOSTA; cada nota marcada [verificado] ou [leitura]).
// Uso: node monta-lote.js <fichas.json> <notas-lote-N.json> <saida.md> [api-201.json]
//   api-201.json (de api-201.js): a relação que a API dá a cada ocorrência, lida pela conta (categoria.js), e,
//   desde o api-201-v2.json, o `candidates` da API.
// Ordem: primeiro as de "fonte obrigatório" (RD-231), depois as outras; dentro de cada grupo, a ordem dos ids.
// As colunas "verdade" e "como conferiu" ficam vazias: são do usuário.
'use strict';
const fs = require('fs'), path = require('path');
const { classify, answerOf } = require('./categoria');
const [FICHAS, NOTAS, OUT, API] = process.argv.slice(2);
const APIR = API ? JSON.parse(fs.readFileSync(API, 'utf8')).chamadas : [];
const REL = new Map(APIR.map(r => [r.id, r.relacoes[0] ?? null]));
// `candidates_api` (desde o api-201-v2.json): o número que o portão lê (lib.js:164) e que vai para a fixture.
const CAND = new Map(APIR.filter(r => 'candidates_api' in r).map(r => [r.id, r.candidates_api]));
const F = JSON.parse(fs.readFileSync(FICHAS, 'utf8'));
const N = JSON.parse(fs.readFileSync(NOTAS, 'utf8'));

// Notes: one per id, or a group template applied to several ids ({onde}, {dono}, {texto} are filled in).
const notes = {};
for (const g of N.grupos ?? []) for (const id of g.ids) notes[id] = { ...g, ids: undefined };
Object.assign(notes, N.chamadas ?? {});
const fill = (s, x) => typeof s === 'string' ? s.replace(/\{(\w+)\}/g, (_, k) => x[k] != null ? String(x[k]).replace(/\s+/g, ' ').trim() : `{${k}}`) : s; // uma linha só: o texto da chamada pode ter várias, com \r

for (const x of F) if (notes[x.id]?.grupo_47) x.grupo_47 = notes[x.id].grupo_47; // movida à mão (documentacao-5f/parada-1.md, seção 2.1): o as47.json é a saída do script e não muda
const mine = F.filter(x => N.estratos.includes(x.estrato));
const miss = mine.filter(x => !notes[x.id]).map(x => x.id);
if (miss.length) throw new Error(`sem nota: ${miss.join(', ')}`);
const order = [...mine.filter(x => x.obrigatorio), ...mine.filter(x => !x.obrigatorio)];

const cell = s => String(s ?? '').replace(/\|/g, '\\|').replace(/\r?\n|\r/g, ' ');
const lib = r => r.classe === 'fora' ? `para fora (\`${r.basis}\`)` : r.classe === 'lacuna' ? `lacuna \`${r.gap}\`${r.module_not_analysed ? ' (`module_not_analysed`)' : ''}`
  : `${r.classe} \`${r.resolution}\`${r.reason ? ` ${r.reason}` : ''}`;
const libTargets = (r, alvos) => r.classe === 'fora' || r.classe === 'lacuna' ? '' : ` → ${alvos.join('; ')}`;
const mypy = m => !m ? 'sem registro' : m.alvos.length ? m.alvos.map(a => a.replace(/^ext:/, 'externo: ')).join('; ') : `sem alvo (${m.motivo ?? '?'})`;
const truthText = v => v.alvo ? `alvo: ${v.alvo}${v.relacao ? ` (${v.relacao})` : ''}` : v.externo ? `externo: ${v.externo}` : v.ambigua ? `ambígua: ${v.ambigua.join('; ')}` : JSON.stringify(v);

const L = [];
const nObr = order.filter(x => x.obrigatorio).length;
L.push(`# Passo 5f, lote ${N.lote}: ${N.estratos.join(' e ')} (${order.length} chamadas)`, '');
L.push(N.cabecalho.map(l => fill(l, {})).join('\n'), '');
L.push(`**Fonte obrigatório** (RD-231): ${nObr} de ${order.length}, marcadas com **F** e listadas primeiro (o porquê na coluna "obrig."). As outras ${order.length - nObr} podem ser conferidas sobre a tabela. **N** marca as que tocam um arquivo que o leitor de Python não entende (RD-227).`, '');
L.push('As duas últimas colunas são suas: **verdade** (`ok`, ou a correção: o alvo como `Rótulo (caminho:linha)`, `externo: …` ou `ambígua: …`) e **como conferiu** (`fonte` ou `tabela`). A coluna "proposta" é do agente: **PROPOSTA**, não verdade (DEC-22).', '');
L.push('| # | id | obrig. | ARQUIVO:linha | texto | Librarian (recorte) | mypy | inteiro | proposta | verdade | como conferiu |', '|---:|---|---|---|---|---|---|---|---|---|---|');
order.forEach((x, i) => {
  const n = notes[x.id];
  const inteiro = x.difere_do_inteiro ? `**difere** (${x.grupo_47 ?? '?'}): ${lib(x.inteiro)}${libTargets(x.inteiro, x.inteiro.alvos_com_local)}` : 'igual';
  const ob = x.obrigatorio ? `**F** (${x.motivos.join('; ')})` : '—';
  L.push(`| ${i + 1} | ${x.id} | ${ob}${x.nao_lido ? ' **N**' : ''} | \`${x.onde}\` | \`${cell(x.texto.split('\n')[0].slice(0, 70))}\` | ${cell(lib(x.librarian) + libTargets(x.librarian, x.librarian.alvos_pelo_grafo))} | ${cell(mypy(x.mypy))} | ${cell(inteiro)} | PROPOSTA: ${cell(truthText(n.verdade))} (${n.certeza}) |  |  |`);
});
L.push('', '## As fichas', '');
L.push('Em cada ficha: o trecho do fonte (`>` marca a linha da chamada; `|`, as outras linhas da ocorrência), a ocorrência inteira pelos bytes da `occKey`, o dono no grafo do recorte, o que há em volta, o receptor, a classe e as bases, as respostas, a pergunta que decide e a PROPOSTA. A categoria ao lado da proposta é a conta do portão (`classify`, `tools/precisao/portao.js:72-80`, copiada em `dados/categoria.js`) se a proposta for aceita.', '');
order.forEach((x, i) => {
  const n = notes[x.id];
  const v = n.verdade;
  const catR = classify(answerOf(x.librarian, x.librarian.alvos_pelo_grafo, x.librarian.alvos_kind, REL.get(x.id)), v);
  const catI = classify(answerOf(x.inteiro, x.inteiro.alvos_com_local, x.inteiro.alvos_kind, REL.get(x.id)), v);
  L.push(`### ${i + 1}. ${x.id} · ${x.estrato} · \`${x.onde}\`${x.obrigatorio ? ` · fonte obrigatório (${x.motivos.join('; ')})` : ''}${x.nao_lido ? ' · arquivo não lido (RD-227)' : ''}`, '');
  L.push('```text', ...x.trecho, '```', '');
  const occ = x.ocorrencia.texto.length > 400 ? x.ocorrencia.texto.slice(0, 400) + ' …' : x.ocorrencia.texto;
  L.push(`- **A ocorrência** \`${x.occKey}\` (linhas ${x.ocorrencia.linhas[0]}${x.ocorrencia.linhas[1] !== x.ocorrencia.linhas[0] ? `–${x.ocorrencia.linhas[1]}` : ''}, \`${x.ocorrencia.kind}\`): \`${cell(occ.replace(/\s*\n\s*/g, ' '))}\`. ${fill(n.chamada ?? '', x)} [verificado]`);
  L.push(`- **O dono** no grafo do recorte: \`${x.dono}\` (${x.dono_kind}) [verificado].`);
  if (x.em_volta.length) L.push(`- **Em volta** (leitura do texto): ${x.em_volta.map(e => `\`${cell(e.head.slice(0, 120))}\` (:${e.line})`).join(' ⊂ ')}.`);
  if (n.receptor) L.push(`- **O receptor:** ${fill(n.receptor, x)}`);
  if (n.classe) L.push(`- **A classe e as bases:** ${fill(n.classe, x)}`);
  L.push(`- **O Librarian (recorte):** ${lib(x.librarian)}, \`basis\` \`${x.librarian.basis}\`${CAND.has(x.id) ? `, \`candidates\` ${CAND.get(x.id)} na API (o que o portão lê)${CAND.get(x.id) !== x.librarian.candidates ? ` e ${x.librarian.candidates} no medidor (todas as declarações com o nome)` : ''}` : x.librarian.candidates != null ? `, \`candidates\` do medidor: ${x.librarian.candidates}` : ''}${libTargets(x.librarian, x.librarian.alvos_pelo_grafo.map((a, k) => `${a} [${x.librarian.alvos_kind[k]}]`))} [verificado, no grafo].`);
  L.push(`- **O mypy:** ${mypy(x.mypy)}${x.mypy?.fullnames?.length ? ` (\`${x.mypy.fullnames.join('`, `')}\`)` : ''}. ${fill(n.mypy ?? '', x)}`);
  L.push(`- **O inteiro:** ${lib(x.inteiro)}${libTargets(x.inteiro, x.inteiro.alvos_com_local)}${x.difere_do_inteiro ? ` — **difere** do recorte em ${x.difere_em.join(', ')} (grupo ${x.grupo_47})` : ' — igual ao recorte'} [verificado, o local pelo id do alvo].`);
  if (n.fonte) L.push(`- **No fonte:** ${fill(n.fonte, x)}`);
  L.push(`- **A pergunta que decide:** ${fill(n.pergunta, x)}`);
  L.push(`- **PROPOSTA** (do agente; aguarda o usuário): \`${JSON.stringify(v)}\`, certeza \`${n.certeza}\`. ${fill(n.justificativa, x)} → categoria pelo portão: **${catR}** no recorte, **${catI}** no inteiro${catR !== catI ? ' (**seria artefato do recorte**, RD-226)' : ''}.`, '');
  if (n.correcao) L.splice(L.length - 1, 0, `- **CORREÇÃO DO USUÁRIO** (vale no lugar da proposta): \`${JSON.stringify(n.correcao.verdade)}\`. ${n.correcao.justificativa} → categoria pelo portão: **${classify(answerOf(x.librarian, x.librarian.alvos_pelo_grafo, x.librarian.alvos_kind, REL.get(x.id)), n.correcao.verdade)}** (recorte), **${classify(answerOf(x.inteiro, x.inteiro.alvos_com_local, x.inteiro.alvos_kind, REL.get(x.id)), n.correcao.verdade)}** (inteiro).`);
});
fs.writeFileSync(OUT, L.join('\n'));
const cats = {};
for (const x of order) { const n = notes[x.id]; const c = classify(answerOf(x.librarian, x.librarian.alvos_pelo_grafo, x.librarian.alvos_kind, REL.get(x.id)), n.verdade); cats[c] = (cats[c] || 0) + 1; }
console.log(JSON.stringify({ chamadas: order.length, obrigatorias: nObr, nao_lidos: order.filter(x => x.nao_lido).length, categorias_se_aceitas: cats }));
