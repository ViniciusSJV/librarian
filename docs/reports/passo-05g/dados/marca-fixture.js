// Passo 5g, Parada 3a: grava as marcas de artefato (RD-226, RD-259, RD-275) na tools/precisao/fixtures/amostra-polar.json,
// a partir da medição da P2 (docs/reports/passo-05g/parada-2.md, seções 10.3 e 13), validada pelo usuário em 21/12/2026.
//   - A fonte é o amostra.json da P2 (…\passo-05g\p2\transicao\amostra.json), conferido pelo sha256: a categoria do portão
//     de cada chamada da amostra, antes (o código do 5f2) e agora (o código do 5g), no recorte e no Polar inteiro.
//   - Muda só a chave artefato_do_recorte: tira a marca das que deixam de ser artefato e, na que continua artefato com
//     outra categoria, muda só o campo "inteiro" (o grupo, o recorte e o motivo ficam). A verdade, as occKey, as
//     justificativas e o resto ficam: o script confere que, fora de artefato_do_recorte, a fixture sai igual à do HEAD.
//   - Recusa sem gravar se as listas não forem as validadas: saem PL-152, 155, 156, 159 e 171; muda só o campo "inteiro"
//     da PL-186 (ambigua -> correta); nenhuma entra; ficam 21. Recusa também com link_falso (RD-232), com uma marca de
//     hoje diferente da que a P2 leu ou com a fixture da árvore diferente da do HEAD.
//   - Segundo passo, --nota (Parada 3b, decisão do usuário de 22/12/2026, RD-277): parte da fixture com as marcas gravadas
//     (ad22f817…, conferida pelo hash) e acrescenta ao fim do motivo da marca da PL-186 a NOTA abaixo, sem apagar nada,
//     como as notas da RD-248. Confere que só esse motivo mudou e que o novo é o de antes seguido da NOTA.
// Uso: node marca-fixture.js <amostra.json da P2> [--gravar]    (as marcas, sobre a fixture do HEAD)
//      node marca-fixture.js --nota [--gravar]                   (a nota da PL-186, sobre a fixture ad22f817…)
// Sem --gravar, só confere e mostra o que mudaria. Cada passo recusa a fixture que não é a sua de partida.
'use strict';
const fs = require('fs'), path = require('path'), crypto = require('crypto'), { execFileSync } = require('child_process');
const [AMOSTRA, flag] = process.argv.slice(2);
const REPO = path.join(__dirname, '../../../..');
const REL = 'tools/precisao/fixtures/amostra-polar.json';
const FIX = path.join(REPO, REL);
const SHA_AMOSTRA = 'cdf15f6482c08adcf46282a79305d051ea7bab3d3893771b71ebd4e4bb0d834e';
const fail = [];
const eq = (a, b) => JSON.stringify([...a].sort()) === JSON.stringify([...b].sort());
const sha = buf => crypto.createHash('sha256').update(buf).digest('hex');

if (AMOSTRA === '--nota') {
  const SHA_MARCADA = 'ad22f81720b7de933694c499c210b2a23ee09d6f6ac82773861b134cbc9b91e8';
  const NOTA = '(22/12/2026, 5g: desde a regra do singleton, no inteiro sai linha cheia, correta.)';
  const text = fs.readFileSync(FIX, 'utf8');
  if (sha(Buffer.from(text)) !== SHA_MARCADA) { console.error(`recusado: a fixture não é a das marcas gravadas (${sha(Buffer.from(text))})`); process.exit(1); }
  const fx = JSON.parse(text), antes = JSON.parse(text);
  const c = fx.chamadas.find(x => x.id === 'PL-186'), m = c && c.artefato_do_recorte;
  if (!m) fail.push('PL-186 sem marca');
  else {
    if (m.motivo.includes(NOTA)) fail.push('o motivo já tem a nota');
    if (m.recorte !== 'sem_candidato' || m.inteiro !== 'correta') fail.push(`a marca é ${m.recorte}/${m.inteiro}; esperava sem_candidato/correta`);
    m.motivo = `${m.motivo} ${NOTA}`;
  }
  // Only that reason changed: put the old one back and the whole fixture is the one it started from.
  const volta = JSON.parse(JSON.stringify(fx));
  const v = volta.chamadas.find(x => x.id === 'PL-186');
  if (v && v.artefato_do_recorte) v.artefato_do_recorte.motivo = antes.chamadas.find(x => x.id === 'PL-186').artefato_do_recorte.motivo;
  if (JSON.stringify(volta) !== JSON.stringify(antes)) fail.push('mudou algo fora do motivo da PL-186');
  const notas = fx.chamadas.filter(x => x.artefato_do_recorte && x.artefato_do_recorte.motivo.includes(NOTA)).map(x => x.id);
  if (!eq(notas, ['PL-186'])) fail.push(`a nota em ${notas.join(', ')}; esperava PL-186`);
  console.log(JSON.stringify({ motivo_novo: m && m.motivo, marcas: fx.chamadas.filter(x => x.artefato_do_recorte).length, falhas: fail }, null, 1));
  if (fail.length) { console.error(`NÃO gravei: ${fail.length} falha(s)`); process.exit(1); }
  const out = JSON.stringify(fx, null, 2) + '\n';
  if (flag === '--gravar') { fs.writeFileSync(FIX, out); console.log('gravado', sha(Buffer.from(out))); }
  else console.log('só conferido; gravaria', sha(Buffer.from(out)), '; para gravar, --gravar');
  process.exit(0);
}
if (!AMOSTRA || sha(fs.readFileSync(AMOSTRA)) !== SHA_AMOSTRA) { console.error(`recusado: o amostra.json não é o da P2 (${AMOSTRA && sha(fs.readFileSync(AMOSTRA))})`); process.exit(1); }

