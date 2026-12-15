import { constants, zstdCompressSync, zstdDecompressSync } from 'node:zlib';
import { isDeepStrictEqual } from 'node:util';
import { evaluateDeclarations } from './reference-declarations.mjs';

export function compareFrames(adapted, runNative) {
  const context = {};
  evaluateDeclarations(adapted, {
    'packages/session/session-persistence-jsonl/src/zstd.ts': ['ZSTD_MAGIC', 'scanZstdFrames']
  }, context);

  const headerText = Buffer.from('{"type":"session"}\n');
  const eventsText = Buffer.from('{"type":"sample"}\n'.repeat(16_000));
  const options = { params: { [constants.ZSTD_c_checksumFlag]: 1 } };
  const header = zstdCompressSync(headerText, options);
  const events = zstdCompressSync(eventsText, options);
  const both = Buffer.concat([header, events]);
  const plaintext = Buffer.concat([headerText, eventsText]);
  const cases = [], scans = [], prefixes = [];

  function add(bytes, limit, prefix = false) {
    cases.push({ bytes: bytes.toString('base64'), limit, prefix });
    try {
      // Serialize across VM contexts exactly as the native example does.
      scans.push(JSON.parse(JSON.stringify(context.scanZstdFrames(bytes, limit))));
    } catch (error) {
      scans.push({ error: error.message });
    }
    if (!prefix) {
      prefixes.push(null);
      return;
    }
    try {
      prefixes.push(zstdDecompressSync(bytes, { finishFlush: constants.ZSTD_e_flush }).toString('base64'));
    } catch {
      prefixes.push(null);
    }
  }

  for (let end = 0; end < both.length; end++) add(both.subarray(0, end));
  for (const limit of [0, 1, 2, 3]) add(both, limit);
  for (const hex of ['01020304', '28b52ffd18', '28b52ffd2000070000']) {
    const invalid = Buffer.from(hex, 'hex');
    add(invalid);
    add(Buffer.concat([header, invalid]));
    add(Buffer.concat([header, invalid]), 1);
  }
  for (const end of [1, 4, 5, Math.floor(events.length / 2), events.length - 5, events.length - 1]) {
    add(events.subarray(0, end), undefined, true);
  }

  const result = runNative({ cases, plaintext: plaintext.toString('base64') });
  for (const [field, expected] of Object.entries({ scans, prefixes })) {
    if (result[field].length !== expected.length) throw Error('Wrong Zstandard case count for ' + field);
    expected.forEach((value, index) => {
      if (!isDeepStrictEqual(value, result[field][index])) throw Error('Zstandard mismatch in ' + field + ' case ' + index);
    });
  }
  const native = Buffer.from(result.frame, 'base64');
  if (!(native[4] & 4) || !zstdDecompressSync(native).equals(plaintext)) {
    throw Error('Rust frame checksum flag or decoded plaintext differs');
  }
  return cases.length;
}
