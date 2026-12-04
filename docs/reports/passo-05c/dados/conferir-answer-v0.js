// Passo 5c, Parada 1: conferência parcial do answer-v0.schema.json, só com o Node (nenhum validador instalado).
//   node docs/reports/passo-05c/dados/conferir-answer-v0.js
// 1. O schema é JSON; usa só palavras-chave do draft 2020-12 da lista abaixo; todo $ref aponta para um $defs que existe.
// 2. Uma resposta real gravada (crates/librarian-llm-engine/tests/fixtures/world-chain-sonnet.txt), convertida para o
//    formato novo pela regra de converter() abaixo, passa; a conversão é gravada em answer-world-chain.v0.json.
// 3. Casos que devem falhar: a resposta original (formato de hoje), LACUNA, sem modelo, campo a mais, sem claims, patch.
// O que este script NÃO faz: validar o schema contra o meta-schema 2020-12. Só confere as palavras-chave que usa.
'use strict';
const fs = require('fs'), path = require('path');
const raiz = path.resolve(__dirname, '../../../..');
const schema = JSON.parse(fs.readFileSync(path.join(raiz, 'docs/plano/contrato/answer-v0.schema.json'), 'utf8'));

const CONHECIDAS = new Set(['$schema', '$id', '$defs', '$ref', 'title', 'description', 'type', 'required', 'properties',
  'additionalProperties', 'items', 'minItems', 'minLength', 'minimum', 'enum', 'const', 'oneOf']);
const falhas = [];
(function palavras(no, onde) {
  if (Array.isArray(no)) return no.forEach((x, i) => palavras(x, `${onde}[${i}]`));
  if (!no || typeof no !== 'object') return;
  for (const [k, v] of Object.entries(no)) {
    const nomes = onde.endsWith('/properties') || onde.endsWith('/$defs');
    if (!nomes && !CONHECIDAS.has(k)) falhas.push(`palavra-chave desconhecida ${k} em ${onde}`);
    if (k === '$ref' && !(v.startsWith('#/$defs/') && schema.$defs[v.slice(8)])) falhas.push(`$ref sem destino ${v} em ${onde}`);
    if (!['enum', 'const', 'required', 'description', 'title'].includes(k)) palavras(v, `${onde}/${k}`);
  }
})(schema, '#');
if (schema.$schema !== 'https://json-schema.org/draft/2020-12/schema') falhas.push('$schema não é o 2020-12');
if (schema.$id !== 'librarian/answer/v0') falhas.push('$id diferente de librarian/answer/v0');

// O validador mínimo das palavras-chave acima.
function valida(s, v, onde = '$') {
  if (s.$ref) return valida(schema.$defs[s.$ref.slice(8)], v, onde);
  const erros = [];
  const tipo = x => x === null ? 'null' : Array.isArray(x) ? 'array' : Number.isInteger(x) ? 'integer' : typeof x;
  if (s.type) {
    const tipos = [].concat(s.type);
    if (!tipos.some(t => t === tipo(v) || (t === 'number' && typeof v === 'number'))) return [`${onde}: tipo ${tipo(v)}, esperado ${tipos}`];
  }
  if ('const' in s && JSON.stringify(v) !== JSON.stringify(s.const)) erros.push(`${onde}: diferente de ${JSON.stringify(s.const)}`);
  if (s.enum && !s.enum.some(e => JSON.stringify(e) === JSON.stringify(v))) erros.push(`${onde}: ${JSON.stringify(v)} fora de ${s.enum}`);
  if (s.minLength != null && typeof v === 'string' && [...v].length < s.minLength) erros.push(`${onde}: curta`);
  if (s.minimum != null && typeof v === 'number' && v < s.minimum) erros.push(`${onde}: menor que ${s.minimum}`);
  if (s.minItems != null && Array.isArray(v) && v.length < s.minItems) erros.push(`${onde}: menos de ${s.minItems}`);
  if (s.items && Array.isArray(v)) v.forEach((x, i) => erros.push(...valida(s.items, x, `${onde}[${i}]`)));
  if (tipo(v) === 'object') {
    for (const r of s.required ?? []) if (!(r in v)) erros.push(`${onde}: falta ${r}`);
    for (const [k, x] of Object.entries(v)) {
      if (s.properties?.[k]) erros.push(...valida(s.properties[k], x, `${onde}.${k}`));
      else if (s.additionalProperties === false) erros.push(`${onde}: campo a mais ${k}`);
    }
  }
  if (s.oneOf) {
    const passam = s.oneOf.filter(o => valida(o, v, onde).length === 0).length;
    if (passam !== 1) erros.push(`${onde}: oneOf com ${passam} opções válidas`);
  }
  return erros;
}

