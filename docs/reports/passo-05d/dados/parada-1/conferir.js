// Mostra, para cada linha da conferência, a linha da chamada e a do import, lidas do fonte.
const fs = require('fs');
const HC = 'C:/Users/beatl/Documents/Projetos/pilotos/healthchecks', RT = 'C:/Users/beatl/Documents/Projetos/renderer';
const L = (root, f, n) => (fs.readFileSync(`${root}/${f}`, 'utf8').split(/\r?\n/)[n - 1] ?? '<sem linha>').trim();
const imp = [
  ['S1', 'hc/accounts/management/commands/sendflappingnotices.py', 27, 9], ['S2', 'hc/front/views.py', 480, 25],
  ['S3', 'hc/front/urls.py', 28, 3], ['S4', 'hc/api/views.py', 64, 35], ['S5', 'hc/integrations/slack/tests/test_notify.py', 265, 5],
  ['S6', 'hc/front/tests/test_pause.py', 71, 5], ['S7', 'hc/accounts/views.py', 620, 29], ['S8', 'hc/front/urls.py', 16, 3],
  ['S9', 'hc/api/migrations/0042_auto_20181029_1522.py', 10, 3], ['S10', 'hc/integrations/telegram/tests/test_notify.py', 113, 3],
  ['S11', 'hc/accounts/migrations/0003_profile_token.py', 10, 3], ['S12', 'hc/api/migrations/0117_fill_badge_key.py', 22, 6],
  ['S13', 'hc/accounts/models.py', 499, 15], ['S14', 'hc/api/management/commands/sendreports.py', 23, 4],
];
for (const [id, f, c, i] of imp) {
  let il = L(HC, f, i);
  if (il.endsWith('(')) { const ls = fs.readFileSync(`${HC}/${f}`, 'utf8').split(/\r?\n/); let j = i; while (!ls[j - 1].includes(')')) j++; il = ls.slice(i - 1, j).map(s => s.trim()).join(' '); }
  console.log(`${id} | ${f}:${c} | ${L(HC, f, c)}\n     import :${i} | ${il}`);
}
const bi = [['S15', 'hc/api/models.py', 1200, 'int'], ['S16', 'hc/accounts/tests/test_senddeletionscheduled.py', 28, 'super'], ['S17', 'hc/front/templatetags/hc_extras.py', 133, 'int'],
  ['S18', 'hc/integrations/email/tests/test_edit.py', 67, 'len'], ['S19', 'hc/integrations/pushbullet/tests/test_add_complete.py', 94, 'str'], ['S20', 'hc/api/tests/test_ping.py', 73, 'bytes']];
for (const [id, f, c, n] of bi) {
  const re = new RegExp(`^\\s*(def|class)\\s+${n}\\b|^\\s*${n}\\s*(:[^=]*)?=[^=]|\\bimport\\b.*\\b${n}\\b|\\bas\\s+${n}\\b|\\bglobal\\b.*\\b${n}\\b|^\\s*from\\s.*\\*`);
  const hits = fs.readFileSync(`${HC}/${f}`, 'utf8').split(/\r?\n/).map((l, k) => [k + 1, l]).filter(([, l]) => re.test(l));
  console.log(`${id} | ${f}:${c} | ${L(HC, f, c)}\n     def/atribuição/import/as/global/import * de "${n}" no arquivo: ${hits.length}${hits.map(([k, l]) => ` [${k}: ${l.trim()}]`).join('')}`);
}
const ru = [['R2', 'src/bin/cena_video.rs', 175, 9], ['R3', 'src/bin/librarian_measure.rs', 73, 8], ['R5', 'src/bin/librarian_measure_mesh.rs', 87, 9],
  ['R6', 'src/cone.rs', 87, 1], ['R7', 'src/cube.rs', 38, 1], ['R8', 'src/cylinder.rs', 80, 1], ['R10', 'src/obj.rs', 115, 1], ['R11', 'src/obj.rs', 159, 1]];
for (const [id, f, c, i] of ru) console.log(`${id} | ${f}:${c} | ${L(RT, f, c)}\n     use :${i} | ${L(RT, f, i)}`);
const pr = [['R1', 'src/bin/cena_video.rs', 91], ['R4', 'src/bin/librarian_measure_mesh.rs', 62], ['R9', 'src/intersection.rs', 122], ['R12', 'src/scene.rs', 14], ['R13', 'src/scene.rs', 17],
  ['R14', 'src/scene.rs', 19], ['R15', 'src/scene.rs', 35], ['R16', 'src/scene.rs', 37], ['R17', 'src/scene.rs', 51], ['R18', 'src/scene.rs', 68], ['R19', 'src/scene.rs', 71],
  ['R20', 'src/scene.rs', 73], ['R21', 'src/scene.rs', 130], ['R22', 'src/scene.rs', 133], ['R23', 'src/scene.rs', 141], ['R24', 'src/triangle.rs', 33]];
for (const [id, f, c] of pr) { const uses = fs.readFileSync(`${RT}/${f}`, 'utf8').split(/\r?\n/).map((l, k) => [k + 1, l]).filter(([, l]) => /^\s*use\s.*\b(Ok|Some|Err)\b/.test(l)); console.log(`${id} | ${f}:${c} | ${L(RT, f, c)}  | use de Ok/Some/Err no arquivo: ${uses.length}`); }
