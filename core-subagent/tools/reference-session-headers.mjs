import assert from 'node:assert/strict';
import {createContext, runInContext} from 'node:vm';
import {isAbsolute} from 'node:path';
import ts from 'typescript';
import {referenceBytes} from './reference-values.mjs';
import {formatRoot,releaseRoot,assembly} from './session-header-catalog.mjs';

// Each declaration runs in its original module's lexical scope, in the same
// realm as JSON.parse and the other modules. Only exports cross that boundary.
const core='packages/core/session/src/';
const groups=[
  ['packages/util/brand/src/index.ts','brandNumber'],
  ['packages/util/values/src/index.ts','hasIntrinsicConstructor isIntrinsicObjectPrototype hasPlainArrayPrototype hasPlainObjectPrototype enumerableStringKeys walkJsonValue snapshotJsonValue deepFreeze'],
  [core+'types.ts','SESSION_FORMAT_VERSION SessionLogOffset'],
  [core+'surface.ts','createFoldState SurfaceManager'],
  [core+'validation.ts','validateSessionHeader validateRestoredSessionHeader acceptSeedEvents isInheritedSeedMarker validateInheritedCut checkSessionLog validateSessionLog'],
  [formatRoot+'error.ts','SessionFormatError SessionFormatUnsupportedMigrationError'],
  [formatRoot+'json.ts','isSessionFormatJsonObject sessionFormatCount sessionFormatSafeInteger sessionFormatVersion inspectSessionFormatVersion snapshotSessionFormatJson snapshotSessionFormatHeader'],
  [formatRoot+'chain.ts','defineSessionFormatMigration createSessionFormatChain CompiledSessionFormatChain throwUnsupportedRefusal'],
  [formatRoot+'catalog.ts','createSessionFormatCatalog malformed'],
  [releaseRoot(0)+'validation-helpers.ts','releasedV0Record assertReleasedV0Keys'],
  [releaseRoot(0)+'validation.ts','HEADER_REQUIRED HEADER_OPTIONAL assertReleasedSessionFormatHeader assertReleasedV1Header'],
  [releaseRoot(1)+'validation.ts','HEADER_REQUIRED HEADER_OPTIONAL releasedV2Record assertReleasedV2Keys assertReleasedV2Header'],
  [releaseRoot(2)+'validation.ts','assertReleasedV3Header'],
  [releaseRoot(3)+'validation.ts','assertReleasedV4Header'],
  [releaseRoot(0)+'codec.ts','PHYSICAL_HEADER_REQUIRED PHYSICAL_HEADER_OPTIONAL releasedV0SessionFormatCodec releasedV1SessionFormatCodec createReleasedCodec decodeHeader decodePhysicalHeader'],
  [releaseRoot(1)+'codec.ts','HEADER_REQUIRED HEADER_OPTIONAL releasedV2SessionFormatCodec decodePhysicalHeader jsonRecord exactKeys'],
  [releaseRoot(2)+'codec.ts','releasedV3SessionFormatCodec v2PhysicalHeader'],
  [releaseRoot(3)+'codec.ts','releasedV4SessionFormatCodec splitSideOrigin physicalV2'],
  ...Array.from({length:4},(_,v)=>[releaseRoot(v)+'migration.ts',(v===0?'assertHeaderVersion ':'')+'sessionFormatV'+v+'ToV'+(v+1)]),
  ['packages/session/session-format-catalog/src/current.ts','validateInstalledCurrentSessionHeader'],
  [assembly,'sessionFormatCatalogOptions sessionFormatCatalog'],
];
export const headerReferencePaths=groups.map(([path])=>path);

function loadCatalog(inputs) {
  const context=createContext({AbortSignal,isAbsolute});
  for(const [path,group] of groups) {
    const names=new Set(group.split(' ')), exports=[], code=[];
    const source=referenceBytes(inputs.find(i=>i.path===path)).toString();
    const tree=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true);
    for(const item of tree.statements) {
      if(!ts.isVariableStatement(item) && !ts.isFunctionDeclaration(item) && !ts.isClassDeclaration(item)) continue;
      const name=ts.isVariableStatement(item)?item.declarationList.declarations[0].name.text:item.name?.text;
      if(!names.delete(name)) continue;
      code.push(item.getText(tree).replace(/^export\s+/,''));
      if(item.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)) exports.push(name);
    }
    assert.equal(names.size,0,path+' missing '+[...names].join(', '));
    const js=ts.transpileModule(code.join('\n'),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None,moduleDetection:ts.ModuleDetectionKind.Legacy}}).outputText;
    Object.assign(context,runInContext('(()=>{'+js+'\nreturn {'+exports.join(',')+'};})()',context));
  }
  return {parse:runInContext('JSON.parse',context),catalog:context.sessionFormatCatalog, guards:[context.releasedV0Record,context.assertReleasedV0Keys]};
}

