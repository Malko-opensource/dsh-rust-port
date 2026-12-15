import ts from 'typescript';
import {lowerArrayConsumer} from './linked-array-consumers.mjs';
import {lowerPredicateCallback} from './linked-predicate-callbacks.mjs';
import {linkedRecordConsumer} from './linked-scalar-records.mjs';
import {unsupportedScalarBody} from './scalar-functions.mjs';

const S=ts.SyntaxKind,F=ts.factory;
const simple=n=>ts.isIdentifier(n)&&/^[A-Za-z_][A-Za-z_0-9]*$/.test(n.text);
const aliasType={string:S.StringKeyword,number:S.NumberKeyword,boolean:S.BooleanKeyword};
function shapeType(type){
  if(!type)return;
  if(type.isUnion()){
    const types=new Set(type.types.map(shapeType));return types.size===1?[...types][0]:undefined;
  }
  if(type.flags & ts.TypeFlags.StringLike)return 'string';
  if(type.flags & ts.TypeFlags.NumberLike)return 'number';
  if(type.flags & ts.TypeFlags.BooleanLike)return 'boolean';
}
function annotation(p,t) {
  return F.createParameterDeclaration(undefined,undefined,p.name,undefined,F.createKeywordTypeNode(aliasType[t]));
}
function callable(n){return ts.isFunctionDeclaration(n)||ts.isArrowFunction(n)||ts.isFunctionExpression(n)||ts.isMethodDeclaration(n);}
function enclosing(n){for(let p=n.parent;p;p=p.parent)if(ts.isFunctionLike(p))return p;}
function unwrap(n){
  while(n&&(ts.isParenthesizedExpression(n)||ts.isAsExpression(n)||ts.isTypeAssertionExpression(n)||ts.isSatisfiesExpression(n)||ts.isNonNullExpression(n)))n=n.expression;
  return n;
}
function bodyExpression(n){
  if(!ts.isBlock(n))return n;
  return n.statements.length===1&&ts.isReturnStatement(n.statements[0])?n.statements[0].expression:undefined;
}
function aggregate(){
  return {type:'linked-value',rust:'super::LinkedValue',expression(n,lower,own){
    const fold=node=>{
      node=unwrap(node);
      if(ts.isObjectLiteralExpression(node)){
        const fields=[],keys=new Set();
        for(const p of node.properties){
          if(!(ts.isPropertyAssignment(p)||ts.isShorthandPropertyAssignment(p))||p.objectAssignmentInitializer||
            !(ts.isIdentifier(p.name)||ts.isStringLiteral(p.name))||!/^[A-Za-z_$][\w$]*$/.test(p.name.text)||
            keys.has(p.name.text)||p.name.text==='__proto__')return;
          const v=fold(ts.isPropertyAssignment(p)?p.initializer:p.name);if(!v)return;
          keys.add(p.name.text);fields.push('("'+p.name.text+'", '+v+')');
        }
        return 'super::LinkedValue::Object(vec!['+fields.join(', ')+'])';
      }
      if(ts.isArrayLiteralExpression(node)){
        const values=node.elements.map(fold);if(values.every(Boolean))return 'super::LinkedValue::Array(vec!['+values.join(', ')+'])';
        return;
      }
      if(node.kind===S.NullKeyword)return 'super::LinkedValue::Null';
      const v=lower(node),variant={string:'Text',number:'Number',boolean:'Boolean'}[v.type];
      if(variant)return 'super::LinkedValue::'+variant+'('+own(v)+')';
    };
    const code=fold(n);if(!code)throw unsupportedScalarBody;
    return code;
  }};
}
const composite=n=>ts.isBinaryExpression(n)||ts.isTemplateExpression(n)||ts.isConditionalExpression(n)||
  ts.isPrefixUnaryExpression(n)||ts.isObjectLiteralExpression(n)||ts.isArrayLiteralExpression(n)||
  ts.isCallExpression(n)&&ts.isPropertyAccessExpression(n.expression);

