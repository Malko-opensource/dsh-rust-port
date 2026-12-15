import test from 'node:test';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {compile} from 'svelte/compiler';
import ts from 'typescript';
import {firstPassViews} from './first-pass-views.mjs';

const paths={badge:'ui/Badge.tsx',index:'ui/index.ts',page:'ui/Page.tsx',css:'ui/Badge.module.css',icon:'ui/mark.svg'};
const badge=`import css from './Badge.module.css';
export function Badge({label}:{label:string}){return <strong className={css.badge}>{label}</strong>}`;
const page=`import {Mark} from './index.ts';
export function Page({label}:{label:string}){return <main><Mark label={label}/></main>}`;
function fixture(entries){
  const sources=new Map(),styleFiles=new Map();
  const records=entries.map(([path,text])=>{
    const bytes=Buffer.from(text);
    (/\.tsx?$/.test(path)?sources:styleFiles).set(path,bytes);
    return {path,track:'ui',blob:createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex')};
  });
  return {records,sources,styleFiles};
}
const base=[[paths.badge,badge],[paths.page,page],[paths.index,"export {Badge as Mark} from './Badge.tsx';"],
  [paths.css,'.badge {background-image:url("./mark.svg")}'],[paths.icon,'<svg/>']];
function verify(rows){
  for(const r of rows.values())for(const [target,code] of r.files)if(target.endsWith('.svelte'))
    for(const generate of ['client','server'])compile(code.toString(),{filename:target,generate});
}
test('the first pass builds checked original component bodies, alias imports and retained style assets in one snapshot',()=>{
  const input=fixture(base),rows=firstPassViews(input),owner=rows.get(paths.badge),view=rows.get(paths.page);
  assert.deepEqual(owner.components,['Badge']);assert.deepEqual(view.components,['Page']);assert.ok(view.whole,view.diagnostics.join('\n'));
  const child=[...owner.files.keys()].find(p=>p.endsWith('/Badge.svelte'));
  assert.ok(child);assert.ok(owner.files.has('app/src/ported/'+paths.css));assert.ok(owner.files.has('app/src/ported/'+paths.icon));
  const target=[...view.files.keys()].find(p=>p.endsWith('/Page.svelte'));
  assert.match(view.files.get(target),/import Mark from "\.\.\/Badge\/Badge\.svelte"/);verify(rows);
  const stale=new Map([[child,'<em>unverified artifact</em>']]);
  assert.deepEqual(firstPassViews({...input,initial:stale}).get(paths.badge).files,owner.files);
  const reversed=fixture([...base].reverse());
  assert.deepEqual(firstPassViews(reversed).get(paths.page).files,view.files);
});
test('a mixed module keeps its own pure view and values while missing lifecycle and initializers remain diagnosed',()=>{
  const source=badge+"\nimport {useLayoutEffect} from 'react';\nexport function Unavailable(){useLayoutEffect(install);return <button/>}\ntouch();";
  const helpers="import {useReducer} from 'react';export function plus(n:number){return n+1}export function Active(){const [s]=useReducer(foo,{});return <button>{s}</button>}";
  const input=fixture([...base.map(([p,t])=>[p,p===paths.badge?source:t]),['ui/Helpers.tsx',helpers]]);
  const rows=firstPassViews(input),owner=rows.get(paths.badge),user=rows.get(paths.page),values=rows.get('ui/Helpers.tsx');
  assert.deepEqual(owner.components,['Badge']);assert.equal(owner.whole,false);
  assert.equal(user.whole,false);assert.ok(user.components.includes('Page'));assert.match(user.diagnostics.join('\n'),/initialization/);
  assert.deepEqual(values.categories,['browser-js']);assert.deepEqual(values.values,['plus']);
  assert.deepEqual([...values.files.keys()],['app/src/projected-ui/ui/Helpers/values.js']);verify(rows);
});
test('missing styles, unverified source inputs and call-only JSX helpers cannot supply a first-pass component',()=>{
  const missing=firstPassViews(fixture(base.filter(([p])=>p!==paths.icon)));
  assert.deepEqual(missing.get(paths.badge).components,[]);assert.deepEqual(missing.get(paths.page).components,[]);
  const stale=fixture(base);
  stale.sources.set(paths.badge,Buffer.from('export function Badge(){return <span/>}'));
  assert.throws(()=>firstPassViews(stale),/pinned source mismatch: ui\/Badge.tsx/);
  assert.throws(()=>firstPassViews({...fixture(base),controlRuntime:'export const stale=true;'}),/Invalid first-pass control runtime/);
  const scalar='export function artwork(kind:string){if(kind==="primary")return <span/>;return <i/>}';
  assert.deepEqual(firstPassViews(fixture([['ui/private.tsx',scalar]])).get('ui/private.tsx').components,[]);
});
test('a first-pass helper follows actual JS call sites and keeps the original module facade and siblings separate',()=>{
  const path='ui/SessionPanel.tsx',entry=`import {useEffect} from 'react';
    export const threshold = 3;
    function under(x:number) {return x < threshold}
    function select(xs:number[]){return xs.filter(x=>under(x))}
    function notify(x:number){if(x)throw new RangeError(String(x))}
    function walk(x:number):number {return x ? walk(x-1) : x}
    function Nested({xs}:{xs:number[]}) {useEffect(()=>notify(xs.length));return <aside>{select(xs).map(x=>walk(x))}</aside>}
    function Screen(){return <Nested xs={[3,1]}/>}
    export {Screen as SessionPanel};`;
  const row=firstPassViews(fixture([[path,entry]])).get(path);
  const primary='app/src/projected-ui/ui/SessionPanel/values.js',privateCode=row.files.get(primary.replace('values.js','private-calls.js'));
  assert.deepEqual(row.values,['threshold','under','select','notify','walk']);
  assert.equal(row.whole,false);
  assert.ok(![...row.files.keys()].some(p=>p.endsWith('/index.js')));
  assert.equal(row.files.get(primary),'export const threshold = 3;\n');
  assert.match(privateCode,/import \{ threshold \} from "\.\/values\.js";/);
  const js=ts.transpileModule(entry,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,jsx:ts.JsxEmit.React},fileName:path}).outputText;
  const original=ts.createSourceFile('original.js',js,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  const generated=ts.createSourceFile('private.js',privateCode,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  assert.equal(generated.parseDiagnostics.length,0);
  const functions=tree=>new Map(tree.statements.filter(ts.isFunctionDeclaration).map(s=>[s.name.text,s.getText(tree).replace(/^export /,'')]));
  const bodies=functions(original);
  for(const [name,body] of functions(generated))assert.equal(body,bodies.get(name));
  assert.doesNotMatch(privateCode,/react|useEffect|Nested|Screen|SessionPanel/);
});
test('unreachable callers, shadowed names, unproven captures and overwritten bindings do not become first-pass helpers',()=>{
  const path='ui/Scope.tsx',source=`import {useState} from 'react';
    function inactive(x:number){return x+1}
    function shadow(x:number){return x+2}
    function overwritten(x:number){return x+3}
    overwritten=shadow;
    const unused={callback:inactive};
    function Dead(){return <i>{inactive(3)}</i>}
    let state=3;
    function mutable(){return ++state}
    function unowned(){return useState(1)}
    function odd(x:number){return x?even(x-1):false}
    function even(x:number){return x?odd(x-1):true}
    export default function App({shadow}:{shadow:()=>number}) {
      function Nested(){return <i>{inactive(0)}</i>}
      const ignored={callback:inactive};
      const [count]=useState(0);
      return <main>{shadow() + count + mutable() + overwritten(1) + unowned()[0]}</main>
    }`;
  const row=firstPassViews(fixture([[path,source]])).get(path);
  assert.deepEqual(row.values,[]);assert.equal(row.whole,false);assert.equal(row.files.size,0);
});
test('a callback retained by eager registration has its source lifetime and nested receiver calls only in its body',()=>{
  const path='ui/Callback.tsx',source=`import {register} from './host';
    const limit=2;
    function choose(xs:number[],fn:(x:number)=>number){return xs.slice(0,limit).map(fn)}
    function dead(x:number){return x}
    register({onRows:choose});
    export function App(){return <section/>}`;
  const row=firstPassViews(fixture([[path,source]])).get(path);
  assert.deepEqual(row.values,['limit','choose']);assert.equal(row.whole,false);
  const code=[...row.files].find(([p])=>p.endsWith('/private-calls.js'))[1];
  assert.match(code,/xs\.slice\(0, limit\)\.map\(fn\)/);assert.doesNotMatch(code,/register|host|dead/);
});
