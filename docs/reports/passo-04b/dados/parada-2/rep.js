// Exact, single replacement in a file that may use CRLF: the anchors are written with \n.
// Usage (as a module): rep(file, from, to)
const fs = require('fs');
module.exports = function rep(file, from, to) {
  let s = fs.readFileSync(file, 'utf8');
  const crlf = s.includes('\r\n');
  if (crlf) { from = from.replace(/\r?\n/g, '\r\n'); to = to.replace(/\r?\n/g, '\r\n'); }
  const n = s.split(from).length - 1;
  if (n !== 1) throw new Error(`${file}: anchor found ${n} times: ${from.slice(0, 120)}`);
  fs.writeFileSync(file, s.replace(from, () => to));
};