// Only already-initialized scalar bindings are input slots. No property read,
// call, getter, or short-circuited effect is hoisted into a Rust argument.
export function lowerLinkedConsumers(info,refs,selected,tryBody) {
  const {file}=info,checker=refs.checker;if(!checker)return [];
  const outcomes=[],occupied=new Set(info.moduleNames),ancestors=new Set(),finished=new Set(selected);
  for(const ref of refs.found.keys())for(let p=ref;p;p=p.parent)ancestors.add(p);
  function parameterType(name){return shapeType(checker.getTypeAtLocation(name));}
  function lexical(n,fn) {
    const p=n.parent, sym=ts.isShorthandPropertyAssignment(p)&&p.name===n?checker.getShorthandAssignmentValueSymbol(p):checker.getSymbolAtLocation(n);
    const d=sym?.valueDeclaration;
    if(!(d&&(ts.isVariableDeclaration(d)||ts.isParameter(d)||ts.isBindingElement(d))&&ts.isIdentifier(d.name)))return;
    if(ts.isParameter(d)&&d.parent===fn)return {declaration:d,type:parameterType(n)};
    if(d.pos>=n.pos||ts.isParameter(d)&&d.initializer)return;
    if(ts.isVariableDeclaration(d)&&(!d.initializer||!ts.isVariableDeclarationList(d.parent)))return;
    // A read inside its own initializer is a TDZ error.
    for(let a=n;a;a=a.parent)if(a===d)return;
    // A later assignment or a distinct closure may change the assumed type.
    // Source-local parameter narrowing is preserved by the scalar ABI.
    if(info.writes.has(d.name.text)||info.writes.has('*'))return;
    return {declaration:d,type:parameterType(n)};
  }
  function emit(n,fn,whole) {
    const root=whole?fn.body:n, cap=new Map(),invalid=Symbol(),locals=new Set(),order=[];
    if(!ancestors.has(root))return;
    if(whole){
      if(fn.typeParameters||fn.asteriskToken||fn.modifiers?.some(m=>![S.ExportKeyword,S.DefaultKeyword,S.PublicKeyword,S.PrivateKeyword,S.ProtectedKeyword,S.StaticKeyword].includes(m.kind)))return;
      for(const p of fn.parameters){
        if(!simple(p.name)||p.initializer||p.dotDotDotToken||p.questionToken||p.modifiers||p.name.text==='this')return;
        const type=parameterType(p.name);if(!type)return;
        cap.set(p.name.text,{declaration:p,type});order.push(p.name.text);
      }
    }
    function walk(x){
      if(refs.found.has(x)||ts.isTypeNode(x))return;
      if(x!==root&&ts.isFunctionLike(x))throw invalid;
      if(ts.isIdentifier(x)){
        const p=x.parent;
        if(ts.isPropertyAccessExpression(p)&&p.name===x||ts.isPropertyAssignment(p)&&p.name===x||
          ts.isVariableDeclaration(p)&&p.name===x||ts.isParameter(p)&&p.name===x)return;
        const slot=lexical(x,fn);
        if(!slot){
          const sym=ts.isShorthandPropertyAssignment(p)&&p.name===x?checker.getShorthandAssignmentValueSymbol(p):checker.getSymbolAtLocation(x);
          const decl=sym?.valueDeclaration;
          if(decl && ![S.FunctionDeclaration,S.MethodDeclaration,S.PropertyAssignment,S.BindingElement].includes(decl.kind) &&
             !(whole&&decl.pos>=fn.body.pos&&decl.end<=fn.body.end))throw invalid;
          // A locally bound intrinsic name must never fall through to the
          // scalar compiler's standard-builtin branch, including a TDZ read.
          if(decl && ['Math','Number','String','Boolean','RegExp','undefined','Infinity','NaN'].includes(x.text))throw invalid;
        }
        if(slot?.declaration){
          const d=slot.declaration;
          if(whole&&d.getStart(file)>=fn.body.getStart(file)&&d.end<=fn.body.end){locals.add(d.name.text);return;}
          if(!slot.type||!simple(x)||locals.has(x.text)||cap.has(x.text)&&(cap.get(x.text).declaration!==d||cap.get(x.text).type!==slot.type))throw invalid;
          if(!cap.has(x.text)){cap.set(x.text,slot);order.push(x.text);}
        }
      }
      ts.forEachChild(x,walk);
    }
    try{walk(root);}catch(e){if(e===invalid)return;throw e;}
    const start=n.getStart(file), name=whole?'linked_callable_at_'+start:'linked_expression_at_'+start;
    if(occupied.has(name))return;
    const params=order.map(key=>annotation(cap.get(key).declaration,cap.get(key).type));
    const expression=unwrap(whole?bodyExpression(fn.body):n);
    const object=expression&&(ts.isObjectLiteralExpression(expression)||ts.isArrayLiteralExpression(expression));
    const owner=fn.name?.getText(file)??fn.parent?.name?.getText(file)??null;
    const top=whole&&info.nodes.find(c=>c.node===fn);
    const id=top?.name??name;
    const body=F.createArrowFunction(undefined,undefined,params,undefined,undefined,root);
    const supported=tryBody({name:id,node:body,exported:!!top?.exported},object?aggregate():undefined);
    if(!supported)return;
    const d=order.map(key=>({name:key,start:cap.get(key).declaration.getStart(file),type:cap.get(key).type}));
    return {result:supported,start,end:n.end,kind:whole?(top?'declaration':'callable'):'expression',owner,
      ...(whole?{captures:d.slice(fn.parameters.length)}:{captures:d})};
  }
  function record(n,fn,whole,closed=false){
    const start=n.getStart(file), top=whole&&info.nodes.find(c=>c.node===fn);
    const name=top?.name??(whole?'linked_callable_at_':'linked_expression_at_')+start;
    if(!top&&occupied.has(name))return;
    const owner=fn.name?.getText(file)??fn.parent?.name?.getText(file)??null;
    const found=linkedRecordConsumer({info,refs,fn,node:n,whole,name,exported:!!top?.exported,owner,closed});
    if(found)found.kind=whole?(top?'declaration':'callable'):'expression';
    return found;
  }
  function visit(n) {
    if(!ancestors.has(n)||finished.has(n))return;
    if(callable(n)&&n.body){
      const out=emit(n,n,true)??record(n,n,true);if(out){outcomes.push(out);finished.add(n);return;}
    }
    const fn=enclosing(n);
    if(fn&&composite(n)){
      const out=emit(n,fn,false)??record(n,fn,false);if(out){outcomes.push(out);return;}
    }
    ts.forEachChild(n,visit);
  }
  visit(file);
  // Existing imported call sites keep their original owner, extent and ABI.
  // Fill only a complete callable whose body has no previously emitted site.
  const reserved=[...selected].map(node=>[node.getStart(file),node.end]);
  for(const fn of info.closedRecords??[]){
    const start=fn.getStart(file);
    if(outcomes.some(o=>o.start>=start&&o.start<fn.end)||reserved.some(([a,b])=>a<fn.end&&start<b))continue;
    const found=record(fn,fn,true,true);
    if(found)outcomes.push(found);
  }
  for(const out of outcomes)reserved.push([out.start,out.end??out.start+1]);
  for(const fn of info.predicateCallbacks??[]){
    const start=fn.getStart(file);
    if(occupied.has('linked_callable_at_'+start)||reserved.some(([a,b])=>a<fn.end&&start<b))continue;
    const out=lowerPredicateCallback(file,fn,checker);
    if(out){
      const consumer=lowerArrayConsumer(info,fn,out,checker);
      // A prior, larger expression may already own the array call's receiver.
      if(consumer&&!reserved.some(([a,b])=>a<consumer.end&&consumer.start<b))outcomes.push(consumer);
      outcomes.push(out);reserved.push([consumer?.start??start,consumer?.end??fn.end]);
    }
  }
  return outcomes;
}
