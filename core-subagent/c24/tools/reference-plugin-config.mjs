import assert from 'node:assert/strict';
import {isDeepStrictEqual} from 'node:util';
import {evaluateDeclarations} from './reference-declarations.mjs';
import { posix } from 'node:path';
import { createContext, runInContext } from 'node:vm';
import ts from 'typescript';
import { referenceBytes } from './reference-values.mjs';

const upstream = 'vendor/schemastery/src/index.ts';
const compile = source => ts.transpileModule(source,{compilerOptions:{
  module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,moduleDetection:ts.ModuleDetectionKind.Legacy
}}).outputText;

export function pinnedSchemaLibrary(adapted, context) {
  const refs=new Map(adapted.map(entry=>[entry.path,entry])), modules=new Map();
  function load(path) {
    if (modules.has(path)) return modules.get(path);
    if (path!==upstream && !path.startsWith('vendor/cosmokit/src/')) throw Error('Unexpected schema reference module: '+path);
    const entry=refs.get(path);
    if (!entry) throw Error('Missing schema reference module: '+path);
    const source=referenceBytes(entry).toString('utf8');
    const init=runInContext('(function(exports,require){'+compile(source)+'\n})',context,{filename:path});
    const exports={}; modules.set(path,exports);
    init(exports, name=>load(name==='@deepseek-ai/cosmokit'?'vendor/cosmokit/src/index.ts':posix.join(posix.dirname(path),name)));
    return exports;
  }
  return load(upstream).default;
}

function original(row, decl, Schema, context, resolve, adapted, read=referenceBytes) {
  const tree=ts.createSourceFile(row.path,read(row).toString('utf8'),ts.ScriptTarget.Latest,true);
  let expr, constants=[];
  for (const node of tree.statements) {
    if (ts.isVariableStatement(node)) for (const d of node.declarationList.declarations) {
      if (decl.constants.includes(d.name.text)) constants.push('const '+d.getText(tree)+';');
      if (d.name.text===decl.owner) expr=d.initializer;
    }
    if (ts.isClassDeclaration(node) && node.name?.text+'.Config'===decl.owner) {
      expr=node.members.find(p=>ts.isPropertyDeclaration(p) && p.name.getText(tree)==='Config')?.initializer;
    }
  }
  if (!expr || constants.length!==decl.constants.length) throw Error('Missing pinned schema expression: '+row.path+'::'+decl.owner);
  const js=compile([...constants,'const original = '+expr.getText(tree)+';'].join('\n'));
  const imports=decl.fieldInputs?.flatMap(input=>input.names)??decl.importedValues?.names??decl.themeImports??[];
  let inputValues=[];
  if (decl.fieldInputs) {
    for (const input of decl.fieldInputs) {
      // Execute the unchanged pure dependency, in an isolated context. The
      // manifest pins the original module byte-for-byte. Only Schemastery
      // may satisfy a value import, and values keep their original identity.
      const init=runInContext('(function(exports,require){'+compile(read(input).toString('utf8'))+'\n})',context,{filename:input.path});
      const exports={};
      init(exports,name=>{ assert.equal(name,'@deepseek-ai/schemastery'); return {__esModule:true,default:Schema}; });
      for (const [,name] of input.names) {
        assert.ok(Object.hasOwn(exports,name),input.path+'::'+name);
        inputValues.push(exports[name]);
      }
    }
  } else if (imports.length) {
    const settings=createContext({z:Schema});
    const path=decl.importedValues?.source??'packages/client/ui-theme/src/theme-settings.ts';
    evaluateDeclarations(adapted,{[path]:decl.importedValues ? imports.map(([,name])=>name) : decl.themeInputs},settings);
    inputValues=runInContext('['+imports.map(([,name])=>name).join(',')+']',settings);
  }
  const factory=runInContext('(function('+[decl.binding,...decl.refs.map(r=>r.local),...imports.map(([local])=>local)].join(',')+'){'+js+'\nreturn original;})',context,{filename:row.path});
  return factory(Schema,...decl.refs.map(r=>resolve(r.path,r.owner)),...inputValues);
}

export function pinnedFieldConfig(row, adapted, read=referenceBytes) {
  const decl=row.declarations.find(d=>d.owner==='Config'&&d.fieldInputs?.length);
  assert.ok(decl&&!decl.refs.length,row.path);
  const context=createContext({console,isDeepStrictEqual});
  const validate=original(row,decl,pinnedSchemaLibrary(adapted,context),context,undefined,adapted,read);
  const clone=runInContext('(value=>JSON.parse(JSON.stringify(value)))',context);
  return input=>validate(input===undefined?undefined:clone(input));
}

