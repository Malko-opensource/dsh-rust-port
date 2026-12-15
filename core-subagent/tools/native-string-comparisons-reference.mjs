import assert from 'node:assert/strict';
import ts from 'typescript';
import {units} from './language.mjs';

export function comparisonCases(file,rows){
  const wanted=new Map(rows.map(t=>[t.range.join(':'),t]));
  const cases=[],expected=[];
  function visit(node){
    if(ts.isTypeNode(node))return;
    const table=ts.isBinaryExpression(node)&&wanted.get([node.getStart(),node.end].join(':'));
    if(!table){ts.forEachChild(node,visit);return;}
    assert.equal(table.reads.length,1);
    assert.deepEqual(table.reads[0].range,table.range);
    const keys=new Set(),identifiers=[];
    function expression(n){
      if(ts.isParenthesizedExpression(n)||ts.isAsExpression(n)||ts.isTypeAssertionExpression(n)||
        ts.isSatisfiesExpression(n)||ts.isNonNullExpression(n))return expression(n.expression);
      if(ts.isIdentifier(n)){
        identifiers.push(n);
        return value=>value;
      }
      if(ts.isStringLiteralLike(n)){
        keys.add(n.text);
        return ()=>n.text;
      }
      assert(ts.isBinaryExpression(n));
      const left=expression(n.left),right=expression(n.right);
      switch(n.operatorToken.kind){
        case ts.SyntaxKind.AmpersandAmpersandToken:return key=>left(key)&&right(key);
        case ts.SyntaxKind.BarBarToken:return key=>left(key)||right(key);
        case ts.SyntaxKind.EqualsEqualsEqualsToken:return key=>left(key)===right(key);
        case ts.SyntaxKind.ExclamationEqualsEqualsToken:return key=>left(key)!==right(key);
        default:throw Error('Unexpected string comparison operator at '+file.fileName+':'+n.getStart());
      }
    }
    const original=expression(node),first=identifiers[0];
    assert(first&&identifiers.every(n=>n.text===first.text));
    assert.deepEqual(table.reads[0].argument,[first.getStart(),first.end]);
    let miss='';while(keys.has(miss))miss+='?';
    const object={valueOf(){throw Error('Unexpected coercion');},toString(){throw Error('Unexpected coercion');}};
    for(const key of new Set([...keys,miss,'\ud800','\udfff',null,undefined,0,false,Symbol(),object])){
      const result=original(key);
      assert.equal(typeof result,'boolean');
      cases.push({owner:file.fileName+'#'+table.name,key:typeof key==='string'?units(key):null});
      expected.push([result,null]);
    }
    wanted.delete(table.range.join(':'));
  }
  visit(file);
  assert.equal(wanted.size,0,'Missing original comparison');
  return {cases,expected};
}
