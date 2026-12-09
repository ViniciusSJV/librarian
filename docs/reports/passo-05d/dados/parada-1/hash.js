// Hashes of the original .studio (Healthchecks, ray tracer, facts.jsonl). Usage: node hash.js <repo> <out.json>
const L = require(process.argv[2] + '/tools/precisao/lib.js'), c = require('crypto'), fs = require('fs');
const st = process.argv[2] + '/.studio';
const o = { healthchecks: L.hashProject(st, 'healthchecks'), raytracer: L.hashProject(st, 'raytracer'),
  facts: c.createHash('sha256').update(fs.readFileSync(st + '/projects/healthchecks/facts.jsonl')).digest('hex') };
console.log(JSON.stringify(o)); fs.writeFileSync(process.argv[3], JSON.stringify(o, null, 1));
