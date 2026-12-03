// Step 5a, D7: the cases of marcar-fatos.js, on a .studio made here, in a temporary folder.
//   1. refused, with facts.jsonl unchanged and no record: an id that is not a promoted fact, a revoked one, an
//      id repeated in --ids, no --ids, no or a bad --carimbo (local time, no Z), and a list marked in part;
//   2. the same marks twice with the same stamp: the first run appends one line per id, in order, with the
//      stamp; the second appends nothing; and the bytes after are the same in two fresh copies (the hash can
//      be told before the run).
//   node docs/reports/passo-05a/dados/testar-marcar-fatos.js
'use strict';
const fs = require('fs'), os = require('os'), path = require('path'), assert = require('assert'), crypto = require('crypto');
const { spawnSync } = require('child_process');

const script = path.join(__dirname, 'marcar-fatos.js');
const STAMP = '2026-12-03T12:00:00Z';
const promoted = id => JSON.stringify({ format_version: 1, event: 'promoted', id, claim: 'c' });
const initial = [promoted('F1'), promoted('F2'), JSON.stringify({ format_version: 1, event: 'revoked', id: 'F2' }), promoted('F3')].join('\n') + '\n';
const made = [];
function fresh() {
  const studio = fs.mkdtempSync(path.join(os.tmpdir(), 'marcar-fatos-'));
  made.push(studio);
  const facts = path.join(studio, 'projects', 'healthchecks', 'facts.jsonl');
  fs.mkdirSync(path.dirname(facts), { recursive: true });
  fs.writeFileSync(facts, initial);
  const run = (...args) => spawnSync(process.execPath, [script, '--studio', studio, ...args], { encoding: 'utf8' });
  const records = () => fs.existsSync(path.join(studio, 'migracoes')) ? fs.readdirSync(path.join(studio, 'migracoes')).length : 0;
  return { studio, facts, run, records };
}
const sha = f => crypto.createHash('sha256').update(fs.readFileSync(f)).digest('hex');

try {
  // 1. Refusals: nothing written, no record.
  const a = fresh();
  const refusals = [
    ['--carimbo', STAMP, '--ids', 'F1,F9'],          // not promoted
    ['--carimbo', STAMP, '--ids', 'F2'],             // revoked
    ['--carimbo', STAMP, '--ids', 'F1,F3,F1'],       // repeated
    ['--carimbo', STAMP],                            // no --ids
    ['--ids', 'F1'],                                 // no stamp
    ['--carimbo', '2026-12-03T12:00:00', '--ids', 'F1'],        // no Z
    ['--carimbo', '2026-12-03T09:00:00-03:00', '--ids', 'F1'],  // local time
    ['--carimbo', '2026-02-30T12:00:00Z', '--ids', 'F1'],       // not a date
  ];
  for (const args of refusals) {
    const r = a.run(...args);
    assert.notStrictEqual(r.status, 0, `aceitou ${args.join(' ')}`);
    assert.match(r.stderr, /RECUSADO/);
    assert.strictEqual(fs.readFileSync(a.facts, 'utf8'), initial, `mudou com ${args.join(' ')}`);
    assert.strictEqual(a.records(), 0);
  }
  // 2. Twice with the same stamp: one line per id, then nothing.
  const first = a.run('--carimbo', STAMP, '--ids', 'F3,F1');
  assert.strictEqual(first.status, 0, first.stderr);
  const lines = fs.readFileSync(a.facts, 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l));
  assert.deepStrictEqual(lines.slice(4), [
    { format_version: 1, event: 'approved_by_agent', id: 'F3', basis: 'RD-65', marked: STAMP },
    { format_version: 1, event: 'approved_by_agent', id: 'F1', basis: 'RD-65', marked: STAMP },
  ]);
  assert.ok(fs.readFileSync(a.facts, 'utf8').startsWith(initial), 'as linhas de antes mudaram');
  const once = fs.readFileSync(a.facts);
  const second = a.run('--carimbo', STAMP, '--ids', 'F3,F1');
  assert.strictEqual(second.status, 0, second.stderr);
  assert.ok(fs.readFileSync(a.facts).equals(once), 'a segunda vez acrescentou');
  assert.match(second.stdout, /marcados 0, já marcados 2, pedidos 2/);
  assert.deepStrictEqual(fs.readdirSync(path.join(a.studio, 'migracoes')).sort(), ['2026-12-03T12-00-00Z-marcas-2.json', '2026-12-03T12-00-00Z-marcas.json']);
  // Marked in part: refused (F1 is marked, F9 does not matter: the list is checked as a whole first).
  const b = fresh();
  assert.strictEqual(b.run('--carimbo', STAMP, '--ids', 'F1').status, 0);
  const part = fs.readFileSync(b.facts);
  const partial = b.run('--carimbo', STAMP, '--ids', 'F1,F3');
  assert.strictEqual(partial.status, 1);
  assert.match(partial.stderr, /marcados em parte/);
  assert.ok(fs.readFileSync(b.facts).equals(part));
  // The same .studio, ids and stamp give the same bytes: the hash after is known before the run.
  const c = fresh();
  assert.strictEqual(c.run('--carimbo', STAMP, '--ids', 'F3,F1').status, 0);
  assert.strictEqual(sha(c.facts), sha(a.facts));
  console.log(`OK: ${refusals.length} recusas sem escrever, marca em parte recusada, marca repetida não acrescenta, mesmo carimbo dá os mesmos bytes`);
} finally {
  for (const d of made) fs.rmSync(d, { recursive: true, force: true });
}
