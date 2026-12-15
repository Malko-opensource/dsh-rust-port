// @vitest-environment node
// Port check of util-time's browser bundle (Codex sched1 BLOCKER): the port bundles for the browser against the versions
// of rrule and the Temporal polyfill the original pins (packages/util/time/package.json), taken from the original
// checkout until the product's package.json lists them. rrule's browser entry (its `module` build) has named exports
// only, while Node loads its CommonJS build, whose exports are one default object.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/util-time-bundle.test.js
import {fileURLToPath} from 'node:url';
import {expect,test} from 'vitest';
import {build} from 'vite';
import {ORIGINAL} from './vitest.config.mjs';

test('util-time bundles for the browser without a missing or undefined import',async()=>{
  const dependencies=ORIGINAL+'/packages/util/time/node_modules/';
  const problems=[];
  const [output]=await build({configFile:false,logLevel:'silent',root:fileURLToPath(new URL('../../..',import.meta.url)),
    resolve:{alias:{'rrule':dependencies+'rrule','@js-temporal/polyfill':dependencies+'@js-temporal/polyfill'}},
    build:{write:false,minify:false,lib:{entry:fileURLToPath(new URL('../../../app/src/experimental/shared/util-time/index.js',import.meta.url)),formats:['es'],fileName:'util-time'},
      rollupOptions:{onwarn:warning=>{ problems.push(warning.code+': '+warning.message); }}}}).catch(error=>{ problems.push(String(error.message).split('\n').slice(0,3).join(' ')); return [];});
  expect(problems).toEqual([]);
  expect(output.output[0].code).toContain('rrulestr');
});