export function compareReleasedHeaders(inputs,run) {
  const {parse,catalog,guards:[record,keys]}=loadCatalog(inputs);
  const documents=['null','[]','{}','{"version":-0}','{"version":5,"other":false}'];
  for(let version=0;version<=4;version++) {
    const value={type:'session',version,id:'a\ud800',createdAt:0,delegationDepth:1};
    if(version>=2) value.isSeeded=false;
    const add=fields=>documents.push(JSON.stringify({...value,...fields}));
    add({});add({agentPreset:'code',cwd:'C:\\work',parentSession:'parent',origin:'subagent'});
    add({agentPreset:'ptc',cwd:'\\\\server\\share'});add({agentPreset:'other',origin:'side'});
    add({agentPreset:null});add({cwd:'relative'});add({origin:'else'});add({parentSession:3});
    add({createdAt:2.5});add({seedLength:0});add({isSeeded:true});add({unknown:true});
    add({'01':1,'7':7,'2':2});add({'\udfff':1});add({type:'wrong'});add({id:[]});
    for (const name of ['createdAt','delegationDepth','id','type']) {
      const x={...value};delete x[name];documents.push(JSON.stringify(x),JSON.stringify({...x,unknown:true}));
    }
    documents.push(JSON.stringify(value).replace('"createdAt":0','"createdAt":-0'),
      JSON.stringify(value).replace('"createdAt":0','"createdAt":1e400'),
      JSON.stringify(value).replace('"createdAt":0','"createdAt":-0,"createdAt":0'));
  }
  const expected=documents.map(raw=>JSON.parse(JSON.stringify(catalog.readHeader(parse(raw)))));
  const stored=Array.from({length:5},(_,version)=>{
    const id='listed-'+version, cwd='C:\\work';
    const value={version,type:'session',id,cwd,createdAt:1,agentPreset:'code',delegationDepth:0};
    if(version<2) value.seedLength=0;
    else value.isSeeded=true;
    return {id,cwd,version,raw:JSON.stringify(value)};
  });
  const listed=stored.map(row=>{
    const {status,storedVersion,header}=catalog.readHeader(parse(row.raw));
    return JSON.parse(JSON.stringify({status,storedVersion,header}));
  });
  const guards=[
    [undefined,[]],['null',[]],['[]',[]],['false',[]],['"text"',[]],['{}',[]],
    ['{"x":null}', ['x','x']],['{"x":true}',[],['x']],
    ['{"01":0,"7":0,"2":0}', ['missing']],['{"2":0,"":0}',[],['2']],
    ['{"__proto__":0}', ['__proto__']],['{}',['toString']],['{}',['','a']],
    ['{"\\udfff":0}',[]], ['{}',['\ud800']],['{}',['second','first']],
  ].map(([raw,required,optional])=>({raw,required,optional,label:'header\ud800'}));
  const failures=guards.map(({raw,required,optional,label})=>{
    const value=raw===undefined?undefined:parse(raw);
    try {
      const admitted=record(value,label);
      assert.equal(admitted,value);
      keys(admitted,required,optional,label);
      return null;
    } catch(error) {
      if(error.constructor.name!=='SessionFormatError') throw error;
      return [error.constructor.name,error.message];
    }
  });
  const [actual,backends,outcomes]=run({documents,stored,guards});
  assert.deepEqual(outcomes,failures);
  assert.deepEqual(backends,[listed,listed]);
  assert.equal(actual.length,expected.length);
  for(const [i,row] of expected.entries()) {
    assert.deepEqual(actual[i],row,documents[i]);
    if(row.header) assert.deepEqual(Object.keys(actual[i].header),Object.keys(row.header),documents[i]);
  }
  return {formats:catalog.currentVersion+1,headers:documents.length,guardCases:guards.length,storedHeaders:stored.length*backends.length};
}
