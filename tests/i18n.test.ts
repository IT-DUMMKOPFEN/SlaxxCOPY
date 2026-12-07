// SlaxxCOPY – every text and help topic exists in German and English
import { de, en } from '../src/lib/strings.ts';
import { HELP } from '../src/content/help.ts';
import assert from 'node:assert/strict';

const dk = Object.keys(de).sort();
const ek = Object.keys(en).sort();
assert.deepEqual(ek, dk, 'DE and EN have the same keys');
for (const k of dk) {
  assert.ok((de as Record<string, string>)[k].trim(), `de ${k} empty`);
  assert.ok((en as Record<string, string>)[k].trim(), `en ${k} empty`);
}
// every backend error code has a text
for (const c of ['E_BUSY', 'E_NODRIVE', 'E_OPEN_IMAGE', 'E_READ_IMAGE', 'E_UNMOUNT', 'E_OPEN_DEVICE', 'E_TOO_SMALL', 'E_READONLY', 'E_WRITE_DEVICE', 'E_READ_DEVICE', 'E_WRITE_FILE', 'E_OUT_ON_DRIVE']) {
  assert.ok(`err.${c}` in de, `missing err.${c}`);
}
assert.ok(HELP.length >= 5);
for (const h of HELP) {
  for (const l of ['de', 'en'] as const) {
    assert.ok(h.title[l].trim() && h.body[l].trim().length > 50, `help ${h.id} ${l}`);
  }
}
console.log(`i18n ok – ${dk.length} texts, ${HELP.length} help topics in DE + EN`);