const text = fs.readFileSync(FIX, 'utf8');
const head = execFileSync('git', ['show', `HEAD:${REL}`], { cwd: REPO, encoding: 'utf8', maxBuffer: 1 << 26 });
if (text !== head) { console.error('recusado: a fixture da árvore não é a do HEAD (já gravada?)'); process.exit(1); }
const fx = JSON.parse(text);
if (JSON.stringify(fx, null, 2) + '\n' !== text) fail.push('a fixture não está no formato JSON.stringify(…, null, 2) com LF');
const P2 = JSON.parse(fs.readFileSync(AMOSTRA, 'utf8'));
const R = new Map(P2.todas.map(r => [r.id, r]));
if (R.size !== fx.chamadas.length) fail.push(`o amostra.json tem ${R.size} chamadas; a fixture, ${fx.chamadas.length}`);

const saem = [], entram = [], mudam = [], ficam = [];
for (const c of fx.chamadas) {
  const r = R.get(c.id), hoje = c.artefato_do_recorte;
  if (!r) { fail.push(`${c.id}: fora do amostra.json`); continue; }
  // The P2 read today's mark from this same fixture: it has to be the same.
  const lida = r.marca_hoje ? `${r.marca_hoje.recorte}/${r.marca_hoje.inteiro}` : null;
  if (lida !== (hoje ? `${hoje.recorte}/${hoje.inteiro}` : null)) fail.push(`${c.id}: a marca de hoje não é a que a P2 leu (${lida})`);
  if ([r.agora.recorte, r.agora.inteiro].includes('link_falso')) fail.push(`${c.id}: link_falso (RD-232)`);
  if (r.artefato_agora !== (r.agora.recorte !== r.agora.inteiro)) fail.push(`${c.id}: artefato_agora não confere com as categorias`);
  if (!r.artefato_agora) {
    if (hoje) { saem.push(c.id); c.artefato_do_recorte = null; }
    continue;
  }
  if (!hoje) { entram.push(c.id); continue; }
  if (hoje.recorte === r.agora.recorte && hoje.inteiro === r.agora.inteiro) { ficam.push(c.id); continue; }
  if (hoje.recorte !== r.agora.recorte) fail.push(`${c.id}: muda o campo "recorte" (${hoje.recorte} -> ${r.agora.recorte})`);
  mudam.push(`${c.id}: inteiro ${hoje.inteiro} -> ${r.agora.inteiro}`);
  c.artefato_do_recorte = { ...hoje, inteiro: r.agora.inteiro };
}

// Out of artefato_do_recorte, everything is the HEAD's.
const sem = f => JSON.stringify(f.chamadas.map(({ artefato_do_recorte, ...resto }) => resto)) + JSON.stringify({ ...f, chamadas: null });
if (sem(fx) !== sem(JSON.parse(head))) fail.push('mudou algo fora de artefato_do_recorte');

const want = { saem: ['PL-152', 'PL-155', 'PL-156', 'PL-159', 'PL-171'], entram: [], mudam: ['PL-186: inteiro ambigua -> correta'] };
for (const [k, v] of Object.entries(want)) if (!eq({ saem, entram, mudam }[k], v)) fail.push(`${k}: ${({ saem, entram, mudam })[k].join(', ') || 'nenhuma'}; esperava ${v.join(', ') || 'nenhuma'}`);
const total = fx.chamadas.filter(c => c.artefato_do_recorte).length;
if (total !== 21 || ficam.length !== 20) fail.push(`marcas: ${total} (ficam ${ficam.length} sem mudar); esperava 21 (20 sem mudar)`);

console.log(JSON.stringify({ saem, entram, mudam, ficam_sem_mudar: ficam.length, marcas: total, falhas: fail }, null, 1));
console.log('PL-186', JSON.stringify(fx.chamadas.find(c => c.id === 'PL-186').artefato_do_recorte));
if (fail.length) { console.error(`NÃO gravei: ${fail.length} falha(s)`); process.exit(1); }
const out = JSON.stringify(fx, null, 2) + '\n';
if (flag === '--gravar') { fs.writeFileSync(FIX, out); console.log('gravado', sha(Buffer.from(out))); }
else console.log('só conferido; gravaria', sha(Buffer.from(out)), '; para gravar, --gravar');
