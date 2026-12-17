// Shared pieces of the precision gate: arguments, the studio on a copy of .studio, hashes and the
// call pool. Nothing here writes to the original .studio: the studio only ever sees a copy.
'use strict';
const fs = require('fs'), path = require('path'), os = require('os'), crypto = require('crypto'), net = require('net');
const { spawn, spawnSync, execFileSync } = require('child_process');

const REPO = path.resolve(__dirname, '../..');
const DEFAULTS = { hc: 'healthchecks/20261118-061046', rt: 'raytracer/20261118-020654', polar: 'polar-d2/20261210-054244' };

/** `--name value` pairs and bare `--flag`s. */
function parseArgs(argv) {
  const out = {};
  for (let i = 0; i < argv.length; i++) {
    if (!argv[i].startsWith('--')) throw new Error(`argumento inesperado: ${argv[i]}`);
    const name = argv[i].slice(2), next = argv[i + 1];
    if (next === undefined || next.startsWith('--')) out[name] = true; else { out[name] = next; i++; }
  }
  return out;
}

/** Aggregate sha256 of every file under .studio/projects/<key>, as the recorded command computes it:
 *  lines "hash  projects/<key>/..." sorted by bytes, one per file, then the sha256 of that list. */
function hashProject(studio, key) {
  const lines = [];
  const walk = (dir) => {
    for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, e.name);
      if (e.isDirectory()) walk(full);
      else if (e.isFile()) {
        const rel = path.relative(studio, full).split(path.sep).join('/');
        lines.push(`${crypto.createHash('sha256').update(fs.readFileSync(full)).digest('hex')}  ${rel}`);
      }
    }
  };
  walk(path.join(studio, 'projects', key));
  lines.sort((a, b) => Buffer.compare(Buffer.from(a.slice(66)), Buffer.from(b.slice(66))));
  return { files: lines.length, sha256: crypto.createHash('sha256').update(lines.map(l => l + '\n').join('')).digest('hex') };
}

function freePort() {
  return new Promise((resolve, reject) => {
    const s = net.createServer().listen(0, '127.0.0.1', () => { const { port } = s.address(); s.close(() => resolve(port)); }).on('error', reject);
  });
}

/** A studio over `root` (a folder holding `.studio`), on a free port. Returns { api, stop }. */
async function startStudio(bin, root) {
  const exe = path.join(bin, process.platform === 'win32' ? 'librarian_studio.exe' : 'librarian_studio');
  if (!fs.existsSync(exe)) throw new Error(`binário não encontrado: ${exe}`);
  const port = await freePort();
  const child = spawn(exe, ['--port', String(port)], { env: { ...process.env, LIBRARIAN_ROOT: root }, stdio: ['ignore', 'pipe', 'pipe'] });
  let log = '';
  child.stdout.on('data', d => { log += d; }); child.stderr.on('data', d => { log += d; });
  const base = `http://127.0.0.1:${port}`;
  const api = async (method, p, body) => {
    const r = await fetch(base + p, { method, headers: { 'content-type': 'application/json' }, body: body && JSON.stringify(body) });
    const text = await r.text();
    if (!r.ok) throw new Error(`${method} ${p}: ${r.status} ${text.slice(0, 300)}`);
    return JSON.parse(text);
  };
  // Ready when it accepts connections (/api/status also needs the Modelfiles, absent from the copy).
  const accepts = () => new Promise((resolve, reject) => { const c = net.connect(port, '127.0.0.1', () => { c.end(); resolve(); }).on('error', reject); });
  for (let i = 0; ; i++) {
    try { await accepts(); break; } catch (e) {
      if (child.exitCode !== null || i > 100) { child.kill(); throw new Error(`o studio não respondeu: ${log}`); }
      await new Promise(r => setTimeout(r, 100));
    }
  }
  return { api, port, stop: () => child.kill() };
}

/** A temporary root holding a copy of the named projects of `studio`. */
function copyStudio(studio, keys) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'librarian-precisao-'));
  for (const k of keys) fs.cpSync(path.join(studio, 'projects', k), path.join(root, '.studio', 'projects', k), { recursive: true });
  return root;
}

