// Passo 5f2, Parada 4a: grava as marcas de artefato (RD-226, RD-241) na tools/precisao/fixtures/amostra-polar.json, a
// partir da medição da P3 (docs/reports/passo-05f2/parada-3.md, seção 11), validada pelo usuário em 19/12/2026.
//   - A fonte das marcas é o marcas.json da P3 (…\passo-05f2\p3\marcas\marcas.json), conferido pelo sha256: a categoria
//     do portão no recorte (run 20261219-002215) e no Polar inteiro (run 20261219-002234), com o leitor novo (v12).
//   - Muda a chave artefato_do_recorte e, nas três que saem (PL-080, 084 e 092), acrescenta a NOTA ao fim da
//     justificativa, sem apagar nada (decisão do usuário, 19/12/2026, Parada 4a; RD-248). A verdade, as occKey, as
//     outras justificativas e o resto ficam: o script confere, chamada a chamada, que tudo fora disso sai igual, e que
//     cada justificativa nova é a de antes seguida de um espaço e da NOTA.
//   - O grupo: o da marca de hoje; numa marca nova, o grupo_47 da ficha do 5f (a mesma regra de
//     docs/reports/passo-05f/dados/monta-fixture.js:73). O motivo: o de hoje, se as duas categorias não mudaram ou se
//     só a do inteiro mudou (PL-187); senão, o texto do padrão (abaixo).
//   - Recusa sem gravar se as listas não forem as validadas (saem 3, entram 8, mudam 2, ficam 26).
// Uso: node marca-fixture.js <marcas.json da P3> <fichas.json do 5f> [--gravar]
// Sem --gravar, só confere e mostra o que mudaria. Roda sobre a fixture do commit 09183e8 (a de antes da Parada 4a):
//   git checkout 09183e8 -- tools/precisao/fixtures/amostra-polar.json
// Sobre a fixture já gravada ele recusa, porque a marca de hoje não é mais a que a P3 leu.
'use strict';
const fs = require('fs'), path = require('path'), crypto = require('crypto');
const [MARCAS, FICHAS, flag] = process.argv.slice(2);
const FIX = path.join(__dirname, '../../../../tools/precisao/fixtures/amostra-polar.json');
const SHA_MARCAS = 'eb42afd160d84572d5c5c8aa0c493533f37c443633cfc273e04f46bcf4cab0fe';
const fail = [];
const eq = (a, b) => JSON.stringify([...a].sort()) === JSON.stringify([...b].sort());
const sha = f => crypto.createHash('sha256').update(fs.readFileSync(f)).digest('hex');
if (sha(MARCAS) !== SHA_MARCAS) { console.error(`recusado: o marcas.json não é o da P3 (${sha(MARCAS)})`); process.exit(1); }

const text = fs.readFileSync(FIX, 'utf8'), fx = JSON.parse(text);
const M = new Map(JSON.parse(fs.readFileSync(MARCAS, 'utf8')).chamadas.map(c => [c.id, c]));
const G47 = new Map(JSON.parse(fs.readFileSync(FICHAS, 'utf8')).map(x => [x.id, (x.grupo_47 ?? '').trim()]));

// The reasons of the two patterns the categories brought (RD-241). The others keep today's.
const LIMITE_PROJETO = 'o limite de candidatas: no recorte as homônimas cabem, e sai tracejada com o alvo entre as candidatas; no inteiro passam do limite, e sai lacuna acima do limite, com a verdade no projeto (RD-241)';
const LIMITE_FORA = 'a verdade é de fora do projeto; no recorte há um só homônimo, errado, e sai tracejada sem a verdade; no inteiro há mais homônimos que o limite, e sai lacuna acima do limite (RD-241)';
const MOTIVO = { 'ambigua/lacuna_acima_do_limite_projeto': LIMITE_PROJETO, 'candidatos_falsos/lacuna_acima_do_limite_fora': LIMITE_FORA };
// The note the user decided for the calls whose mark leaves (19/12/2026, RD-248): appended, nothing erased.
const NOTA = '(19/12/2026, 5f2: desde o perfil v12 o arquivo é lido, e a chamada sai correta.)';
const COM_NOTA = ['PL-080', 'PL-084', 'PL-092'];
const SEM_NOTA = ({ artefato_do_recorte, justificativa, ...resto }, id) => COM_NOTA.includes(id) ? resto : { justificativa, ...resto };
const justAntes = new Map(fx.chamadas.map(c => [c.id, c.justificativa]));

