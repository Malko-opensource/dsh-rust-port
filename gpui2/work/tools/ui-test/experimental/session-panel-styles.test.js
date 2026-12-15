// @vitest-environment node
// Port check of ui-session-panel's stylesheet spec (tests/session-panel-styles.client.spec.ts @ 841f76d): the spec runs
// unchanged and reads the port's stylesheet, the ported copy app/src/session-panel imports, in place of the original's.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/session-panel-styles.test.js
// Baseline: SESSION_PANEL_ORIGINAL=1 (the spec reads the original's file).
import {describe,expect,test,vi} from 'vitest';
import {fileURLToPath} from 'node:url';
const baseline=process.env.SESSION_PANEL_ORIGINAL==='1';
const ORIGINAL=fileURLToPath(new URL('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/SessionPanel.module.css',import.meta.url));
const PORTED=fileURLToPath(new URL('../../../app/src/ported/packages/client/ui-session-panel/src/client/SessionPanel.module.css',import.meta.url));
const reads=[];
vi.mock('node:fs',async importOriginal=>{
  const fs=await importOriginal();
  const readFileSync=(path,...rest)=>{
    const file=path instanceof URL?fileURLToPath(path):String(path);
    reads.push(file);
    return fs.readFileSync(!baseline&&file===ORIGINAL?PORTED:path,...rest);
  };
  return {...fs,default:{...fs,readFileSync},readFileSync};
});
describe('session-panel-styles.client.spec.ts',async()=>{
  await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/tests/session-panel-styles.client.spec.ts');
});
test('the spec read the stylesheet the port imports',()=>{
  expect(reads).toContain(ORIGINAL);
});
