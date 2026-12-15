import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import test from 'node:test';
import {nativeDataClosures} from './native-data-closures.mjs';
import {dataFragmentReference,nativeDataFragmentProbe} from './native-data-closures-parity.mjs';

const path=n=>'sample/src/'+n+'.ts';
function compile(files,reg={},only=Object.keys(files)){
  const data=new Map(Object.entries(files).map(([n,src])=>[path(n),Buffer.from(src)]));
  return nativeDataClosures(data,reg,{eligible:data,candidates:new Set(only.map(path))});
}
const files={
  leaf:"export const child={code:'x'}; export const shared={child,copy:child};",
  api:"import {shared} from './leaf.js'; const roots=[shared]; export const bundle=[...roots,shared]; export {shared as alias} from './leaf.js';",
};
test('data modules keep nested allocation identity, shallow spreads and public re-export aliases',()=>{
  const r=compile(files,{},['api']),a=r.modules.get(path('api')),l=r.modules.get(path('leaf'));
  assert.ok(a.whole&&l.whole);assert.deepEqual(a.dependencies,[path('leaf')]);
  assert.deepEqual(a.exports.find(e=>e.name==='alias'),{name:'alias',origin:path('leaf'),local:'shared'});
  assert.match(l.rust,/\("child", D::Ref\("child"\)\), \("copy", D::Ref\("child"\)\)/);
  assert.match(a.rust,/D::External\("sample\/src\/leaf.ts", "shared"\)/);
  assert.match(a.rust,/pub fn C_bundle\(realm: &mut Modules\) -> Value/);
});

test('a dependency may already be loaded and mutated when its importer runs',()=>{
  const r=compile({...files,api:"import {shared} from './leaf.js';export const captured=shared.child;"},{},['api']);
  assert.equal(r.modules.has(path('api')),false);
  assert.equal(r.fragments.has(path('api')),false);
});
test('eager unresolved module effects, cycles, inherited properties and prototype setters stay pending',()=>{
  for(const files of [
    {a:"import './effect.js';export const x='hello'.slice(1);",effect:"boot();export const x=1;"},
    {a:"export * from './b.js';",b:"export * from './a.js';"},
    {a:"const x={};export const y=x.toString;"},
    {a:"export const x={__proto__:{bad:true}};"},
    {a:"const Object={keys(x:unknown){return ['other']}};export const x=Object.keys({});"},
  ])assert.equal(compile(files).modules.has(path('a')),false);
});

test('fragment comparisons retain source operand order, UTF-16 slices, negative zero and prior-effect barriers',()=>{
  const src="const first='😀/'; const edge=first.slice(1); export const tail=edge.slice(0,1); const z=0; export const minus=-z;const v={one:1}; alter(v);export const after=v.one;";
  const out=compile({mixed:src}).fragments.get(path('mixed'));
  assert.deepEqual(out.items.map(v=>v.name),['edge','tail','minus']);
  assert.deepEqual(out.items.find(v=>v.name==='tail').inputs,['first','edge','tail']);
  const rows=[{path:path('mixed'),items:out.items,module:'m'}];
  assert.deepEqual(dataFragmentReference(rows,()=>Buffer.from(src)).map(v=>v[2]),[{text:[56832,47]},{text:[56832]},{number:'8000000000000000'}]);
  assert.match(nativeDataFragmentProbe(rows),/m::C_minus\.to_bits\(\)/);
});
test('unrepresented public type or runtime sibling keeps its whole-source claim open',()=>{
  const partial=compile({a:"export interface Unmodeled { f():void } const x='ABC';export const slash=x.slice(1);"});
  assert.equal(partial.modules.get(path('a')).whole,false);
  const code="export const n=1; const p='/x'; export const v=p.slice(1);";
  const blob=b=>createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');
  const row={path:path('a'),module:'m',gitBlob:blob(Buffer.from(code)),exports:[{name:'n',rust:'C_n',type:'number'}]};
  assert.match(compile({a:code},{partialScalars:[row]}).modules.get(path('a')).rust,/D::Number\(crate::scalar_declarations::m::C_n\)/);
  assert.throws(()=>compile({a:code+' '},{partialScalars:[row]}),/Stale native data owner/);
});
test('equal object values do not conflate distinct ESM star bindings',()=>{
  const out=compile({...files,a:"import {shared} from './leaf.js'; export const common=shared;",
    b:"import {shared} from './leaf.js'; export const common=shared;",barrel:"export * from './a.js';export * from './b.js';"},{},['barrel']);
  assert.equal(out.modules.has(path('barrel')),false);
});
