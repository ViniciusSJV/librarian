// The gabarito of step 2.4e with one command (step 0, spec-00 item 2; MAP-O35 to O40): runs, in the order of the
// report 04 (J1), the Librarian side, the Python rulers, the Rust rulers, the comparison and the tables, into a NEW
// output folder, and records the versions of every tool, the commands (with cwd and env) and the SHA-256 of each output.
// Measure only: the projects are checked at their commits and never written (the rulers run on copies), the
// original .studio is only read (librarian.js works on a copy), and nothing is installed.
//
//   node tools/precisao/gabarito/gabarito.js --saida <new dir> --venv <virtualenv>
//     [--trabalho <dir>]            copies and cargo targets (default: <saida>-trabalho; outside the repository)
//     [--studio .studio] [--hc <Healthchecks>] [--rt <ray tracer>]   (default: .studio, ../pilotos/healthchecks, ../renderer)
//     [--fontes <sha256>]           refuse if the compiled Librarian sources are not these (librarian.js)
//     [--etapas a,b,...]            subset of: librarian, execucao-hc, tipos-hc, execucao-rt, indice-rt, medir, tabelas
//     [--de <dir>]                  copy the kept ruler outputs of <dir> into <saida> first (with --etapas medir,tabelas)
//
// Writes into <saida>: the outputs medir.js reads, medicao.json, medicao-distintos.json, tabelas.md, versoes.json, pip-freeze.txt,
// comandos.json (each step: command, cwd, env, seconds, exit code), hashes.txt and logs/<step>.log.
'use strict';
const fs = require('fs'), path = require('path'), crypto = require('crypto');
const { spawnSync, execFileSync } = require('child_process');
const L = require('../lib');
const { check: checkFailures } = require('./falhas_hc');

const STEPS = ['librarian', 'execucao-hc', 'tipos-hc', 'execucao-rt', 'indice-rt', 'medir', 'tabelas'];
const COMMITS = { hc: '6c05a7a', rt: 'e38254b' }; // the commits of the reference runs (README.md, MAP-O38)
const HERE = __dirname;
const exe = n => process.platform === 'win32' ? n + '.exe' : n;

const opt = L.parseArgs(process.argv.slice(2));
if (!opt.saida) throw new Error('uso: --saida <pasta nova> --venv <virtualenv> [--trabalho <pasta>] [--etapas ...]');
const OUT = path.resolve(opt.saida);
const WORK = path.resolve(opt.trabalho ?? OUT + '-trabalho');
const STUDIO = path.resolve(opt.studio ?? path.join(L.REPO, '.studio'));
const ORIG = {
  hc: path.resolve(opt.hc ?? path.join(L.REPO, '..', 'pilotos', 'healthchecks')),
  rt: path.resolve(opt.rt ?? path.join(L.REPO, '..', 'renderer')),
};
const steps = opt.etapas ? String(opt.etapas).split(',') : STEPS;
for (const s of steps) if (!STEPS.includes(s)) throw new Error(`etapa desconhecida: ${s}`);
const needsPy = steps.some(s => s.endsWith('-hc'));
const PY = opt.venv ? path.join(path.resolve(opt.venv), process.platform === 'win32' ? 'Scripts/python.exe' : 'bin/python') : null;
if (needsPy && !(PY && fs.existsSync(PY))) throw new Error('as etapas do Python pedem --venv <virtualenv> com o interpretador');
for (const d of [OUT, WORK]) {
  if (path.relative(L.REPO, d).split(path.sep)[0] !== '..') throw new Error(`fora do repositório, por favor: ${d}`);
  if (fs.existsSync(d) && fs.readdirSync(d).length) throw new Error(`a pasta precisa ser nova ou vazia: ${d}`);
}
fs.mkdirSync(path.join(OUT, 'logs'), { recursive: true });
fs.mkdirSync(WORK, { recursive: true });
// --de <dir>: start from the ruler outputs kept in <dir> (copied, never read in place), e.g. `--de <old saida>
// --etapas medir,tabelas` redoes only the comparison (report 04, J5).
const INPUTS = ['librarian-hc.json', 'librarian-rt.json', 'execucao-hc.jsonl', 'tipos-hc.jsonl', 'execucao-rt.jsonl', 'renderer.scip'];
if (opt.de) for (const f of INPUTS) if (fs.existsSync(path.join(opt.de, f))) fs.copyFileSync(path.join(opt.de, f), path.join(OUT, f));

