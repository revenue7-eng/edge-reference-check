// Runs the catalog page's own level 3 code (docs/assets/l3) on a release's evidence,
// the same way docs/check.html does, for every quote in the archive.
//   node page-l3.mjs <catalog repo> <release dir> <evidence dir>
import { readFileSync, readdirSync } from 'node:fs';
import { createRequire } from 'node:module';
import { join, resolve } from 'node:path';
const [repo, rel, evd] = process.argv.slice(2).map((p) => resolve(p));
const R = createRequire(import.meta.url)(join(repo, 'docs/assets/l3/rim-sig.js'));
const w = (await WebAssembly.instantiate(readFileSync(join(repo, 'docs/assets/l3/erc_level3.wasm')))).instance.exports;
const rd = (p) => new Uint8Array(readFileSync(p));
const rim = rd(join(rel, 'rim-rock5a.json')), p7s = rd(join(rel, 'rim-rock5a.json.p7s'));
const root = readFileSync(join(rel, 'release-root-r2.pem'), 'utf8');
const sig = await R.verify(rim, p7s, root);
console.log('reference set signature: OK, root public key SHA-256', sig.rootSpkiSha256);
const key = rd(join(evd, 'ak.pub'));
const hex = (b) => Buffer.from(b).toString('hex');
const counts = {};
let name = '';
for (const id of readdirSync(evd).filter((f) => f.endsWith('.msg')).map((f) => f.slice(0, -4)).sort()) {
  const bufs = [rd(join(evd, id + '.msg')), rd(join(evd, id + '.attest')), rd(join(evd, id + '.sig')), new Uint8Array(0), key, rim];
  const args = [];
  for (const b of bufs) { const p = w.erc_alloc(b.length); new Uint8Array(w.memory.buffer, p, b.length).set(b); args.push(p, b.length); }
  const code = w.erc_check_v2(...args);
  name = hex(new Uint8Array(w.memory.buffer, w.erc_name_ptr(), w.erc_name_len()));
  counts[code] = (counts[code] || 0) + 1;
  if (code !== 0) console.log('quote', id, 'code', code);
}
console.log('result codes over all quotes:', JSON.stringify(counts), '(0 = accepted)');
console.log('attestation key name:', name);