const saem = [], entram = [], mudam = [], ficam = [];
const antes = JSON.stringify(fx.chamadas.map(c => SEM_NOTA(c, c.id)));
for (const c of fx.chamadas) {
  const m = M.get(c.id), hoje = c.artefato_do_recorte;
  if (!m) { fail.push(`${c.id}: fora do marcas.json`); continue; }
  // The P3 read today's mark from this same fixture: it has to be the same.
  const lida = m.marca_hoje ? `${m.marca_hoje.recorte}/${m.marca_hoje.inteiro}` : null;
  if (lida !== (hoje ? `${hoje.recorte}/${hoje.inteiro}` : null)) fail.push(`${c.id}: a marca de hoje (${hoje && hoje.recorte}) não é a que a P3 leu (${lida})`);
  if (m.recorte === 'link_falso' || m.inteiro === 'link_falso') fail.push(`${c.id}: link_falso (RD-232)`);
  if (m.artefato_agora !== (m.recorte !== m.inteiro)) fail.push(`${c.id}: artefato_agora não confere com as categorias`);
  if (!m.artefato_agora) {
    if (hoje) { saem.push(c.id); c.artefato_do_recorte = null; }
    if (COM_NOTA.includes(c.id)) {
      if (c.justificativa.includes(NOTA)) fail.push(`${c.id}: a justificativa já tem a nota`);
      if (m.recorte !== 'correta') fail.push(`${c.id}: a nota diz correta, e a P3 deu ${m.recorte}`);
      c.justificativa = `${c.justificativa} ${NOTA}`;
    }
    continue;
  }
  const par = `${m.recorte}/${m.inteiro}`;
  if (hoje && `${hoje.recorte}/${hoje.inteiro}` === par) { ficam.push(c.id); continue; }
  const grupo = hoje ? hoje.grupo : G47.get(c.id);
  if (!grupo) fail.push(`${c.id}: marca nova sem grupo_47`);
  // A changed mark whose cut category stays (PL-187) keeps today's reason: it already says "acima do limite" for the whole.
  const motivo = MOTIVO[par] ?? (hoje && hoje.recorte === m.recorte ? hoje.motivo : undefined);
  if (!motivo) fail.push(`${c.id}: marca nova ou mudada sem motivo para ${par}`);
  (hoje ? mudam : entram).push(c.id);
  c.artefato_do_recorte = { grupo, recorte: m.recorte, inteiro: m.inteiro, motivo };
}
const depois = JSON.stringify(fx.chamadas.map(c => SEM_NOTA(c, c.id)));
if (antes !== depois) fail.push('mudou algo fora de artefato_do_recorte e das três justificativas');
for (const c of fx.chamadas) {
  const nova = COM_NOTA.includes(c.id) ? `${justAntes.get(c.id)} ${NOTA}` : justAntes.get(c.id);
  if (c.justificativa !== nova) fail.push(`${c.id}: a justificativa não é a de antes${COM_NOTA.includes(c.id) ? ' seguida da nota' : ''}`);
}
const notas = fx.chamadas.filter(c => c.justificativa.includes(NOTA)).map(c => c.id);
if (!eq(notas, COM_NOTA)) fail.push(`a nota em ${notas.join(', ')}; esperava ${COM_NOTA.join(', ')}`);

const want = { saem: ['PL-080', 'PL-084', 'PL-092'], entram: ['PL-056', 'PL-059', 'PL-152', 'PL-155', 'PL-156', 'PL-159', 'PL-171', 'PL-174'], mudam: ['PL-109', 'PL-187'] };
for (const [k, v] of Object.entries(want)) if (!eq({ saem, entram, mudam }[k], v)) fail.push(`${k}: ${({ saem, entram, mudam })[k].join(', ')}; esperava ${v.join(', ')}`);
const total = fx.chamadas.filter(c => c.artefato_do_recorte).length;
if (total !== 26) fail.push(`marcas: ${total}; esperava 26`);

console.log(JSON.stringify({ saem, entram, mudam, ficam: ficam.length, marcas: total, falhas: fail }, null, 1));
for (const id of [...entram, ...mudam]) console.log(id, JSON.stringify(fx.chamadas.find(c => c.id === id).artefato_do_recorte));
for (const id of COM_NOTA) console.log(id, 'justificativa:', fx.chamadas.find(c => c.id === id).justificativa);
if (fail.length) { console.error(`NÃO gravei: ${fail.length} falha(s)`); process.exit(1); }
if (flag === '--gravar') { fs.writeFileSync(FIX, JSON.stringify(fx, null, 2) + '\n'); console.log('gravado', sha(FIX)); }
else console.log('só conferido; para gravar, --gravar');
