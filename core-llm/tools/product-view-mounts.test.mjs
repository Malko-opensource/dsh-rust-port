import assert from 'node:assert/strict';
import test from 'node:test';
import ts from 'typescript';
import {browserModule} from './browser-declarations.mjs';
import {createHash} from 'node:crypto';
import {resolve} from 'node:path';
import {requestedViewMounts,materializeViewMounts} from './product-view-mounts.mjs';
import {verifyMountedBundle} from './product-view-bundle.mjs';
import {tsxProjections} from './tsx-projections.mjs';

const path='pkg/Rows.tsx',consumer='app/src/Panel.svelte',target='app/src/projected-ui/pkg/Rows/Mark.svelte';
const body='function Mark({title}:{title:string}){return <span title={title}/>;} export function Row(){return <Mark title="pinned"/>;}';
const caller='<script>import {Mark as Pin} from "./projected-ui/pkg/Rows/mounted.js";</script><Pin title="pinned"/>';
function requests(code=caller){return requestedViewMounts(new Map([[consumer,code]]));}
function apply(src=body,code=caller){
  const output=new Map(),bytes=Buffer.from(src),gitBlob=createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');
  const rows=materializeViewMounts(requests(code),new Map([[path,tsxProjections(path,bytes)]]),{
    sources:new Map([[path,bytes]]),records:new Map([[path,{blob:gitBlob}]]),output});
  return {rows,output};
}
test('only a named Svelte mount with the original JSX binding and prop signature can adopt a private component',()=>{
  const {rows,output}=apply();
  assert.equal(rows[0].components[0].target,target);
  assert.deepEqual([...output.keys()],[target,'app/src/projected-ui/pkg/Rows/mounted.js']);
  assert.deepEqual(rows[0].components[0].props,['title']);
  assert.throws(()=>apply(body,caller.replace(' title="pinned"',' bad="value"')),/signature/);
  assert.throws(()=>apply(body.replace('<Mark title="pinned"/>','<span/>')),/signature/);
  assert.throws(()=>apply(body.replace('return <Mark title="pinned"/>','const Mark=Other;return <Mark title="pinned"/>')),/signature/);
  assert.throws(()=>requests(caller.replace('<Pin title="pinned"/>','{#each [] as Pin}<Pin title="pinned"/>{/each}')),/Unbound projected/);
});
test('a mounted view must contribute retained code to the normal window chunk graph, including lazy edges',()=>{
  const root=resolve('virtual-project-root'),id=p=>resolve(root,p);
  const chunk=(name,file,modules,dynamicImports=[])=>({type:'chunk',fileName:name,isEntry:!!file,
    facadeModuleId:file&&id(file),modules:Object.fromEntries(modules.map(p=>[id(p),{renderedLength:10}])),imports:[],dynamicImports});
  const chunks={index:chunk('index.js','app/index.html',[consumer],['async.js']),async:chunk('async.js',undefined,[target]),
    welcome:chunk('welcome.js','app/welcome.html',[target])};
  const {rows}=apply();
  assert.deepEqual(verifyMountedBundle(chunks,rows,root),{views:1,chunks:2});
  assert.throws(()=>verifyMountedBundle({...chunks,index:{...chunks.index,dynamicImports:[]}},rows,root),/missing from primary bundle/);
  chunks.async.modules[id(target)].renderedLength=0;
  assert.throws(()=>verifyMountedBundle(chunks,rows,root),/missing from primary bundle/);
});
test('reviewed original JSX bindings use the default export of the specified Svelte component',()=>{
  const spec='./Menu.tsx',config={target:'app/src/menu.js',imports:{[spec]:'./Menu.svelte'},svelteDefaults:{[spec]:'Menu'}};
  function emit(clause){return browserModule(ts.createSourceFile('owner.ts',clause,ts.ScriptTarget.Latest,true),config);}
  assert.match(emit('import {Menu as Seat, type Props} from "./Menu.tsx";register(Seat);'), /import Seat from "\.\/Menu\.svelte";\nregister\(Seat\)/);
  assert.throws(()=>emit('import {Footer} from "./Menu.tsx";register(Footer)'),/Unmatched Svelte component/);
  assert.throws(()=>emit('import {Menu,Foo} from "./Menu.tsx";register(Menu,Foo)'),/Unmatched Svelte component/);
  assert.throws(()=>emit('export * from "./Menu.tsx";'),/Unmatched Svelte component/);
  assert.throws(()=>emit('export const unrelated=3'),/no longer emitted/);
});
