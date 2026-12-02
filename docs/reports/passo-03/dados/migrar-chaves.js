// Step 3, item 6 (RD-48, RD-116, RD-117): the .studio keys become the names chosen by the person. Copy and rename
// only: nothing is deleted, nothing inside the projects is rewritten. Writes a record of the migration and checks
// that nothing was lost. The old folders stay until the user validates (Parada 3).
//
//   node docs/reports/passo-03/dados/migrar-chaves.js --studio <.studio> [--backup <backup .studio>] [--bin target/release]
//        [--pares healthchecks-25597e41=healthchecks,renderer-9b78f3a9=raytracer]
//
// Steps, for each pair:
//   1. the old folder exists, the new one does not; with --backup, the old folder is the same as in the backup
//      (the step 0 backup, by the gate's aggregate hash);
//   2. the list of files and the SHA-256 of each, before;
//   3. copy the old folder to the new name (refused if anything is there);
//   4. write origin.json in the new folder (the folder it was opened from, the Git URL, the old key);
//   5. the list and the hashes after, compared: the same relative paths with the same bytes, plus origin.json;
//   6. the files whose content holds the old key (recorded paths of the time; RD-117: they stay as they are);
//   7. with --bin, the old and the new run of each are checked the same way: verify-graph of every run, and the
//      studio's /api/project and /api/turns of the old and the new key give the same answer (but the key).
// The record goes to <.studio>/migracoes/<stamp>-chaves.json (outside projects/, so no project's hash changes).
'use strict';
const fs = require('fs'), path = require('path'), crypto = require('crypto');
const { execFileSync } = require('child_process');
const L = require(path.join(__dirname, '../../../../tools/precisao/lib.js'));

const opt = L.parseArgs(process.argv.slice(2));
if (!opt.studio) throw new Error('uso: --studio <.studio> [--backup <.studio do backup>] [--bin <dir>] [--pares velha=nova,...]');
const studio = path.resolve(opt.studio);
const pairs = (typeof opt.pares === 'string' ? opt.pares : 'healthchecks-25597e41=healthchecks,renderer-9b78f3a9=raytracer')
  .split(',').map(p => p.split('='));
const sha = b => crypto.createHash('sha256').update(b).digest('hex');

function files(dir) {
  const out = [];
  const walk = d => {
    for (const e of fs.readdirSync(d, { withFileTypes: true })) {
      const full = path.join(d, e.name);
      if (e.isDirectory()) walk(full);
      else if (e.isFile()) out.push({ caminho: path.relative(dir, full).split(path.sep).join('/'), sha256: sha(fs.readFileSync(full)) });
      else throw new Error(`não é arquivo nem pasta: ${full}`);
    }
  };
  walk(dir);
  return out.sort((a, b) => Buffer.compare(Buffer.from(a.caminho), Buffer.from(b.caminho)));
}

