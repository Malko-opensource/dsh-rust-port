import {test} from 'node:test';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {nativePathCalls} from './native-path-calls.mjs';
import {pathCallCases} from './native-path-calls-reference.mjs';

test('path calls resolve original join bindings, literal constants and string operand order',()=>{
  const path='packages/boot/app-boot/src/paths.ts',input=Buffer.from(`
import {join as j} from 'node:path';
const NAME='폴더';
function pathOf(a:string,b:string){return j(a,NAME,'/',b);}
function nullable(x:string|undefined){return j(x,'b');}
function shadow(j:(s:string)=>string){return j('else');}
function spread(xs:string[]){return j(...xs);}
function local(NAME:string){return j(NAME,'leaf');}
`);
  const hash=createHash('sha1').update('blob '+input.length+'\0').update(input).digest('hex');
  const decl={path,sourceBlob:hash,project:'fixture'};
  const result=nativePathCalls(new Map([[path,input]]),[decl],{requireMounts:false});
  const [row]=result.rows;
  assert.deepEqual(row.sites.map(site=>site.owner),['pathOf','local']);
  assert.deepEqual(row.sites[0].params.map(p=>p.expression),['a','b']);
  assert.equal(row.sites[0].parts[1].text,'폴더');
  assert.deepEqual(row.sites[1].params.map(p=>p.expression),['NAME']);
  assert.match(result.code,/p0, &\[\d+, \d+\], &\[47\], p1/);
  assert.equal(result.coverage.expressions,2);
  const {cases,expected}=pathCallCases(result.rows,()=>input);
  assert.equal(cases.length,expected.length);
  assert(cases.some(c=>c.key?.includes('pathOf')&&c.windows));
  assert.throws(()=>nativePathCalls(new Map([[path,input]]),[{...decl,sourceBlob:'invalid'}]),/Original path call bytes/);
});