const sha = f => crypto.createHash('sha256').update(fs.readFileSync(f)).digest('hex');
const tryOut = (cmd, args, o = {}) => { try { return execFileSync(cmd, args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'], ...o }).trim(); } catch (e) { return `erro: ${e.message.split('\n')[0]}`; } };
const comandos = [];

/** Runs one command with its output in logs/<log>.log; records it in comandos.json; throws on a non-zero exit. */
function run(log, cmd, args, { cwd, env = {}, aceita = null } = {}) {
  const fd = fs.openSync(path.join(OUT, 'logs', log + '.log'), 'a');
  const t0 = Date.now();
  process.stderr.write(`[${new Date().toISOString()}] ${log}: ${cmd} ${args.join(' ')}\n`);
  const r = spawnSync(cmd, args, { cwd, env: { ...process.env, ...env }, stdio: ['ignore', fd, fd], windowsHide: true });
  fs.closeSync(fd);
  const rec = { etapa: log, comando: [cmd, ...args], cwd: cwd ?? process.cwd(), env, segundos: (Date.now() - t0) / 1000, saida: r.status, erro: r.error?.message };
  comandos.push(rec);
  fs.writeFileSync(path.join(OUT, 'comandos.json'), JSON.stringify(comandos, null, 1) + '\n');
  if (r.status !== 0 && aceita?.(r.status)) {
    rec.saida_aceita = true;
    fs.writeFileSync(path.join(OUT, 'comandos.json'), JSON.stringify(comandos, null, 1) + '\n');
    return r.status;
  }
  if (r.status !== 0) throw new Error(`${log} falhou (saída ${r.status}${r.error ? ', ' + r.error.message : ''}); ver logs/${log}.log`);
}

/** The project's state: HEAD, and the porcelain status with the ignored files (so a __pycache__ or a target/ the
 *  run would leave shows up). Checked before and after. */
function gitState(dir) {
  return { head: L.gitHead(dir), status: tryOut('git', ['-C', dir, 'status', '--porcelain', '--ignored']) };
}

/** A plain copy of a project, without .git/ and target/ (as rs-sonda copies it), made once per run. */
const copies = {};
function copyOf(p) {
  if (copies[p]) return copies[p];
  const dst = path.join(WORK, p);
  fs.cpSync(ORIG[p], dst, { recursive: true, filter: s => !['.git', 'target'].includes(path.basename(s)) || path.dirname(s) !== ORIG[p] });
  return (copies[p] = dst);
}

// ---------- before: the projects at their commits, the versions ----------
const before = {};
for (const p of ['hc', 'rt']) {
  before[p] = gitState(ORIG[p]);
  if (!before[p].head?.startsWith(COMMITS[p])) throw new Error(`${ORIG[p]} está em ${before[p].head}, não em ${COMMITS[p]}`);
  const dirty = before[p].status.split('\n').filter(l => l && !l.startsWith('!!'));
  if (dirty.length) throw new Error(`${ORIG[p]} tem mudanças: ${dirty.slice(0, 5).join('; ')}`);
}
const versoes = {
  data: new Date().toISOString(),
  librarian: { head: L.gitHead(L.REPO), status_porcelain: tryOut('git', ['-C', L.REPO, 'status', '--porcelain']) },
  node: process.version,
  git: tryOut('git', ['--version']),
  cargo: tryOut('cargo', ['--version']), rustc: tryOut('rustc', ['--version']), rust_analyzer: tryOut('rust-analyzer', ['--version']),
  projetos: { hc: { pasta: ORIG.hc, ...before.hc }, rt: { pasta: ORIG.rt, ...before.rt } },
  etapas: steps,
};
if (PY) {
  versoes.python = { interpretador: PY, versao: tryOut(PY, ['-c', 'import sys; print(sys.version)']), mypy: tryOut(PY, ['-m', 'mypy', '--version']) };
  const cfg = path.join(path.resolve(opt.venv), 'pyvenv.cfg');
  if (fs.existsSync(cfg)) versoes.python.pyvenv_cfg = fs.readFileSync(cfg, 'utf8');
  versoes.uv = tryOut('uv', ['--version']);
  const freeze = tryOut('uv', ['pip', 'freeze', '--python', PY]);
  fs.writeFileSync(path.join(OUT, 'pip-freeze.txt'), freeze + '\n');
  versoes.python.pip_freeze_sha256 = sha(path.join(OUT, 'pip-freeze.txt'));
  for (const n of ['django', 'django-stubs', 'django-stubs-ext', 'mypy']) versoes.python[n] = (freeze.match(new RegExp(`^${n}==(.+)$`, 'mi')) ?? [])[1] ?? null;
}
const writeVersions = () => fs.writeFileSync(path.join(OUT, 'versoes.json'), JSON.stringify(versoes, null, 1) + '\n');
writeVersions();

// ---------- the steps (report 04, J1) ----------
const pyEnv = { SECRET_KEY: 'dummy-key', PYTHONDONTWRITEBYTECODE: '1' }; // README.md, steps 2 and 3; no `python -I` (execucao_py.py:8)
const STEP = {
  // 1. What the Librarian answers (builds target/release; works on a copy of .studio and checks the original).
  librarian: () => run('librarian', process.execPath, [path.join(HERE, 'librarian.js'), '--studio', STUDIO, '--saida', OUT,
    ...(opt.fontes ? ['--fontes', String(opt.fontes)] : [])], { cwd: L.REPO }),
  // 2. Python execution: the Healthchecks test suite under sys.monitoring, on a copy (MAP-O39).
  // The suite exits 1 on Windows (as in 2.4e): exit 1 is accepted only when the JSONL was written and the failures
  // are exactly the known ones, each for its known reason (falhas_hc.js); any other failure stops the ruler.
  // The failures, the exit code and the test summary line go to versoes.json.
  'execucao-hc': () => {
    const logFile = path.join(OUT, 'logs', 'execucao-hc.log');
    let st, err;
    try {
      st = run('execucao-hc', PY, [path.join(HERE, 'execucao_py.py'), copyOf('hc'), path.join(OUT, 'execucao-hc.jsonl'), 'manage.py', 'test'],
        { cwd: copyOf('hc'), env: pyEnv, aceita: s => s === 1 && fs.existsSync(path.join(OUT, 'execucao-hc.jsonl'))
          && checkFailures(fs.readFileSync(logFile, 'utf8')).ok });
    } catch (e) { err = e; }
    const log = fs.existsSync(logFile) ? fs.readFileSync(logFile, 'utf8') : '';
    const falhas = checkFailures(log), line = re => (log.match(re) ?? [null])[0];
    versoes.suite_hc = { saida: err ? null : st ?? 0, testes: line(/^Ran \d+ tests.*$/m), resultado: line(/^(OK|FAILED).*$/m), gabarito: line(/^gabarito: .*$/m),
      falhas: falhas.falhas, falhas_conhecidas: falhas.ok, problemas: falhas.problemas };
    if (err) throw new Error(`${err.message}; falhas fora das conhecidas: ${falhas.problemas.join('; ') || 'nenhuma'}`);
  },
  // 3. Python types: mypy with the django-stubs plugin (the project's mypy.ini), on the copy; the cache in the work folder.
  'tipos-hc': () => run('tipos-hc', PY, [path.join(HERE, 'tipos_py.py'), copyOf('hc'), path.join(OUT, 'tipos-hc.jsonl'), 'hc', '--strict', '--platform', 'linux'],
    { cwd: copyOf('hc'), env: { ...pyEnv, GABARITO_MYPY_CACHE: path.join(WORK, 'mypy-cache') } }),
  // 4. Rust execution: rs-sonda built outside the repository (MAP-O40), the instrumented copy and its drivers (MAP-O35).
  'execucao-rt': () => {
    const target = path.join(WORK, 'rs-sonda-target');
    run('execucao-rt', 'cargo', ['build', '--release', '--locked', '--manifest-path', path.join(HERE, 'rs-sonda', 'Cargo.toml')], { env: { CARGO_TARGET_DIR: target } });
    const copia = path.join(WORK, 'rt-sonda'), imgs = path.join(WORK, 'rt-imagens');
    fs.mkdirSync(imgs, { recursive: true });
    run('execucao-rt', path.join(target, 'release', exe('rs-sonda')), [ORIG.rt, copia]);
    const env = { CARGO_TARGET_DIR: path.join(WORK, 'rt-sonda-target'), G24E_SAIDA: path.join(OUT, 'execucao-rt.jsonl') };
    const drivers = [
      ['test', '--locked'],
      ['run', '--release', '--locked', '--bin', 'librarian_measure', '--', path.join(imgs, 'measure.png'), '160', '85'],
      ['run', '--release', '--locked', '--bin', 'librarian_measure_mesh', '--', path.join(imgs, 'measure-mesh.png'), 'teapot.obj', '64', '64'],
      ['run', '--release', '--locked', '--bin', 'bench_render'],
    ];
    versoes.drivers_rt = drivers.map(d => ['cargo', ...d].join(' '));
    for (const d of drivers) run('execucao-rt', 'cargo', d, { cwd: copia, env });
  },
  // 5. Rust types: the SCIP index of rust-analyzer, on a plain copy, with the cargo target outside (MAP-O35).
  'indice-rt': () => run('indice-rt', 'rust-analyzer', ['scip', '.', '--output', path.join(OUT, 'renderer.scip')],
    { cwd: copyOf('rt'), env: { CARGO_TARGET_DIR: path.join(WORK, 'rt-scip-target') } }),
  // 6. and 7. The comparison and the tables (read the copies: the same bytes as the projects at their commits).
  medir: () => run('medir', process.execPath, [path.join(HERE, 'medir.js'), '--saida', OUT, '--hc', copyOf('hc'), '--rt', copyOf('rt')], { cwd: L.REPO }),
  tabelas: () => run('tabelas', process.execPath, [path.join(HERE, 'tabelas.js'), '--saida', OUT], { cwd: L.REPO }),
};

let failed = null;
try {
  for (const s of STEPS) if (steps.includes(s)) STEP[s]();
} catch (e) { failed = e; }

// ---------- after: the originals unchanged, the hashes of the outputs ----------
versoes.projetos_depois = {};
for (const p of ['hc', 'rt']) {
  const a = gitState(ORIG[p]);
  versoes.projetos_depois[p] = { ...a, inalterado: a.head === before[p].head && a.status === before[p].status };
}
versoes.resultado = failed ? `falhou: ${failed.message}` : 'ok';
writeVersions();
const lines = [];
for (const e of fs.readdirSync(OUT, { withFileTypes: true }).filter(e => e.isFile() && e.name !== 'hashes.txt').map(e => e.name).sort())
  lines.push(`${sha(path.join(OUT, e))}  ${e}`);
fs.writeFileSync(path.join(OUT, 'hashes.txt'), lines.join('\n') + '\n');
console.log(lines.join('\n'));
console.log(`projetos inalterados: hc ${versoes.projetos_depois.hc.inalterado}, rt ${versoes.projetos_depois.rt.inalterado}; ${versoes.resultado}`);
if (failed || !versoes.projetos_depois.hc.inalterado || !versoes.projetos_depois.rt.inalterado) process.exit(1);
