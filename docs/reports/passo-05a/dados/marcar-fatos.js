// Step 5a, D7 (RD-65): marks the facts of a project's acervo as approved by an agent. Append only: one line
// per fact at the end of facts.jsonl, the form of `revoked` (studio/src/facts.rs); no line is rewritten.
//
//   node docs/reports/passo-05a/dados/marcar-fatos.js --studio <.studio> --carimbo 2026-12-03T12:00:00Z
//        --ids F1,F2,... [--projeto healthchecks] [--original]
//
// --carimbo (UTC, ISO, to the second, with Z) is the `marked` of every line and the name of the record: with
// the same .studio, ids and stamp, the bytes after are always the same, and so is their hash. No local time.
// --ids is required and is the list marked, every id once. It refuses, and writes nothing, when:
//   - the stamp is missing or not of that form; --ids is missing, empty or repeats an id;
//   - an id is not a promoted fact of the acervo, or is revoked;
//   - some of the ids are marked and some are not (a run cut halfway is for a person to look at);
//   - the .studio is the repository's own and --original is not given (the original is migrated only at the
//     close of the step, after the user's "validado").
// When none is marked it appends exactly one line per id and checks it: the bytes before are a prefix of the
// bytes after, and the lines after them are the ids asked, in order, with that stamp; a different number is a
// failure. When all are already marked it appends nothing (idempotent) and says so.
// The record goes to <.studio>/migracoes/<stamp>-marcas.json (another name if that one exists): the hashes of
// facts.jsonl and of each project of the .studio (the gate's aggregate hash), before and after, and the ids.
'use strict';
const fs = require('fs'), path = require('path'), crypto = require('crypto');
const L = require(path.join(__dirname, '../../../../tools/precisao/lib.js'));

const refuse = (code, why) => { console.error(`RECUSADO, nada foi escrito: ${why}`); process.exit(code); };
const opt = L.parseArgs(process.argv.slice(2));
if (!opt.studio) refuse(2, 'uso: --studio <.studio> --carimbo <AAAA-MM-DDTHH:MM:SSZ> --ids F1,F2,... [--projeto healthchecks] [--original]');
const stamp = typeof opt.carimbo === 'string' ? opt.carimbo : '';
if (!/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/.test(stamp) || new Date(stamp).toISOString() !== stamp.replace('Z', '.000Z')) {
  refuse(2, `--carimbo tem de ser UTC, AAAA-MM-DDTHH:MM:SSZ (veio ${JSON.stringify(opt.carimbo ?? null)})`);
}
const ids = typeof opt.ids === 'string' ? opt.ids.split(',').map(s => s.trim()).filter(Boolean) : [];
if (!ids.length) refuse(2, '--ids é obrigatório (F1,F2,...)');
const repeated = ids.filter((id, i) => ids.indexOf(id) !== i);
if (repeated.length) refuse(1, `id repetido em --ids: ${[...new Set(repeated)].join(', ')}`);

const studio = path.resolve(opt.studio);
const key = typeof opt.projeto === 'string' ? opt.projeto : 'healthchecks';
const sha = b => crypto.createHash('sha256').update(b).digest('hex');
const same = (a, b) => path.resolve(a).toLowerCase() === path.resolve(b).toLowerCase();
if (same(studio, path.join(L.REPO, '.studio')) && !opt.original) refuse(2, 'esta é a .studio do repositório; só com --original, no fechamento do passo.');
const factsPath = path.join(studio, 'projects', key, 'facts.jsonl');
if (!fs.existsSync(factsPath)) refuse(2, `não existe ${factsPath}`);

const projects = () => Object.fromEntries(fs.readdirSync(path.join(studio, 'projects'), { withFileTypes: true })
  .filter(e => e.isDirectory()).map(e => [e.name, L.hashProject(studio, e.name)]));
const parse = b => b.toString('utf8').split('\n').filter(l => l.trim()).map(l => JSON.parse(l));

const bytes = fs.readFileSync(factsPath);
const log = parse(bytes);
const promoted = new Set(log.filter(e => e.event === 'promoted').map(e => e.id));
const revoked = new Set(log.filter(e => e.event === 'revoked').map(e => e.id));
const marked = new Set(log.filter(e => e.event === 'approved_by_agent').map(e => e.id));

const unknown = ids.filter(id => !promoted.has(id)), gone = ids.filter(id => revoked.has(id));
if (unknown.length || gone.length) {
  refuse(1, [unknown.length && `não promovidos: ${unknown.join(', ')}`, gone.length && `revogados: ${gone.join(', ')}`].filter(Boolean).join('; '));
}
const already = ids.filter(id => marked.has(id));
if (already.length && already.length !== ids.length) refuse(1, `marcados em parte (${already.length} de ${ids.length}: ${already.join(', ')}); olhe antes de seguir`);

const record = {
  carimbo: stamp, studio, projeto: key, base: 'RD-65', ids_pedidos: ids,
  antes: { facts_jsonl: { linhas: log.length, sha256: sha(bytes) }, projetos: projects() },
  marcados: [], ja_marcados: already,
};
if (!already.length) {
  const lines = ids.map(id => JSON.stringify({ format_version: 1, event: 'approved_by_agent', id, basis: 'RD-65', marked: stamp }) + '\n').join('');
  const sep = bytes.length && bytes[bytes.length - 1] !== 0x0a ? '\n' : '';
  fs.appendFileSync(factsPath, sep + lines);
  const after = fs.readFileSync(factsPath);
  // Append only, and exactly the lines asked.
  if (!after.subarray(0, bytes.length).equals(bytes)) throw new Error('FALHA: as linhas de antes mudaram');
  const added = parse(after.subarray(bytes.length));
  const asked = added.length === ids.length && added.every((e, i) => e.event === 'approved_by_agent' && e.id === ids[i] && e.marked === stamp);
  if (!asked) throw new Error(`FALHA: acrescentou ${added.length} linha(s), pedidas ${ids.length}; o facts.jsonl precisa ser restaurado do backup`);
  record.marcados = added.map(e => e.id);
}
const after = fs.readFileSync(factsPath);
record.depois = { facts_jsonl: { linhas: parse(after).length, sha256: sha(after) }, projetos: projects() };

const dir = path.join(studio, 'migracoes');
fs.mkdirSync(dir, { recursive: true });
const base = `${stamp.replace(/:/g, '-')}-marcas`;
let out = path.join(dir, `${base}.json`);
for (let n = 2; fs.existsSync(out); n++) out = path.join(dir, `${base}-${n}.json`);
fs.writeFileSync(out, JSON.stringify(record, null, 2) + '\n');
console.log(`marcados ${record.marcados.length}, já marcados ${record.ja_marcados.length}, pedidos ${ids.length}`);
console.log(`facts.jsonl ${record.antes.facts_jsonl.sha256} -> ${record.depois.facts_jsonl.sha256} (${record.depois.facts_jsonl.linhas} linhas)`);
for (const [k, v] of Object.entries(record.depois.projetos)) console.log(`${k} ${record.antes.projetos[k].sha256} -> ${v.sha256} (${v.files} arquivos)`);
console.log(`registro: ${out}`);
