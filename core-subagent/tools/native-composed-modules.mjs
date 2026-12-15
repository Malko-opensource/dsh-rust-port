import ts from 'typescript';
import {preloadChecker,untyped} from './electron-forwarding-shape.mjs';
import {predicateCandidates,tryPredicateBody} from './native-predicates.mjs';

const S=ts.SyntaxKind, indexes=/^(?:0|[1-9]\d*)$/;
const nullish=3;
const domain='after original module initialization, JSON.parse data or omitted/undefined input, unmodified standard intrinsic prototypes; source body only';
const supportedKey=k=>k.isWellFormed() && k!=='__proto__' && !(indexes.test(k)&&Number(k)<4294967295);
const rs=s=>'"'+[...s].map(c=>c==='"'?'\\"':c==='\\'?'\\\\':c==='\n'?'\\n':c==='\r'?'\\r':c==='\t'?'\\t':
  c.codePointAt(0)<32?'\\u{'+c.codePointAt(0).toString(16)+'}':c).join('')+'"';
function merge(a,b) {
  const r=new Map();
  for(const [k,v] of a)if(b.has(k))r.set(k,v|b.get(k));
  return r;
}
function safeLiteral(ctx,node){
  const n=untyped(node),l=ctx.literal(n);
  if(!l)return;
  if(l.kind==='number' && l.raw===0 && ts.isPrefixUnaryExpression(n) && n.operator===S.MinusToken)return {...l,raw:-0};
  return l;
}
function scalar(ctx,l) {
  if(l.kind==='null')return 'Projection::Null';
  if(l.kind==='undefined')return 'Projection::Undefined';
  if(l.kind==='boolean')return 'Projection::Bool('+l.raw+')';
  if(l.kind==='number')return 'Projection::Number('+(Object.is(l.raw,-0)?'-0.0':String(l.raw)+'f64')+')';
  return 'Projection::Text('+ctx.units(l.raw)+')';
}
function localRead(ctx,n,facts){
  return ts.isIdentifier(n)||ts.isPropertyAccessExpression(n)||ts.isElementAccessExpression(n)?ctx.value(n,facts):undefined;
}
function booleanForm(n) {
  return ts.isPrefixUnaryExpression(n)&&n.operator===S.ExclamationToken || ts.isCallExpression(n) ||
    ts.isBinaryExpression(n)&&[S.EqualsEqualsEqualsToken,S.ExclamationEqualsEqualsToken,S.EqualsEqualsToken,
      S.ExclamationEqualsToken,S.GreaterThanToken,S.LessThanToken,S.GreaterThanEqualsToken,S.LessThanEqualsToken,S.InKeyword].includes(n.operatorToken.kind);
}
function lower(file,c,checker,parameterList=false) {
  const operations=new Set(),scalarSamples=new Set(),recordKeys=new Set();
  function condition(ctx,node,facts) {
    const n=untyped(node),literal=safeLiteral(ctx,n);
    if(literal){
      const yes=literal.kind!=='undefined'&&literal.kind!=='null'&&Boolean(literal.raw);
      return {code:String(yes),yes:facts,no:facts};
    }
    if(ts.isPrefixUnaryExpression(n)&&n.operator===S.ExclamationToken){
      const inner=condition(ctx,n.operand,facts);
      return {code:'!('+inner.code+')',yes:inner.no,no:inner.yes};
    }
    if(ts.isBinaryExpression(n)&&[S.AmpersandAmpersandToken,S.BarBarToken].includes(n.operatorToken.kind)){
      const and=n.operatorToken.kind===S.AmpersandAmpersandToken,a=condition(ctx,n.left,facts),b=condition(ctx,n.right,and?a.yes:a.no);
      return {code:'('+a.code+(and?' && ':' || ')+b.code+')',yes:and?b.yes:merge(a.yes,b.yes),no:and?merge(a.no,b.no):b.no};
    }
    if(ts.isPropertyAccessExpression(n)&&n.name.text==='length'){
      return {code:'('+ctx.numeric(n,facts)+') != 0.0',yes:facts,no:facts};
    }
    const v=localRead(ctx,n,facts);
    if(v)return {code:'truthy('+v.code+')',yes:ctx.narrow(facts,v.key,ctx.all & ~nullish),no:facts};
    return ctx.bool(n,facts);
  }
  function projection(ctx,node,facts){
    if(!node){operations.add('missing-return');return 'Projection::Undefined';}
    const n=untyped(node),l=safeLiteral(ctx,n);
    if(l){if(l.raw!==undefined)scalarSamples.add(l.raw);return scalar(ctx,l);}
    if(ts.isConditionalExpression(n)){
      operations.add('conditional');const cond=condition(ctx,n.condition,facts);
      return 'if '+cond.code+' { '+projection(ctx,n.whenTrue,cond.yes)+' } else { '+projection(ctx,n.whenFalse,cond.no)+' }';
    }
    if(ts.isBinaryExpression(n)&&[S.QuestionQuestionToken,S.BarBarToken,S.AmpersandAmpersandToken].includes(n.operatorToken.kind)){
      const left=untyped(n.left),op=n.operatorToken.kind,isNullish=op===S.QuestionQuestionToken,and=op===S.AmpersandAmpersandToken;
      operations.add(isNullish?'nullish-default':and?'and-selection':'or-selection');
      if(!isNullish&&booleanForm(left)){
        const cond=condition(ctx,left,facts),r=projection(ctx,n.right,and?cond.yes:cond.no);
        return and?'if '+cond.code+' { '+r+' } else { Projection::Bool(false) }':
          'if '+cond.code+' { Projection::Bool(true) } else { '+r+' }';
      }
      const lit=safeLiteral(ctx,left);
      if(lit){
        const isNil=lit.kind==='null'||lit.kind==='undefined',truth=!isNil&&Boolean(lit.raw);
        // Validate both sides even when the current literal selects a fixed
        // branch, so hidden dependencies cannot become a certified body.
        const r=projection(ctx,n.right,facts);return (isNullish?isNil:and?truth:!truth)?r:scalar(ctx,lit);
      }
      const v=localRead(ctx,left,facts);ctx.requireShape(v);
      const r=projection(ctx,n.right,isNullish?ctx.narrow(facts,v.key,nullish):and?ctx.narrow(facts,v.key,ctx.all&~nullish):facts);
      const useRight=isNullish?'kind_in(left, '+nullish+')':and?'truthy(left)':'!truthy(left)';
      return '{ let left = '+v.code+'; if '+useRight+' { '+r+' } else { borrowed(left) } }';
    }
    if(ts.isObjectLiteralExpression(n)){
      operations.add('new-object');
      const seen=new Set(), fields=[];
      for(const p of n.properties){
        ctx.requireShape((ts.isPropertyAssignment(p)||ts.isShorthandPropertyAssignment(p))&&!p.objectAssignmentInitializer&&
          (ts.isIdentifier(p.name)||ts.isStringLiteral(p.name))&&supportedKey(p.name.text)&&!seen.has(p.name.text));
        seen.add(p.name.text);recordKeys.add(p.name.text);
        fields.push('('+rs(p.name.text)+', '+(ts.isShorthandPropertyAssignment(p)?'borrowed('+ctx.shorthand(p).code+')':projection(ctx,p.initializer,facts))+')');
      }
      return 'Projection::Object(vec!['+fields.join(', ')+'])';
    }
    if(ts.isArrayLiteralExpression(n)){
      operations.add('new-array');
      return 'Projection::Array(vec!['+n.elements.map(e=>projection(ctx,e,facts)).join(', ')+'])';
    }
    if(ts.isPropertyAccessExpression(n)&&n.name.text==='length'){
      operations.add('guarded-length');return 'Projection::Number('+ctx.numeric(n,facts)+')';
    }
    const v=localRead(ctx,n,facts);
    if(v){if(!ts.isIdentifier(n))operations.add('property-read');return 'borrowed('+v.code+')';}
    ctx.requireShape(booleanForm(n));return 'Projection::Bool('+ctx.bool(n,facts).code+')';
  }
  function guarded(ctx,n,facts){
    // Number/String equality on a length requires a real array/string guard.
    if(!ts.isBinaryExpression(n)||![S.EqualsEqualsEqualsToken,S.ExclamationEqualsEqualsToken].includes(n.operatorToken.kind))return;
    const l=untyped(n.left),r=untyped(n.right);
    const length=x=>ts.isPropertyAccessExpression(x)&&!x.questionDotToken&&x.name.text==='length';
    if((length(l)&&ctx.literal(r)?.kind==='number')||(length(r)&&ctx.literal(l)?.kind==='number')){
      operations.add('guarded-length');
      return {code:'(('+ctx.numeric(l,facts)+') '+(n.operatorToken.kind===S.EqualsEqualsEqualsToken?'==':'!=')+' ('+ctx.numeric(r,facts)+'))',yes:facts,no:facts};
    }
  }
  const result=tryPredicateBody(file,c,checker,{boolean:guarded,condition(ctx,n,f){operations.add('early-return');return condition(ctx,n,f);},
    result:projection,parameterList,resultType:parameterList?"Projection<'a>":"Projection<'_>"});
  if(!result)return;
  // A plain input or constant return alone is not the measured consumer. In
  // particular this rule never reclassifies a pure boolean predicate as data.
  if(!operations.size)return;
  const {code,...fn}=result;
  return {code,fn:{...fn,domain,operations:[...operations].sort(),fields:[...new Set([...fn.fields,...recordKeys])].sort(),
    literals:[...new Set([...fn.literals,...scalarSamples])]}};
}