/** The graph of a run, read from the copy, with the indexes every measure uses. */
function loadGraph(root, key, run) {
  const g = JSON.parse(fs.readFileSync(path.join(root, '.studio', 'projects', key, 'runs', run, 'graph-v2.json'), 'utf8'));
  const declared = {}, parent = {};
  for (const e of g.edges) {
    if (e.kind === 'declares') declared[e.to] = e.evidence;
    else if (e.kind === 'contains') parent[e.to] = e.from;
  }
  const where = id => declared[id] ? `${declared[id].path}:${declared[id].start_line}` : '?';
  return { g, declared, parent, where };
}

/** Stable key of an occurrence: path and byte span, the same in any run of the same source. */
const occKey = ev => `${ev.path}@${ev.start_byte}-${ev.end_byte}`;

/** Step 3 (RD-57, RD-115): each distinct occKey of the fixtures must fall on exactly one call of the run's graph,
 *  with an identity (owner, callee text, order; profile v10), and distinct occKeys on distinct identities: a
 *  collision would be a hole in the rule of RD-50 before any review exists. An occKey repeated inside a fixture
 *  (the same call drawn twice) is one identity, listed as information. Only entries of the graph's own files count.
 *  `fixtures`: [[name, entries]]. */
function occKeyIdentities(G, fixtures) {
  const paths = new Set(Object.values(G.g.nodes).filter(n => n.category === 'source').map(n => n.label));
  const calls = new Map();
  for (const e of G.g.edges) {
    if (e.kind !== 'observes' || !/call_observed$/.test(G.g.nodes[e.to].kind)) continue;
    const k = occKey(e.evidence);
    (calls.get(k) ?? calls.set(k, []).get(k)).push(G.g.nodes[e.to]);
  }
  const out = { fixtures: {}, colisoes: 0, sem_identidade: 0, fora: 0 };
  for (const [name, entries] of fixtures) {
    const mine = entries.filter(c => c.ocorrencia && paths.has(c.ocorrencia.split('@')[0]));
    const keys = [...new Set(mine.map(c => c.ocorrencia))];
    const r = { entradas: mine.length, occkeys: keys.length, fora: [], sem_identidade: [], colisoes: [], repetidas_na_fixture: [] };
    const byIdentity = new Map();
    for (const k of keys) {
      const ids = mine.filter(c => c.ocorrencia === k).map(c => c.id);
      if (ids.length > 1) r.repetidas_na_fixture.push(`${k} (${ids.join(', ')})`);
      const found = calls.get(k) ?? [];
      if (found.length !== 1) { r.fora.push(`${ids.join(', ')} ${k}: ${found.length} chamadas`); continue; }
      const o = found[0].occurrence;
      if (!o) { r.sem_identidade.push(`${ids.join(', ')} ${k}`); continue; }
      const id = JSON.stringify([o.owner, o.callee_text, o.order]);
      (byIdentity.get(id) ?? byIdentity.set(id, []).get(id)).push(k);
    }
    for (const [id, ks] of byIdentity) if (ks.length > 1) r.colisoes.push(`${ks.join(' e ')} → ${id}`);
    out.fixtures[name] = r;
    out.colisoes += r.colisoes.length; out.sem_identidade += r.sem_identidade.length; out.fora += r.fora.length;
  }
  return out;
}

