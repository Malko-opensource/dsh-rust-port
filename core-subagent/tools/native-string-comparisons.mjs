import ts from 'typescript';
import {preloadChecker} from './electron-forwarding-shape.mjs';

const S=ts.SyntaxKind;
const range=n=>[n.getStart(),n.end];
function unwrap(n){
  while(ts.isParenthesizedExpression(n)||ts.isAsExpression(n)||ts.isSatisfiesExpression(n)||
        ts.isNonNullExpression(n)||ts.isTypeAssertionExpression(n))n=n.expression;
  return n;
}

function lexicalDeclaration(symbol){
  if(symbol?.declarations?.length!==1)return;
  let d=symbol.declarations[0];
  while(ts.isBindingElement(d))d=d.parent.parent;
  if(!ts.isVariableDeclaration(d)&&!ts.isParameter(d))return;
  // Ambient values may come from properties of the host global. TypeScript
  // may lower an exported namespace variable to a property read as well.
  for(let n=d;n;n=n.parent){
    if(ts.isModuleBlock(n)||n.modifiers?.some(m=>m.kind===S.DeclareKeyword)||
      ts.isVariableStatement(n)&&n.modifiers?.some(m=>m.kind===S.ExportKeyword))return;
    if(ts.isFunctionLike(n))break;
  }
  return d;
}

function enclosingPredicate(node,parameter,checker){
  let body=node;
  while(body.parent&&ts.isExpression(body.parent)&&unwrap(body.parent)===node)body=body.parent;
  let fn=body.parent;
  if(ts.isReturnStatement(fn)&&ts.isBlock(fn.parent)&&fn.parent.statements.length===1)fn=fn.parent.parent;
  if(!(ts.isFunctionDeclaration(fn)||ts.isFunctionExpression(fn)||ts.isArrowFunction(fn))||
    fn.asteriskToken||fn.modifiers?.some(m=>m.kind===S.AsyncKeyword)||fn.parameters.length!==1||
    fn.parameters[0]!==parameter||!ts.isIdentifier(parameter.name)||parameter.initializer||parameter.dotDotDotToken)return;
  const binding=ts.isFunctionDeclaration(fn)&&ts.isSourceFile(fn.parent)?fn.name:undefined;
  const named=binding&&/^[a-zA-Z_][a-zA-Z0-9_]*$/.test(binding.text)&&
    checker.getSymbolAtLocation(binding)?.declarations?.length===1;
  const alias=named?{name:binding.text,symbol:'predicate_'+binding.text,
    exported:!!fn.modifiers?.some(m=>m.kind===S.ExportKeyword)}:{};
  return {range:range(fn),parameter:parameter.name.text,...alias};
}

// A string comparison neither coerces nor invokes the operand. For a bound
// lexical identifier, later reads in this synchronous expression observe the
// same value. The caller performs the first read, retaining TDZ behavior.
export function nativeStringComparisons(file){
  const tables=[];
  let checker;
  function match(node){
    const join=node.operatorToken.kind;
    if(join!==S.BarBarToken&&join!==S.AmpersandAmpersandToken)return;
    const negative=join===S.AmpersandAmpersandToken, parts=[];
    function collect(n){
      n=unwrap(n);
      if(!ts.isBinaryExpression(n))return false;
      if(n.operatorToken.kind===join)return collect(n.left)&&collect(n.right);
      if(n.operatorToken.kind!==(negative?S.ExclamationEqualsEqualsToken:S.EqualsEqualsEqualsToken))return false;
      let key=unwrap(n.left),value=unwrap(n.right);
      if(ts.isStringLiteralLike(key))[key,value]=[value,key];
      if(!ts.isIdentifier(key)||!ts.isStringLiteralLike(value))return false;
      parts.push({key,value});
      return true;
    }
    if(!collect(node))return;
    checker??=preloadChecker(new Map([[file.fileName,file]]));
    const symbol=checker.getSymbolAtLocation(parts[0].key);
    const declaration=lexicalDeclaration(symbol);
    if(!declaration||!parts.every(p=>checker.getSymbolAtLocation(p.key)===symbol))return;
    const callable=enclosingPredicate(node,declaration,checker);
    const pos=node.getStart(), shape=negative?'noneOf':'oneOf';
    return {name:'@compare:'+pos,kind:'Comparison',comparison:shape,symbol:'compare_at_'+pos,
      ...(callable?{callable}:{}),range:range(node),entries:[...new Set(parts.map(p=>p.value.text))].map(s=>[s,null]),
      reads:[{method:shape,range:range(node),argument:range(parts[0].key)}]};
  }
  function visit(n){
    if(ts.isTypeNode(n)||ts.isWithStatement(n)||n.modifiers?.some(m=>m.kind===S.DeclareKeyword))return;
    if(ts.isBinaryExpression(n)){
      const table=match(n);
      if(table){tables.push(table);return;}
    }
    ts.forEachChild(n,visit);
  }
  visit(file);
  return tables;
}