function gitUrl(root) {
  try { return execFileSync('git', ['-C', root, 'remote', 'get-url', 'origin'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim() || null; }
  catch { return null; }
}

(async () => {
  const stamp = new Date().toISOString();
  const record = { quando: stamp, studio, pares: [], conferencia_ok: true };
  for (const [from, to] of pairs) {
    const src = path.join(studio, 'projects', from), dst = path.join(studio, 'projects', to);
    if (!fs.existsSync(path.join(src, 'project.json'))) throw new Error(`não existe: ${src}`);
    if (fs.existsSync(dst)) throw new Error(`já existe, nada foi feito: ${dst}`);
    if (!/^[a-z0-9-]{1,40}$/.test(to)) throw new Error(`chave fora da regra (RD-116): ${to}`);
    const entry = { de: from, para: to };
    if (opt.backup) {
      const b = L.hashProject(path.resolve(opt.backup), from), now = L.hashProject(studio, from);
      entry.backup = { pasta: path.resolve(opt.backup), agregado: b, igual_ao_atual: b.sha256 === now.sha256 && b.files === now.files };
      if (!entry.backup.igual_ao_atual) throw new Error(`${from}: a pasta atual não é a do backup; nada foi feito`);
    }
    const before = files(src);
    entry.antes = L.hashProject(studio, from);
    fs.cpSync(src, dst, { recursive: true, errorOnExist: true, force: false });
    const settings = JSON.parse(fs.readFileSync(path.join(dst, 'project.json'), 'utf8'));
    const origin = { opened: settings.root, git_url: gitUrl(settings.root), recorded_at: stamp, migrated_from: from };
    fs.writeFileSync(path.join(dst, 'origin.json'), JSON.stringify(origin, null, 2));
    const after = files(dst);
    entry.depois = L.hashProject(studio, to);
    const was = new Map(before.map(f => [f.caminho, f.sha256])), is = new Map(after.map(f => [f.caminho, f.sha256]));
    entry.arquivos = before.map(f => ({ caminho: f.caminho, sha256_antes: f.sha256, sha256_depois: is.get(f.caminho) ?? null }));
    entry.faltando = before.filter(f => !is.has(f.caminho)).map(f => f.caminho);
    entry.diferentes = before.filter(f => is.has(f.caminho) && is.get(f.caminho) !== f.sha256).map(f => f.caminho);
    entry.novos = after.filter(f => !was.has(f.caminho)).map(f => ({ caminho: f.caminho, sha256: f.sha256 }));
    entry.origin = origin;
    entry.com_a_chave_antiga = before.filter(f => fs.readFileSync(path.join(src, f.caminho)).includes(from)).map(f => f.caminho);
    entry.conferencia = {
      mesmos_caminhos: entry.faltando.length === 0,
      mesmos_bytes: entry.diferentes.length === 0,
      novos_so_origin: entry.novos.length === 1 && entry.novos[0].caminho === 'origin.json',
    };
    if (!Object.values(entry.conferencia).every(Boolean)) record.conferencia_ok = false;
    record.pares.push(entry);
  }

  if (opt.bin) {
    const bin = L.prepareBinaries(path.resolve(typeof opt.bin === 'string' ? opt.bin : path.join(L.REPO, 'target/release')));
    const exe = name => path.join(bin.pasta, process.platform === 'win32' ? `${name}.exe` : name);
    const verify = dir => { try { return execFileSync(exe('librarian_ingest'), ['verify-graph', path.join(dir, 'edition'), path.join(dir, 'graph-v2.json')], { encoding: 'utf8' }).trim(); } catch (e) { return `FALHOU: ${((e.stdout || '') + (e.stderr || e.message)).trim()}`; } };
    // The studio reads .studio under LIBRARIAN_ROOT: the folder holding it. Only GET routes.
    const s = await L.startStudio(bin.pasta, path.dirname(studio));
    try {
      for (const entry of record.pares) {
        const runs = fs.readdirSync(path.join(studio, 'projects', entry.de, 'runs'));
        entry.runs = [];
        for (const run of runs) {
          const old = verify(path.join(studio, 'projects', entry.de, 'runs', run)), now = verify(path.join(studio, 'projects', entry.para, 'runs', run));
          const p = async key => { try { const r = await s.api('GET', `/api/project?key=${key}`); delete r.key; return JSON.stringify(r); } catch (e) { return `erro: ${e.message}`; } };
          const t = async key => { try { return JSON.stringify(await s.api('GET', `/api/turns?key=${key}&run=${run}`)); } catch (e) { return `erro: ${e.message}`; } };
          const [pa, pb, ta, tb] = [await p(entry.de), await p(entry.para), await t(entry.de), await t(entry.para)];
          entry.runs.push({ run, verify_graph_antes: old, verify_graph_depois: now, mesmo_verify: old === now,
            mesmo_project: pa === pb, mesmo_turns: ta === tb, turns: (() => { try { return JSON.parse(ta).length; } catch { return null; } })() });
          if (old !== now || pa !== pb || ta !== tb) record.conferencia_ok = false;
        }
      }
    } finally { s.stop(); }
  }

  const dir = path.join(studio, 'migracoes');
  fs.mkdirSync(dir, { recursive: true });
  const file = path.join(dir, `${stamp.replace(/[:.]/g, '-')}-chaves.json`);
  fs.writeFileSync(file, JSON.stringify(record, null, 1) + '\n', { flag: 'wx' });
  for (const e of record.pares) {
    console.log(`${e.de} -> ${e.para}: ${e.antes.files} arquivos (${e.antes.sha256.slice(0, 12)}…) -> ${e.depois.files} (${e.depois.sha256.slice(0, 12)}…); ` +
      `faltando ${e.faltando.length}, diferentes ${e.diferentes.length}, novos ${e.novos.map(n => n.caminho).join(', ')}; com a chave antiga no conteúdo: ${e.com_a_chave_antiga.length}` +
      (e.backup ? `; backup igual: ${e.backup.igual_ao_atual}` : ''));
    for (const r of e.runs ?? []) console.log(`   run ${r.run}: verify-graph igual ${r.mesmo_verify} (${r.verify_graph_depois.split('\n').pop()}); /api/project igual ${r.mesmo_project}; /api/turns igual ${r.mesmo_turns} (${r.turns} perguntas)`);
  }
  console.log(`conferência: ${record.conferencia_ok ? 'OK' : 'FALHOU'}; registro: ${file}`);
  process.exit(record.conferencia_ok ? 0 : 1);
})().catch(e => { console.error(e.message); process.exit(2); });