/** Part C's pool: object.method() calls of functions and methods outside tests, without self.m(). */
function pool(G) {
  const out = [];
  for (const e of G.g.edges) {
    if (e.kind !== 'observes') continue;
    const o = G.g.nodes[e.to], owner = G.g.nodes[e.from];
    if (o.kind !== 'method_call_observed' || !/function|method/.test(owner.kind)) continue;
    if (/(^|\/)tests?\/|test_|_test\.|\/benches\//.test(e.evidence.path) || owner.label.includes('test')) continue;
    if (!/^[A-Za-z_][\w.]*\.\w+\(/.test(o.label) || /^self\.\w+\(/.test(o.label)) continue;
    out.push({ edge: e, occ: o, owner, key: occKey(e.evidence) });
  }
  return out;
}

/** Since step 2 (RD-96) `/api/calls` gives `unresolved[].reason` as catalog ids; the gate reads them by the
 *  names it always used, so everything after this point, the baseline included, is unchanged. */
const REASON = { NO_CANDIDATE_IN_PROJECT: 'no_candidate_in_project', ABOVE_CANDIDATE_LIMIT: 'above_candidate_limit', NODE_LIMIT: 'node_limit' };
const reasonOf = reason => REASON[reason] ?? reason;
/** `/api/calls` as the gate reads it: the reasons by their old names. */
function readCalls(c) {
  for (const u of c.unresolved ?? []) u.reason = reasonOf(u.reason);
  return c;
}

/** What "what does it call?" answers for each occurrence, asking once per owner. */
async function answers(api, key, run, G, owners) {
  const out = new Map();
  for (const [owner, occs] of owners) {
    const c = readCalls(await api('POST', '/api/calls', { key, run, node: owner, depth: 1, chosen: {} }));
    for (const id of occs) {
      // Step 4 (RD-62, RD-125): a call the rule knows goes out of the project; a full link, with no target.
      const o = (c.out_of_project ?? []).find(x => x.occurrence === id);
      if (o) { out.set(id, { resolution: 'out_of_project', certainty: o.certainty, out_of_project: true, basis: o.basis, candidates: o.ruled_out.length, targets: [], relation: null }); continue; }
      const u = c.unresolved.find(x => x.occurrence === id && x.reason !== 'node_limit');
      const ls = c.links.filter(x => x.occurrence === id);
      const cut = c.unresolved.filter(x => x.occurrence === id && x.reason === 'node_limit');
      const targets = [...ls, ...cut].map(l => ({ label: G.g.nodes[l.to].label, kind: G.g.nodes[l.to].kind, at: G.where(l.to) }));
      // `relation` (step 2.3a, DEC-39): `instantiates` or `calls`; absent before, read as `calls`.
      out.set(id, u ? { resolution: u.reason, candidates: u.candidates, targets: [], relation: null }
        : { resolution: (ls[0] ?? cut[0]).resolution, candidates: (ls[0] ?? cut[0]).candidates, targets, node_limit: cut.length > 0, relation: ls[0]?.relation ?? 'calls',
          // Step 4 (RD-121, RD-122): the certainty and the reason, absent before (the gate then deduces them).
          certainty: ls[0]?.certainty ?? cut[0]?.certainty, reason: ls[0]?.reason ?? cut[0]?.link_reason });
    }
  }
  return out;
}

/** Runs `fn` with a studio over a fresh copy; checks the original did not change. */
async function withStudio({ studio, bin, keys }, fn) {
  const before = Object.fromEntries(keys.map(k => [k, hashProject(studio, k)]));
  const root = copyStudio(studio, keys);
  const s = await startStudio(bin, root);
  try {
    return await fn({ ...s, root, before });
  } finally {
    s.stop();
    const after = Object.fromEntries(keys.map(k => [k, hashProject(studio, k)]));
    for (const k of keys) if (after[k].sha256 !== before[k].sha256) throw new Error(`o .studio original mudou: ${k}`);
    try { fs.rmSync(root, { recursive: true, force: true }); } catch { /* the studio may still hold a file on Windows */ }
  }
}

/** The binaries a measure runs: built first when `bin` is this repository's target/release (so a
 *  stale `librarian_studio` is never measured: `cargo test` rebuilds only the ingest binary), and
 *  the SHA-256 of each, for the report. Another folder (an older binary kept for a proof) is used
 *  as it is, never built. */
function prepareBinaries(bin) {
  const dir = path.resolve(bin);
  const own = dir === path.resolve(REPO, 'target', 'release');
  if (own) {
    process.stderr.write('compilando librarian_studio e librarian_ingest (cargo build --release --locked)...\n');
    execFileSync('cargo', ['build', '--release', '--locked', '-p', 'librarian-studio', '-p', 'librarian-ingest'], { cwd: REPO, stdio: ['ignore', 'ignore', 'inherit'] });
  }
  const exe = n => path.join(dir, process.platform === 'win32' ? n + '.exe' : n);
  const sha = f => crypto.createHash('sha256').update(fs.readFileSync(f)).digest('hex');
  const studio = fs.readFileSync(exe('librarian_studio'));
  const identity = studio.toString('latin1').match(/recorded:[0-9a-f]{40,64}:(true|false)/)?.[0] ?? 'unknown';
  return {
    pasta: dir, compilado: own,
    // The lock (step 2.4, Q1): what was compiled, not the binary. The binary's hash changes with each
    // link on Windows (timestamp and .pdb GUID) and with each commit (the identity it carries).
    fontes: own ? sourceHash() : null,
    identidade: identity,
    librarian_studio: sha(exe('librarian_studio')), librarian_ingest: sha(exe('librarian_ingest')),
  };
}

/** The SHA-256 of the compiled sources, read from the folder: every file under crates/, Cargo.toml
 *  and Cargo.lock that Git tracks or does not ignore, except the Markdown documents (SEARCH.md, the
 *  READMEs: not compiled), plus every file a `.rs` of crates/ embeds (`include_str!`,
 *  `include_bytes!`) that is a Markdown document or lies outside crates/ (a test's fixture under
 *  experiments/), each with its line ends normalized (CRLF to LF, so that it does not depend on the
 *  checkout), as lines "sha256  path" sorted by path. It is the same before and after a commit,
 *  and in any checkout, and changes only when what is compiled changes. */
function sourceHash(root = REPO) {
  const list = execFileSync('git', ['-C', root, 'ls-files', '-co', '--exclude-standard', '-z', '--', 'crates', 'Cargo.toml', 'Cargo.lock'], { encoding: 'utf8' });
  const all = list.split('\0').filter(Boolean);
  const files = new Set(all.filter(f => !f.endsWith('.md')));
  for (const rel of all.filter(f => f.endsWith('.rs'))) {
    const full = path.join(root, rel);
    if (!fs.existsSync(full)) continue;
    for (const m of fs.readFileSync(full, 'utf8').matchAll(/include_(?:str|bytes)!\(\s*"([^"]+)"\s*\)/g)) {
      const embedded = path.relative(root, path.resolve(path.dirname(full), m[1])).split(path.sep).join('/');
      if ((embedded.endsWith('.md') || !embedded.startsWith('crates/')) && fs.existsSync(path.join(root, embedded))) files.add(embedded);
    }
  }
  const lines = [];
  for (const rel of [...files].sort()) {
    const full = path.join(root, rel);
    if (!fs.existsSync(full)) continue; // tracked but deleted in the folder: not compiled
    const text = fs.readFileSync(full, 'latin1').replace(/\r\n/g, '\n');
    lines.push(`${crypto.createHash('sha256').update(text, 'latin1').digest('hex')}  ${rel}`);
  }
  return { arquivos: lines.length, sha256: crypto.createHash('sha256').update(lines.map(l => l + '\n').join('')).digest('hex') };
}

/** One line for a report: where the binaries are, whether they were just built, the hash of the
 *  sources they were built from (the lock), the identity the studio carries and, as a record only,
 *  the binaries' hashes. */
const binaryLine = b => [
  `${b.pasta} (${b.compilado ? 'compilado agora' : 'usado como estava, sem compilar'})`,
  b.fontes ? `fontes ${b.fontes.sha256} (${b.fontes.arquivos} arquivos: crates/ sem os .md, Cargo.toml, Cargo.lock e o que um .rs embute de fora de crates/)` : 'fontes desconhecidas (binário de outra pasta)',
  b.identidade ? `identidade ${b.identidade}` : null,
  `sha256 librarian_studio ${b.librarian_studio}, librarian_ingest ${b.librarian_ingest} (só registro: muda a cada link)`,
].filter(Boolean).join('; ');

/** The diagnostics of an edition, by code and path. */
function diagnosticsOf(edition) {
  const list = JSON.parse(fs.readFileSync(path.join(edition, 'diagnostics.json'), 'utf8'));
  if (!list.length) return [];
  const paths = new Map(fs.readFileSync(path.join(edition, 'sources.jsonl'), 'utf8').split('\n').filter(Boolean).map(l => JSON.parse(l)).map(s => [s.id, s.path]));
  return list.map(d => ({ code: d.code, path: (paths.get(d.source_id) ?? `?${d.source_id}`).replace(/\\/g, '/') }));
}

/** What an edition's diagnostics have beyond the known ones, and what they lack. */
function againstKnown(found, known) {
  const name = d => `${d.code} ${d.path}`, a = found.map(name), b = known.map(name);
  return { a_mais: a.filter((x, i) => !b.includes(x) || a.indexOf(x) !== i), a_menos: b.filter(x => !a.includes(x)) };
}

/** The diagnostics of the run just generated against the known ones (RD-236): null when they are exactly those. The edition
 *  kept in the .studio never changes, so a file the code under test stops reading shows only here. */
function newRunDiagnostics(root, key, run, known = []) {
  const d = againstKnown(diagnosticsOf(path.join(root, '.studio', 'projects', key, 'runs', run, 'edition')), known);
  return d.a_mais.length || d.a_menos.length ? d : null;
}

/** `verify-graph` of a run kept in the .studio. Exit code 2 means "matches, with diagnostics" (cli.rs): it passes only
 *  for a project with known diagnostics, and only when they are exactly those (step 5f, RD-236); then 0 does not pass
 *  either (one is missing). Without known ones, only 0 passes. */
function verifyGraph(exe, dir, known = []) {
  const r = spawnSync(exe, ['verify-graph', path.join(dir, 'edition'), path.join(dir, 'graph-v2.json')], { encoding: 'utf8' });
  const said = ((r.stdout ?? '') + (r.stderr ?? '')).trim() || String(r.error ?? ''), matches = said === 'Graph matches verified snapshots';
  if (!matches || ![0, 2].includes(r.status)) return { ok: false, detalhe: `verify-graph: código ${r.status}; ${said}` };
  const found = diagnosticsOf(path.join(dir, 'edition')), d = againstKnown(found, known);
  const wrong = [...d.a_mais.map(x => `a mais: ${x}`), ...d.a_menos.map(x => `a menos: ${x}`)];
  if (wrong.length) return { ok: false, detalhe: `verify-graph: o grafo confere, código ${r.status}; diagnósticos fora da lista conhecida (RD-236): ${wrong.join('; ')}` };
  if (r.status !== (known.length ? 2 : 0)) return { ok: false, detalhe: `verify-graph: o grafo confere, mas com o código ${r.status}` };
  return { ok: true, detalhe: '', diagnosticos: found.map(x => `${x.code} ${x.path}`) };
}

/** Step 5f2 (RD-241): the project's files, as Git tracks them at the run's root. The graph's list is not enough: in a cut,
 *  a body of the project can be in a folder the run did not read. */
function projectFiles(root) {
  return new Set(execFileSync('git', ['-C', root, 'ls-files', '-z'], { encoding: 'utf8', maxBuffer: 1 << 28 }).split('\0').filter(Boolean));
}

function gitHead(dir) {
  try { return execFileSync('git', ['-C', dir, 'rev-parse', 'HEAD'], { encoding: 'utf8' }).trim(); } catch { return null; }
}

/** Where playwright-core is, for the screen batteries only (the gate never calls this): LIBRARIAN_TESTE_PLAYWRIGHT if
 *  set, otherwise the copy installed in this folder (`npm ci --prefix tools/precisao`, package-lock.json). Lazy:
 *  nothing here requires it, so the gate does not depend on it. */
function playwright() {
  if (process.env.LIBRARIAN_TESTE_PLAYWRIGHT) return process.env.LIBRARIAN_TESTE_PLAYWRIGHT;
  try { return require.resolve('playwright-core', { paths: [__dirname] }); } catch {
    throw new Error('playwright-core não encontrado: rode `npm ci --prefix tools/precisao` ou aponte LIBRARIAN_TESTE_PLAYWRIGHT');
  }
}

module.exports = { REPO, DEFAULTS, parseArgs, hashProject, startStudio, copyStudio, loadGraph, occKey, occKeyIdentities, pool, answers, readCalls, reasonOf, withStudio, diagnosticsOf, againstKnown, newRunDiagnostics, verifyGraph, gitHead, projectFiles, prepareBinaries, sourceHash, binaryLine, playwright };