function example(node) {
  switch(node.type) {
    case 'object': return Object.fromEntries(Object.entries(node.dict).map(([k,v])=>[k,example(v)]));
    case 'dict': return {field:example(node.inner)};
    case 'array': return [example(node.inner)];
    case 'union': return node.list.length ? example(node.list[0]) : null;
    case 'const': return node.value;
    case 'boolean': return true;
    case 'number': return node.meta.min ?? 0;
    case 'string': return 'a'.repeat(Math.max(0,Math.min(64,Math.ceil(node.meta.min ?? 1))));
    default: return null;
  }
}

function cases(node) {
  const out=new Map();
  const add=v=>out.set(JSON.stringify(v),v);
  for (const input of [undefined,null,{},[],false,2,'text',example(node),{extra:'untouched'},
    JSON.parse('{"__proto__":"own","constructor":17,"toString":"property"}')]) add(input);
  function at(child, wrap) {
    for (const value of [null,{},[],false,2,'😀',example(child)]) add(wrap(value));
    if (Object.hasOwn(child.meta,'default')) add(wrap(child.meta.default));
    if (child.type==='union') for (const option of child.list) add(wrap(example(option)));
    if (child.type==='string' && child.meta.pattern) for (const v of ['en','ko-KR','x','abcdefgh-US','abcdefghi-US',
      'en-','ko-KR\n','한글','https://example.test/','http://example.test/','https://example.test',
      'https://a\u0085b/','https://a\ufeffb/','https://a\u2028b/','https://😀/']) add(wrap(v));
    if (child.type==='number') for (const v of [0,-1,1,0.5,1e-7,child.meta.min,child.meta.max,child.meta.step]) {
      if (Number.isFinite(v)) for (const delta of [-1,0,1]) add(wrap(v+delta));
    }
    if (child.type==='object') {
      const base=example(child);
      for (const [key,field] of Object.entries(child.dict)) {
        const absent={...base}; delete absent[key]; add(wrap(absent));
        at(field, v=>wrap({...base,[key]:v}));
      }
    }
    if (child.type==='array') at(child.inner,v=>wrap([v]));
    if (child.type==='dict') at(child.inner,v=>wrap({sample:v}));
  }
  at(node,x=>x);
  return out.values();
}

export function comparePluginConfigs(rows, adapted, run, synced=false) {
  const context=createContext({console,isDeepStrictEqual});
  if (synced) evaluateDeclarations(adapted,{'packages/client/modules/src/config-projection.ts':[
    'isReference','isRecord','part','stripSecrets','collect','topFields','hasSyncedFields','syncedValues'
  ]},context);
  const clone=runInContext('(value => JSON.parse(JSON.stringify(value)))',context);
  const Schema=pinnedSchemaLibrary(adapted,context);
  const sources=new Map(rows.map(row=>[row.path,row])), prepared=new Map();
  function resolve(path,owner) {
    const key=JSON.stringify([path,owner]);
    if (!prepared.has(key)) {
      const row=sources.get(path), decl=row?.declarations.find(d=>d.owner===owner);
      if (!decl) throw Error('Missing pinned schema dependency: '+key);
      prepared.set(key,original(row,decl,Schema,context,resolve,adapted));
    }
    return prepared.get(key);
  }
  let declarations=0, count=0;
  const requests=[], expected=[];
  for (const row of rows) for (const decl of row.declarations) {
    if (synced && !decl.project) continue;
    const source=resolve(row.path,decl.owner);
    declarations++;
    for (const input of cases(source)) {
      requests.push({path:row.path,owner:decl.owner,input,synced});
      try {
        const effective=source(input===undefined?undefined:clone(input));
        const value=synced ? context.syncedValues(source,effective,row.path) : effective;
        expected.push(value===undefined?{missing:true}:{value:JSON.parse(JSON.stringify(value))});
      } catch (error) { expected.push({error:error.message}); }
    }
  }
  const result=run(requests);
  assert.equal(result.length,expected.length,'configuration comparison count');
  for (const [i,want] of expected.entries()) {
    assert.deepEqual(result[i],want,JSON.stringify(requests[i]));
    count++;
  }
  return {files:rows.length,declarations,cases:count};
}