// A conversão de uma resposta de hoje para o formato novo: sai schema_version, entram answer_schema, model e
// answer_permissions (as do contexto gravado), LACUNA vira GAP. O modelo não foi gravado na época: só o apelido.
function converter(antiga, permissoes, modelo) {
  const { schema_version, claims, ...resto } = antiga;
  if (schema_version !== 1 || Object.keys(resto).length) throw new Error('não é uma resposta de hoje');
  return { answer_schema: 'librarian/answer/v0', model: modelo, answer_permissions: permissoes,
    claims: claims.map(c => ({ ...c, kind: c.kind === 'LACUNA' ? 'GAP' : c.kind })) };
}

const fixtures = path.join(raiz, 'crates/librarian-llm-engine/tests/fixtures');
const antiga = JSON.parse(fs.readFileSync(path.join(fixtures, 'world-chain-sonnet.txt'), 'utf8'));
const contexto = JSON.parse(fs.readFileSync(path.join(fixtures, 'world-chain-context.json'), 'utf8'));
const nova = converter(antiga, contexto.answer_permissions, { name: 'sonnet', version: 'not-recorded' });
// Gravada com as chaves em ordem alfabética, como o serde_json do Rust as escreve (sem preserve_order): o teste
// recorded_answers_convert_to_v0_byte_for_byte_and_as_recorded_are_refused (llm-engine/tests/claims.rs) refaz a
// conversão em Rust e confere byte a byte contra este arquivo (D7). A ordem não muda o que a resposta diz.
const ordenado = v => Array.isArray(v) ? v.map(ordenado) : v && typeof v === 'object'
  ? Object.fromEntries(Object.keys(v).sort().map(k => [k, ordenado(v[k])])) : v;
fs.writeFileSync(path.join(__dirname, 'answer-world-chain.v0.json'), JSON.stringify(ordenado(nova), null, 2) + '\n');

const casos = [
  ['a resposta real convertida', nova, true],
  ['a resposta real como está gravada (formato de hoje)', antiga, false],
  ['LACUNA no lugar de GAP', { ...nova, claims: nova.claims.map(c => ({ ...c, kind: c.kind === 'GAP' ? 'LACUNA' : c.kind })) }, false],
  ['sem model', (({ model, ...r }) => r)(nova), false],
  ['model sem version', { ...nova, model: { name: 'sonnet' } }, false],
  ['sem answer_permissions', (({ answer_permissions, ...r }) => r)(nova), false],
  ['campo a mais no topo', { ...nova, conclusion: 'x' }, false],
  ['claims vazio', { ...nova, claims: [] }, false],
  ['patch num claim (fora do v0)', { ...nova, claims: [{ ...nova.claims[0], patch: '--- a' }] }, false],
  ['edit com op desconhecida', { ...nova, claims: [{ ...nova.claims[0], kind: 'HYPOTHESIS', verification_plan: 'medir',
    edits: [{ path: 'a', op: 'delete', start_line: 1, end_line: 1, new_lines: [] }] }] }, false],
];
let ok = 0;
for (const [nome, valor, espera] of casos) {
  const erros = valida(schema, valor);
  const passou = erros.length === 0;
  console.log(`${passou === espera ? 'ok   ' : 'FALHA'} ${nome}: ${passou ? 'válida' : 'inválida (' + erros.slice(0, 2).join('; ') + ')'}`);
  if (passou === espera) ok++; else falhas.push(nome);
}
console.log(`\n${ok} de ${casos.length} casos como esperado; ${falhas.length} falha(s)${falhas.length ? ': ' + falhas.join(' | ') : ''}`);
process.exit(falhas.length ? 1 : 0);
