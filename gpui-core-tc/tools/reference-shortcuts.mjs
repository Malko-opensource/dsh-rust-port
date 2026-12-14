// Reference-only harness for the Windows side-by-side preference transaction test.
import ts from 'typescript';
import {randomUUID} from 'node:crypto';
import {readFileSync} from 'node:fs';
import vm from 'node:vm';

const prefix = new URL('../upstream/adapters/packages/client/shortcuts/src/', import.meta.url);
function original(name, imports) {
  const source = readFileSync(new URL(name+'.ts',prefix),'utf8');
  const js = ts.transpileModule(source, {compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText;
  const exports = {};
  vm.runInNewContext(js,{exports,require(key) {
    if (!Object.hasOwn(imports,key)) throw Error('Unexpected shortcut dependency '+key);
    return imports[key];
  }},{filename:name+'.js',timeout:1500});
  return exports;
}

const binding = original('binding',{});
const config = original('configuration',{'./binding.ts':binding,'@deepseek-ai/dsh-util-values':{assertNever(){throw Error('unreachable')}}});
const {ShortcutPersistence} = original('persistence',{'./configuration.ts':config,'@deepseek-ai/dsh-util-crypto':{randomUUID}});
const key=(code, modifiers=['primary'], secondCode)=>({code,modifiers,...secondCode && {secondCode}});
const catalog = [
  {id:'page.close', defaults:{'desktop:windows':key('KeyW')}},
  {id:'settings.open',defaults:{'desktop:windows':key('Comma')}},
  {id:'page.extra',defaults:{}},
  {id:'fixed.save',defaults:{},fixed:[key('KeyS')]}
];
const set=(id,binding)=>({type:'set',id,binding});
const operations = [
  ['edit','current',{type:'reset-all'}], ['get',catalog], ['get',catalog],
  ['edit','old',set('page.close',null)], ['edit','current',set('unknown.id',null)],
  ['edit','current',set('page.close',key('KeyS'))], ['edit','current',set('page.close',key('Comma'))],
  ['edit','current',set('page.close',key('KeyJ',['primary','shift','primary'],'KeyK'))],
  ['edit','current',set('page.extra',key('KeyK',['control','shift']))],
  ['edit','current',set('page.extra',null)], ['edit','current',{type:'reset',id:'page.extra'}],
  ['read-file','{"schemaVersion":3,"profiles":{}}'], ['get',catalog], ['edit','current',{type:'reset-all'}],
  ['read-file','{"schemaVersion":1,"profiles":{"desktop:windows":{"page.close":{"code":"KeyQ","secondCode":"KeyR","modifiers":[]}}}}'],
  ['get',catalog], ['read-error'], ['get',catalog], ['get',catalog],
  ['read-file','{"profiles":{"web:linux":{"dormant.key":null},"desktop:windows":{"other.dormant":{"code":"Space","modifiers":[]}}},"schemaVersion":1}'],
  ['get',catalog], ['write-error'], ['edit','current',{type:'reset-all'}],
  ['read-file',null], ['get',catalog], ['edit','current',{type:'reset-all'}],
  ['get',[...catalog,catalog[0]]], ['get',[{id:'bad.id',defaults:{'web:linux':key('KeyR',[])}}]],
  ['get',[{id:'bad.id',defaults:{'desktop:windows':key('KeyQ',[],'KeyQ')}}]],
  ['detach'], ['edit','current',{type:'reset-all'}]
];
let raw=null, unreadable=false, unwritable=false, current, old;
let events=[];
const numbered = new Map();
const store = new ShortcutPersistence({
  read(){if(unreadable)throw Error('read');return raw;},
  write(text){if(unwritable)throw Error('write');raw=text;}
},'desktop','windows',false,snapshot=>{current=snapshot;events.push(snapshot.sequence);});
function clean(snapshot) {
  if (!numbered.has(snapshot.revision)) numbered.set(snapshot.revision,snapshot.sequence);
  if (numbered.get(snapshot.revision)!==snapshot.sequence) throw Error('Revision reused');
  const {revision,...rest}=snapshot;
  return rest;
}
const expected=[];
for (const [kind,a,b] of operations) {
  events=[];
  let result=null;
  try {
    if (kind==='read-file'){raw=a;unreadable=unwritable=false;}
    if (kind==='read-error') unreadable=true;
    if (kind==='write-error') unwritable=true;
    if (kind==='get'){
      store.setDefinitions(config.parseShortcutDefinitions(a));
      const snap=await store.readCurrent();
      old ??= snap.revision;
      result=clean(snap);
    }
    if (kind==='edit'){
      const saved=await store.edit(config.parseShortcutEdit(b),a==='old'?old:current?.revision??'initial');
      result={...saved,snapshot:clean(saved.snapshot)};
    }
    if (kind==='detach'){
      store.setDefinitions(null);
      // A disappearing renderer cannot observe this last native publication.
      events=[];
    }
  } catch(error){result={error:error.message};}
  expected.push({result,events,raw:unreadable||unwritable?null:raw});
}
process.stdout.write(JSON.stringify({operations,expected}));