const support=`pub use crate::predicate_consumers::Projection;
use crate::native_predicates::{PredicateError,kind_in,text_is,field,required_field,every};
use crate::wire::JsonKind;
use crate::wire_json::JsonRef;

fn borrowed(value:Option<JsonRef<'_>>) -> Projection<'_> {
    value.map_or(Projection::Undefined,Projection::Borrowed)
}
fn truthy(value:Option<JsonRef<'_>>) -> bool {
    match value.map(JsonRef::kind) {
        None | Some(JsonKind::Null) => false,
        Some(JsonKind::Bool) => value.and_then(JsonRef::boolean)==Some(true),
        Some(JsonKind::Text) => value.and_then(JsonRef::text).is_some_and(|s| !s.0.is_empty()),
        Some(JsonKind::Number) => value.and_then(JsonRef::number).is_some_and(|n| n!=0.0 && !n.is_nan()),
        Some(JsonKind::Array | JsonKind::Object) => true,
    }
}
`;
export function nativeValueBodies(sources,{eligible=sources,occupied=new Map(),parameterList=false}={}){
  const files=new Map(),modules=new Map();
  const coverage={filesScanned:0,unaryDeclarations:0,supported:0,duplicates:0,emitted:0,filesEmitted:0,operations:{}};
  for(const p of eligible.keys()){
    if(!p.endsWith('.ts')||p.endsWith('.d.ts')||!sources.has(p))continue;
    const f=ts.createSourceFile(p,sources.get(p).toString(),ts.ScriptTarget.Latest,true);
    if(ts.isExternalModule(f)&&!f.parseDiagnostics.length)files.set(p,f);
  }
  const checker=preloadChecker(files);
  for(const [p,file]of files){
    coverage.filesScanned++;const functions=[],codes=[];
    for(const c of predicateCandidates(file)){
      if(parameterList?c.fn.parameters.length<2:c.fn.parameters.length!==1)continue;
      coverage.unaryDeclarations++;
      const out=lower(file,c,checker,parameterList);if(!out)continue;
      coverage.supported++;
      if(occupied.get(p)?.has(c.name)){coverage.duplicates++;continue;}
      functions.push(out.fn);codes.push(out.code);coverage.emitted++;
      for(const op of out.fn.operations)coverage.operations[op]=(coverage.operations[op]??0)+1;
    }
    if(functions.length)modules.set(p,{functions,rust:'#![allow(non_snake_case,unused_parens,unused_variables)]\nuse super::*;\n\n'+codes.join('\n\n')+'\n'});
  }
  coverage.filesEmitted=modules.size;
  if(parameterList){coverage.multiParameterDeclarations=coverage.unaryDeclarations;delete coverage.unaryDeclarations;}
  return {modules,support,coverage};
}
