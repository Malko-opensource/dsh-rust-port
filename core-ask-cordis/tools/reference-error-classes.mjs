import assert from 'node:assert/strict';
import {runInContext,createContext} from 'node:vm';
import ts from 'typescript';
import {referenceBytes} from './reference-values.mjs';
import {harnessPath} from './error-classes.mjs';

function sourceClass(tree,name) {
  const node=tree.statements.find(n=>ts.isClassDeclaration(n)&&n.name?.text===name);
  assert.ok(node,'missing original class '+name);
  const js=ts.transpileModule(node.getText(tree).replace(/^export\s+/,''),{
    compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None,moduleDetection:ts.ModuleDetectionKind.Legacy,useDefineForClassFields:true},
  }).outputText;
  return {js,name,base:node.heritageClauses.find(c=>c.token===ts.SyntaxKind.ExtendsKeyword).types[0].expression.getText(tree)};
}

export function compareErrorClasses(rows,run) {
  const trees=new Map(rows.map(row=>[row.path,ts.createSourceFile(row.path,referenceBytes(row).toString('utf8'),ts.ScriptTarget.Latest,true)]));
  const catalog=new Map(rows.map(r=>[r.path,new Map(r.classes.map(c=>[c.name,c]))]));
  function realm() {
    const context=createContext({}), constructors=new Map();
    const intrinsic=runInContext('Error',context);
    function resolve(path,name) {
      const key=path+'\0'+name;
      if(constructors.has(key))return constructors.get(key);
      const original=sourceClass(trees.get(path),name), data=catalog.get(path)?.get(name);
      const parentName=data?.parents?.at(-1)??data?.base??original.base;
      const baseOwner=data?.parents?.length?path:data?.baseOwner??
        (parentName==='HarnessError'?harnessPath:parentName==='Error'?undefined:path);
      context.originalParent=baseOwner?resolve(baseOwner,parentName):intrinsic;
      // The lexical extends identifier may alias the real owner. Evaluate the
      // class with that exact canonical object, including the builtin Error.
      const ctor=runInContext('('+original.base+' => {'+original.js+'\nreturn '+original.name+';})(originalParent)',context);
      constructors.set(key,ctor);
      return ctor;
    }
    return {context,intrinsic,constructors,resolve};
  }
  const {context,intrinsic,constructors,resolve}=realm(), another=realm();
  const harness=resolve(harnessPath,'HarnessError');
  const inputs=[], expected=[];
  for (const row of rows) for(const c of row.classes) {
    const Ctor=resolve(row.path,c.name), foreign=another.resolve(row.path,c.name);
    const chain=[];
    for(let base=Object.getPrototypeOf(Ctor);base&&base!==Function.prototype;base=Object.getPrototypeOf(base)){
      if(base===intrinsic){chain.push(['','Error']);break;}
      const canonical=[...constructors].find(([,value])=>value===base);
      assert.ok(canonical,'unregistered original parent of '+c.name);
      chain.push(canonical[0].split('\0'));
    }
    const rounds=Math.max(4,...c.args.map(a=>a.choices?.length??0));
    for(let i=0;i<rounds;i++) {
      const strings=[];
      const cause={marker:i};
      const mode=i%4;
      const options=[undefined,{cause},{cause:undefined},{}][mode];
      const args=c.args.map((arg,n)=>{
        if(arg.kind==='options') return options;
        if(c.implicit && i===0) return undefined;
        const value=arg.choices?.[i%arg.choices.length]??['','한글😀','\ud800','x\0\udfff'][((i+n)%4)];
        strings.push(value);
        return value;
      });
      const error=new Ctor(...args);
      const ownCause=Object.hasOwn(error,'cause');
      const causeKind=ownCause?(error.cause===undefined?'undefined':'identity'):'absent';
      if(causeKind==='identity') assert.equal(error.cause,cause);
      const fields=Object.keys(error).map(key=>error[key]===undefined?[key]:[key,error[key]]);
      inputs.push({path:row.path,class:c.name,strings,cause:mode,parents:c.parents??[]});
      expected.push({chain,bindings:[error.constructor===Ctor,Ctor===resolve(row.path,c.name),Ctor===foreign,error instanceof foreign],ownMessage:Object.hasOwn(error,'message'),parents:(c.parents??[]).filter(name=>{let proto=Object.getPrototypeOf(error);while(proto){if(proto.constructor.name===name)return true;proto=Object.getPrototypeOf(proto);}return false;}),name:error.name,message:error.message,text:String(error),harness:error instanceof harness,fields,cause:causeKind});
    }
  }
  const [actual,codeLists]=run(inputs);
  const expectedLists=[];
  for(const row of rows) for(const name of row.tuples) {
    const tree=trees.get(row.path);
    const stmt=tree.statements.find(s=>ts.isVariableStatement(s)&&s.declarationList.declarations.some(d=>d.name.getText(tree)===name));
    const original=ts.transpileModule(stmt.getText(tree).replace(/^export\s+/,''),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None,moduleDetection:ts.ModuleDetectionKind.Legacy}}).outputText;
    expectedLists.push([row.path,name,Array.from(runInContext('(()=>{'+original+';return '+name+'})()',context))]);
  }
  assert.deepEqual(codeLists,expectedLists);
  assert.equal(actual.length,expected.length);
  for (const [i,entry] of expected.entries()) {
    assert.deepEqual(actual[i],entry,inputs[i].path+'::'+inputs[i].class+' #'+i);
  }
  return {files:rows.length,constructors:rows.reduce((n,r)=>n+r.classes.length,0),cases:inputs.length};
}
