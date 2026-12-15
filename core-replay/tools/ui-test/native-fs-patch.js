import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
import { parsePatch as originalParse, PatchParseError as OriginalError } from '../../upstream/adapters/packages/fs/fs-patch/src/parse.ts';
import { applyHunks as originalApply } from '../../upstream/adapters/packages/fs/fs-patch/src/apply.ts';

const root=fileURLToPath(new URL('../../',import.meta.url));
let binary;
function native(input) {
  if (!binary) {
    const build=execFileSync('cargo',['build','--locked','--example','fs_patch','--manifest-path','runtime/Cargo.toml','--message-format=json'],
      {cwd:root,encoding:'utf8',maxBuffer:32*1024*1024});
    const artifacts=build.trim().split('\n').map(line=>JSON.parse(line));
    binary=artifacts.find(row=>row.reason==='compiler-artifact' && row.target.name==='fs_patch' && row.target.kind.includes('example'))?.executable;
    if (!binary) throw Error('Could not find the built native patch example');
  }
  return JSON.parse(execFileSync(binary,[],{cwd:root,input:JSON.stringify(input),encoding:'utf8',maxBuffer:32*1024*1024}));
}

export class PatchParseError extends Error {
  constructor({name,message,reason,lineNumber}) {
    super(message);
    Object.assign(this,{name,reason,lineNumber});
  }
}

export function parsePatch(patch) {
  const actual=native({patch});
  let expected;
  try { expected={value:originalParse(patch)}; }
  catch (e) {
    if (!(e instanceof OriginalError)) throw e;
    expected={error:{name:e.name,message:e.message,reason:e.reason,lineNumber:e.lineNumber}};
  }
  assert.deepStrictEqual(actual,JSON.parse(JSON.stringify(expected)));
  if (actual.error) throw new PatchParseError(actual.error);
  return actual.value;
}

export function applyHunks(before,hunks) {
  const actual=native({before,hunks});
  assert.deepStrictEqual(actual,JSON.parse(JSON.stringify({value:originalApply(before,hunks)})));
  return actual.value;
}
