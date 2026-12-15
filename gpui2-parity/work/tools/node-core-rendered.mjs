import ts from 'typescript';
import {units} from './language.mjs';
import {binding} from './electron-forwarding-shape.mjs';
import {need,simple,unsupportedRender} from './node-core-rendered-types.mjs';

const K=ts.SyntaxKind;
const literal=s=>'vec!['+units(s).join(',')+']';
const value=(type,code,extra={})=>({type,code,...extra});
const optionalType='Option<&[u16]>';
const output='NativeArray<Unknown>';
export function renderedCandidate(file){
  if(file.parseDiagnostics.length||!ts.isExternalModule(file))return;
  const funcs=file.statements.filter(ts.isFunctionDeclaration);
  return funcs.length===1&&funcs[0].type&&ts.isArrayTypeNode(funcs[0].type)&&file.statements.every(s=>
    s===funcs[0]||ts.isImportDeclaration(s)&&s.importClause?.isTypeOnly&&!s.attributes||
    ts.isVariableStatement(s)&&!s.modifiers&&(s.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const)&&funcs[0];
}
function compile(file,checker,signature){
  const fn=need(renderedCandidate(file));
  need(simple(fn.name)&&fn.name.text===signature.fn&&fn.modifiers?.length===1&&fn.modifiers[0].kind===K.ExportKeyword&&
    !fn.asteriskToken&&!fn.typeParameters&&fn.body&&fn.type.getText(file)===signature.returnType);
  const env=new Map(),usedFields=new Map(),operations=new Set(),lines=[];
  function strings(n){
    if(ts.isStringLiteralLike(n))return n.text;
    need(ts.isBinaryExpression(n)&&n.operatorToken.kind===K.PlusToken);return strings(n.left)+strings(n.right);
  }
  function add(d,v){need(simple(d.name)&&checker.getSymbolAtLocation(d.name)?.declarations?.length===1);env.set(d,v);}
  for(const s of file.statements)if(ts.isVariableStatement(s))for(const d of s.declarationList.declarations){
    need(d.initializer&&!d.type&&!d.exclamationToken);add(d,value('string',literal(strings(d.initializer))));
  }
  const args=fn.parameters.map((p,i)=>{
    need(!p.modifiers&&!p.dotDotDotToken&&!p.initializer&&simple(p.name));
    const param=need(signature.params[i]),id='arg'+i;need(param.name===p.name.text);
    if(param.type==='render-record')usedFields.set(i,new Set());
    add(p,value(param.type,param.type==='string'?id+'.to_vec()':id,{param,i}));
    return id+': '+({string:'&[u16]',number:'f64','optional-string':optionalType,'render-record':'&impl Fields'+i})[param.type];
  });
  const text=v=>{
    if(v.type==='string')return v.code;
    if(v.type==='number')return 'crate::scalar_ops::number_text('+v.code+').encode_utf16().collect::<Vec<_>>()';
    need(v.type==='quoted-optional');return v.code+'.unwrap_or_else(|| '+literal('undefined')+')';
  };
  function expr(n){
    need(n);
    if(ts.isParenthesizedExpression(n))return expr(n.expression);
    if(ts.isStringLiteralLike(n))return value('string',literal(n.text),{literal:n.text});
    if(ts.isIdentifier(n))return need(env.get(binding(n,checker)));
    if(ts.isPropertyAccessExpression(n)){
      const base=expr(n.expression);need(!n.questionDotToken&&base.type==='render-record');
      const f=need(base.param.fields.find(x=>x.name===n.name.text));
      usedFields.get(base.i).add(f);return value(f.domain,base.code+'.'+f.id+'()'+(f.domain==='string'?'.0':''));
    }
    if(ts.isCallExpression(n)){
      const m=n.expression;need(!n.questionDotToken&&!n.typeArguments&&n.arguments.length===1&&ts.isPropertyAccessExpression(m)&&!m.questionDotToken&&
        ts.isIdentifier(m.expression)&&m.expression.text==='JSON'&&!binding(m.expression,checker)&&m.name.text==='stringify');
      const v=expr(n.arguments[0]);operations.add('JSON.stringify');
      if(v.type==='optional-string')return value('quoted-optional',v.code+'.map(super::quote_text)');
      need(v.type==='string');return value('string','super::quote_text(&('+v.code+'))');
    }
    if(ts.isTemplateExpression(n)){
      const parts=[literal(n.head.text)];
      for(const s of n.templateSpans)parts.push(text(expr(s.expression)),literal(s.literal.text));
      return value('string','['+parts.join(', ')+'].concat()');
    }
    if(ts.isBinaryExpression(n)&&n.operatorToken.kind===K.PlusToken){
      const a=expr(n.left),b=expr(n.right);need(a.type==='string'||b.type==='string');
      return value('string','['+text(a)+', '+text(b)+'].concat()');
    }
    if(ts.isConditionalExpression(n)){
      const c=n.condition;need(ts.isBinaryExpression(c)&&[K.EqualsEqualsEqualsToken,K.ExclamationEqualsEqualsToken].includes(c.operatorToken.kind)&&
        ts.isIdentifier(c.right)&&c.right.text==='undefined'&&!binding(c.right,checker));
      const v=expr(c.left);need(v.type==='optional-string');const yes=expr(n.whenTrue),no=expr(n.whenFalse);need(yes.type==='string'&&no.type==='string');
      return value('string','if '+v.code+(c.operatorToken.kind===K.EqualsEqualsEqualsToken?'.is_none()':'.is_some()')+' { '+yes.code+' } else { '+no.code+' }');
    }
    throw unsupportedRender;
  }
  function record(n){
    need(ts.isObjectLiteralExpression(n));
    const properties=new Map(),writes=[];
    for(const p of n.properties){
      need((ts.isPropertyAssignment(p)||ts.isShorthandPropertyAssignment(p))&&(simple(p.name)||ts.isStringLiteralLike(p.name))&&!p.objectAssignmentInitializer);
      const key=p.name.text;need(!properties.has(key)&&key!=='__proto__');
      const v=ts.isShorthandPropertyAssignment(p)?need(env.get(checker.getShorthandAssignmentValueSymbol(p)?.valueDeclaration)):expr(p.initializer);
      need(v.type==='string');properties.set(key,v);
      writes.push('o.set(WireText('+literal(key)+'), Unknown::Text(WireText('+v.code+')));');
    }
    need(signature.variants.some(fields=>fields.length===properties.size&&fields.every(f=>properties.has(f.key)&&
      (!Object.hasOwn(f,'literal')||properties.get(f.key).literal===f.literal))));
    return '{ let o = Dictionary::new(); '+writes.join(' ')+' Unknown::Object(std::rc::Rc::new(o)) }';
  }
  for(const [i,s]of fn.body.statements.entries()){
    if(i===fn.body.statements.length-1){
      need(ts.isReturnStatement(s)&&s.expression&&ts.isArrayLiteralExpression(s.expression)&&s.expression.elements.length);
      lines.push('    NativeArray::new(vec!['+s.expression.elements.map(n=>'MaybeMissing::Present('+record(n)+')').join(', ')+'])');
    }else{
      need(ts.isVariableStatement(s)&&!s.modifiers&&(s.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const);
      for(const d of s.declarationList.declarations){
        need(d.initializer&&!d.exclamationToken&&!d.type&&simple(d.name));const v=expr(d.initializer);need(v.type==='string');
        const id='v_'+d.name.text;lines.push('    let '+id+' = '+v.code+';');add(d,value('string',id+'.clone()',Object.hasOwn(v,'literal')?{literal:v.literal}:{}));
      }
    }
  }
  need(operations.size&&lines.length);
  const traits=[];
  const params=signature.params.map((p,i)=>{
    if(p.type!=='render-record')return p;
    const fields=[...usedFields.get(i)];need(fields.length);
    for(const [j,header]of ['pub trait Fields'+i,'impl Fields'+i+' for '+p.rust].entries()){
      traits.push(header+' {',...fields.map(f=>'    fn '+f.id+'(&self) -> '+(f.domain==='string'?'WireText':'f64')+
        (j?' { '+p.rust+'::'+f.id+'(self) }':';')),'}');
    }
    return {...p,fields};
  });
  const rust=['#![allow(non_snake_case, unused_parens)]','use crate::public_types::{NativeArray,Unknown,Dictionary,MaybeMissing};',
    'use crate::wire::WireText;',...traits,'pub fn f_'+fn.name.text+'('+args.join(', ')+') -> '+output+' {',...lines,'}',''].join('\n');
  return {whole:true,rust,functions:[{name:fn.name.text,type:'rendered-array',exported:true,params,calls:[]}],constants:[],
    operations:[{kind:'structured-text-array',start:fn.getStart(),end:fn.end}],rendered:{...signature,params}};
}
export function compileRenderedText(file,checker,signature){
  try{return compile(file,checker,signature);}catch(e){if(e!==unsupportedRender)throw e;}
}
export const renderedSupport=`
fn quote_text(text: &[u16]) -> Vec<u16> {
    crate::js_text::to_json(text).expect("quoted primitive string").get().encode_utf16().collect()
}
`;

// Each emitted call identifies its exporting Rust function through the bound
// import. Arguments arrive after evaluation in source order. Omitted trailing
// parameters enter the callee as undefined.
export function connectRenderedCalls(module){
  for(const [i,site]of module.consumers.entries()){
    const fn=need(module.functions.find(f=>f.name===site.export));
    const args=fn.params.slice(0,site.arity).map((p,n)=>'arg'+n+': '+({
      string:'&[u16]',number:'f64','optional-string':optionalType,'render-record':'&impl Fields'+n
    })[p.type]);
    const inputs=fn.params.map((p,n)=>n<args.length?'arg'+n:'None');
    site.rust='call_'+i+'_'+site.emittedStart;
    module.rust+='\npub fn '+site.rust+'('+args.join(', ')+') -> '+output+' {\n    f_'+fn.name+'('+inputs.join(', ')+')\n}\n';
  }
}
