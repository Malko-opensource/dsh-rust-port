import assert from 'node:assert/strict';
import ts from 'typescript';
import {comparisonCases} from './native-string-comparisons-reference.mjs';
import {units} from './language.mjs';
import {nativeStringLookups,iconTableContract,lookupProbe} from './native-string-lookups.mjs';

export function verifyStringLookups(manifest,tracked,sourceBytes,read){
  const rows=manifest.stringLookupRows;
  const sources=new Map(rows.map(r=>[r.path,sourceBytes(r)]));
  const inline=Object.hasOwn(manifest.stringLookupCoverage,'inlineReads');
  const comparisons=Object.hasOwn(manifest.stringLookupCoverage,'comparisonReads');
  const result=nativeStringLookups(sources,tracked,{inline,comparisons});
  assert.deepEqual(result.rows,rows.map(({source,...r})=>r));
  assert.deepEqual(result.coverage,manifest.stringLookupCoverage);
  for(const [target,code] of result.files)assert.equal(read(target).toString(),code);
  assert.equal(read('runtime/examples/string_lookups.rs').toString(),lookupProbe(rows));
  const icon=rows.find(r=>r.path==='packages/boot/app-boot/src/package-meta.ts');
  assert.equal(read('runtime/src/package_icon_policy.rs').toString(),iconTableContract(icon,sources.get(icon.path)));
  return result.coverage;
}

// Read original literal syntax directly and invoke JavaScript Map, Set and
// Array methods. Keys on the wire are u16 arrays, including lone surrogates.
export function stringLookupCases(rows,sourceBytes){
  const cases=[],expected=[];
  const unwrap=node=>{
    while(ts.isParenthesizedExpression(node)||ts.isAsExpression(node)||ts.isSatisfiesExpression(node))node=node.expression;
    return node;
  };
  function str(node){assert(ts.isStringLiteralLike(unwrap(node)));return unwrap(node).text;}
  for(const row of rows){
    const tree=ts.createSourceFile(row.path,sourceBytes(row).toString(),ts.ScriptTarget.Latest,true);
    const calls=new Map();
    function indexCalls(node){
      if(ts.isCallExpression(node))calls.set(node.getStart(tree),node);
      ts.forEachChild(node,indexCalls);
    }
    if(row.tables.some(t=>t.inline))indexCalls(tree);
    const comparisons=row.tables.filter(t=>t.comparison);
    if(comparisons.length){
      const reference=comparisonCases(tree,comparisons);
      cases.push(...reference.cases);expected.push(...reference.expected);
    }
    for(const table of row.tables){
      if(table.comparison)continue;
      let init;
      if(table.inline){
        const [read]=table.reads;
        const call=calls.get(read.range[0]);
        assert(call&&call.end===read.range[1]&&!call.questionDotToken);
        assert.equal(table.reads.length,1);
        assert(ts.isPropertyAccessExpression(call.expression)&&!call.expression.questionDotToken);
        assert.equal(call.expression.name.text,'includes');
        assert.equal(call.arguments.length,1);
        assert(!ts.isSpreadElement(call.arguments[0]));
        assert.deepEqual(read.argument,[call.arguments[0].getStart(tree),call.arguments[0].end]);
        init=unwrap(call.expression.expression);
        assert.deepEqual(table.range,[init.getStart(tree),init.end]);
        assert(ts.isArrayLiteralExpression(init));
      }else{
        const declaration=tree.statements.filter(ts.isVariableStatement).flatMap(s=>[...s.declarationList.declarations])
          .find(s=>s.getStart()===table.range[0]&&s.end===table.range[1]);
        assert.equal(declaration.name.getText(),table.name);
        init=unwrap(declaration.initializer);
      }
      const literal=ts.isNewExpression(init)?unwrap(init.arguments[0]):init;
      assert(ts.isArrayLiteralExpression(literal));
      const owner=row.path+'#'+table.name;
      const kind=ts.isNewExpression(init)?init.expression.text:'Array';
      const data=kind==='Map'?new Map(literal.elements.map(e=>unwrap(e).elements.map(str))):
        kind==='Set'?new Set(literal.elements.map(str)):literal.elements.map(str);
      const keys=kind==='Map'?[...data.keys()]:[...data];
      let missing='';while(keys.includes(missing))missing+='?';
      for(const key of new Set([...keys,missing,'\ud800','\udfff',undefined])){
        const value=kind==='Map'?data.get(key):undefined;
        cases.push({owner,key:key===undefined?null:units(key)});
        expected.push([kind==='Array'?data.includes(key):data.has(key),value===undefined?null:units(value)]);
      }
    }
  }
  return {cases,expected};
}
