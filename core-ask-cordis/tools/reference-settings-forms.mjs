import assert from 'node:assert/strict';
import {createContext,runInContext} from 'node:vm';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {pinnedSchemaLibrary} from './reference-plugin-config.mjs';
import {settingsOwner,settingsRedaction} from './settings-form.mjs';

export async function compareSettingsForms(adapted,run) {
  const ctx=createContext({Service:class {},FiberState:{ACTIVE:1},structuredClone});
  ctx.z=pinnedSchemaLibrary(adapted,ctx);
  evaluateDeclarations(adapted,{
    [settingsRedaction]:['isRecord','walk','redactSecrets'],
    'packages/settings/settings/src/schema.ts':['plainSchema','volatileForm','isExpression','projectForm','isVolatilePath'],
    [settingsOwner]:['SettingsConflictError','isPlainObject','applyPathOp','describeRejected','cloneJsonShaped','mergeLayers','member','SettingsForms'],
  },ctx);
  const schemas=runInContext('(()=>{'+
    'const str=z.string(), secret=z.string().role("secret");'+
    'const inner=z.object({token:secret,visible:str});'+
    'const root=z.object({ordinary:str, nested:z.object({fixed:str,live:str.volatile()}),'+
      'list:z.array(inner).default([{token:"default secret",visible:"default"}]).volatile(),'+
      'map:z.dict(inner).volatile(), token:secret.default("hidden").required().volatile()});'+
    'return [root,z.union([z.array(secret),z.array(secret)]),z.intersect([inner,z.object({token:secret})]),'+
      'z.transform(inner, x=>x),z.array(secret),z.dict(secret),inner,secret,z.string(),new z({type:"union"})];})()',ctx);
  const flat=runInContext('(function unpack(n){const r={type:n.type,meta:n.meta};'+
    'if(n.dict)r.dict=Object.fromEntries(Object.entries(n.dict).map(([k,v])=>[k,unpack(v)]));'+
    'if(n.inner)r.inner=unpack(n.inner);if(n.list)r.list=n.list.map(unpack);if(n.sKey)r.sKey=unpack(n.sKey);'+
    'if(n.value!==undefined)r.value=n.value;return r;})',ctx);
  // The reference calls the owning class methods; only the loader/editor transaction
  // boundary is supplied. No profile file or network service is used by this unit.
  const original=runInContext('(async function(s,input){const r=JSON.parse(input);'+
    'if(r.action==="redact")return redactSecrets(s,r.value);'+
    'if(r.action==="form"){const f=volatileForm(s);return {value:f?unpackForm(f):null};}'+
    'const entry={options:{id:"sample"},fiber:{state:1,runtime:{Config:s}}};let written;'+
    'const forms=Object.create(SettingsForms.prototype);forms.describe=()=>[{ns:"sample",revision:0}];'+
    'forms.ownerContext={configEditor:{entries:()=>[entry],edit:async(entry,write)=>{written=write(r.raw,r.base);}}};'+
    'try{await forms[r.action]("sample",r.change,0);return {value:written};}catch(error){return {error:error.message};}})',ctx);
  ctx.unpackForm=flat;
  const requests=[],expected=[];
  const add=async(index,request)=>{
    const schema=schemas[index];
    requests.push({...request,schema:flat(schema)});
    expected.push(JSON.parse(JSON.stringify(await original(schema,JSON.stringify(request)))));
  };
  for(let index=0;index<schemas.length;index++) {
    for(const value of [undefined,null,false,'value',{},[],['secret',null],{token:null,visible:'yes',extra:1},
      {map:{'10':{token:'ten'},'2':{token:null},a:{}},list:[{token:'inside'},{}],token:'top'}]) {
      await add(index,{action:'redact',value});
    }
    // Compare representable form structures. Callback-bearing transforms are not executable native schemas.
    if(index!==3)await add(index,{action:'form'});
  }
  const raw={ordinary:'keep',nested:{fixed:'keep',live:'custom'},list:[{token:'saved',visible:'old'}],token:'saved'};
  const base={ordinary:'base',nested:{fixed:'inherited',live:'inherited'},list:[]};
  for(const action of ['update','replace']) {
    for(const change of [{},{nested:{live:'next'}},{token:null},{ordinary:'changed'},['bad-root']])
      await add(0,{action,raw,base,change});
  }
  const set=(path,value)=>({op:'set',path,value}),unset=path=>({op:'unset',path});
  for(const change of [
    [],[set(['list','0','visible'],'new')],[set(['list','1'],{visible:'appended'}),unset(['list','0'])],
    [set(['list','01'],1)],[set(['list','-1'],1)],[set(['list','2'],1)],[unset(['list','1'])],
    [set(['list','1','visible'],2)],[unset(['nested','live'])],[unset(['token'])],
    [set([],[])],[set([],{nested:{live:'all'}})],[unset([])],
    [set(['ordinary'],1)],[set(['nested','fixed'],1)],[set(['map','new','visible'],'new')]
  ])await add(0,{action:'mutate',raw,base,change});
  await add(0,{action:'mutate',raw:{ordinary:'keep'},base:{},change:[set(['list','0','visible'],'default edited')]});
  await add(0,{action:'replace',raw,base:{nested:{__jsExpr:'scope.value'}},change:{}});
  await add(8,{action:'mutate',raw:{},base:{},change:[]});
  const actual=await run(requests);
  assert.equal(actual.length,expected.length);
  for(let i=0;i<expected.length;i++)assert.deepStrictEqual(actual[i],expected[i],'settings form case '+i);
  return {cases:requests.length,schemas:schemas.length};
}
