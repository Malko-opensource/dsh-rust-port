import test from 'node:test';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtempSync,mkdirSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {dirname,join} from 'node:path';
import {stylesheetDeclarations,stylesheetTypesByAsset} from './stylesheet-declarations.mjs';
import {checkStylesheetBindings} from './stylesheet-declarations-reference.mjs';

function setup(){
  const configs=new Map(),sources=new Map(),styles=new Map(),tracked=new Map();
  const put=(p,value,m)=>{const b=Buffer.from(value);tracked.set(p,{path:p,blob:createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex')});m?.set(p,b);};
  put('tsconfig.base.json','{"compilerOptions":{"strict":true,"noUncheckedIndexedAccess":true}}',configs);
  for(const pkg of ['one','two','off']){
    const root='packages/client/'+pkg,src=root+'/src';
    const shape=pkg==='two'?'Readonly<Record<string,string>>':'Record<string,string>';
    const include=pkg==='off'?['src/Style.ts']:['src'];
    put(root+'/tsconfig.json',JSON.stringify({extends:'../../../tsconfig.base.json',include}),configs);
    put(src+'/css-modules.d.ts',"declare module '*.module.css' { const classes: "+shape+"; export default classes; }\ndeclare module '*.css'\ndeclare module '*.css?inline' { const css:string; export default css; }",sources);
    put(src+'/Style.ts',"import css from './panel.module.css'; import text from './reset.css?inline'; export const x=css.foo+text;",sources);
    for(const p of [src+'/panel.module.css',src+'/reset.css']){put(p,'.foo{}');styles.set(p,'app/src/ported/'+p);}
  }
  return {sources,configs,styles,tracked};
}
test('original project inclusion and ambient mutability control the concrete types of retained CSS files',()=>{
  const data=setup(),result=stylesheetDeclarations(data);
  assert.equal(result.owners.length,2);
  assert.deepEqual([...stylesheetTypesByAsset(result.owners).values()],['classes','readonly-classes']);
  const root=mkdtempSync(join(tmpdir(),'stylesheet-types-'));
  try{
    for(const [p,code] of [...result.files,...[...data.styles.values()].map(p=>[p,'.foo{}'])]){
      mkdirSync(dirname(join(root,p)),{recursive:true});writeFileSync(join(root,p),code);
    }
    assert.deepEqual(checkStylesheetBindings(root,result.owners,result.unchecked),{projects:2,moduleImports:2});
    const side=result.owners[1].assets.find(a=>a.declaration).declaration;
    writeFileSync(join(root,side),'declare const x:Record<string,string>;export default x;');
    assert.throws(()=>checkStylesheetBindings(root,result.owners,result.unchecked));
  }finally{rmSync(root,{recursive:true,force:true});}
});
test('a changed source, unsupported wildcard, or two ambient writers cannot be claimed',()=>{
  const data=setup(),p='packages/client/one/src/css-modules.d.ts';
  data.sources.set(p,Buffer.from(data.sources.get(p).toString()+' '));assert.throws(()=>stylesheetDeclarations(data),/blob/);
  data.sources.set(p,Buffer.from("declare module '*.module.css' { export default function f(x:number):void }"));
  assert(!stylesheetDeclarations(data).owners.some(o=>o.path===p));
  const another=setup(),p2=p.replace('css-modules','assets');
  another.sources.set(p2,another.sources.get(p));another.tracked.set(p2,another.tracked.get(p));
  assert(!stylesheetDeclarations(another).owners.some(o=>o.path===p));
});
