import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {nativeJsonSchemas,nativeJsonSchemaInput} from './native-json-schema.mjs';
import {referenceBytes} from './reference-values.mjs';

export function verifyNativeJsonSchemas(root,translated,tracked,upstreamLock,read=referenceBytes) {
  const eligible=new Set([...tracked.values()].filter(r=>r.track==='runtime'&&nativeJsonSchemaInput(r.path)).map(r=>r.path));
  const inputs=new Map();
  for(const path of eligible) {
    const row={path,gitBlob:tracked.get(path).blob,source:'upstream/native-json-schema/'+path};
    inputs.set(path,read(row));
  }
  const output=nativeJsonSchemas(inputs,{eligible,upstreamLock});
  assert.deepEqual(output.inputs,translated.nativeJsonSchemaInputs);
  assert.deepEqual(output.rows,translated.nativeJsonSchemaRows);
  assert.deepEqual(output.coverage,translated.nativeJsonSchemaCoverage);
  assert.equal(readFileSync(join(root,output.target),'utf8'),output.code);
  return output.coverage;
}
