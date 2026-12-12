import ts from 'typescript';
import {lowerScalarFunction,unsupportedScalarBody} from './scalar-functions.mjs';
const S=ts.SyntaxKind,F=ts.factory;
const scalar=n=>({[S.StringKeyword]:'string',[S.NumberKeyword]:'number',[S.BooleanKeyword]:'boolean'})[n?.kind];
const rust={string:'Vec<u16>',number:'f64',boolean:'bool'};
const input={...rust,string:'&[u16]'};
const need=v=>{if(!v)throw unsupportedScalarBody;return v;};
const normal=n=>!n.modifiers?.some(m=>m.kind!==S.ExportKeyword);
function array(t,globals){
  if(t&&ts.isTypeOperatorNode(t)&&t.operator===S.ReadonlyKeyword)t=t.type;
  if(t&&ts.isArrayTypeNode(t))return scalar(t.elementType);
  if(t&&ts.isTypeReferenceNode(t)&&ts.isIdentifier(t.typeName)&&!globals.has(t.typeName.text)&&
    ['Array','ReadonlyArray'].includes(t.typeName.text)&&t.typeArguments?.length===1)return scalar(t.typeArguments[0]);
}
// Dense, own-data arrays of primitive elements and standard ECMAScript built-ins.
// Only pure closures are admitted, so reading a slice has the source iteration
// order and each selected branch evaluates exactly the same element computations.
export function lowerLinkedVectors(candidate,constants,functions,globals,patterns){
  const {node,name,exported}=candidate;
  need(normal(node)&&!node.asteriskToken&&!node.typeParameters&&node.body);
  const locals=new Map(),scalarParams=[],helpers=[],calls=new Set(),used=new Set(),regex=new Set();
  for(const p of node.parameters){
    need(ts.isIdentifier(p.name)&&/^[A-Za-z_][A-Za-z_0-9]*$/.test(p.name.text)&&!p.dotDotDotToken&&!p.questionToken&&!p.initializer&&!p.modifiers&&!locals.has(p.name.text)&&p.name.text!=='this');
    const elem=array(p.type,globals),type=elem?undefined:scalar(p.type);need(type||elem);
    locals.set(p.name.text,{type,elem,name:p.name.text,rust:elem?'&['+rust[elem]+']':input[type]});
    if(type)scalarParams.push(p);
  }
  need([...locals.values()].some(p=>p.elem));
  globals=new Set([...globals,...locals.keys()]);
  function helper(body,cb,elem){
    const params=scalarParams.filter(p=>p.name.text!==cb?.name.text);
    if(cb){
      need(ts.isIdentifier(cb.name)&&/^[A-Za-z_][A-Za-z0-9_]*$/.test(cb.name.text)&&!cb.modifiers&&!cb.dotDotDotToken&&!cb.questionToken&&!cb.initializer&&(!cb.type||scalar(cb.type)===elem));
      const primitive={string:S.StringKeyword,number:S.NumberKeyword,boolean:S.BooleanKeyword}[elem];
      params.unshift(F.createParameterDeclaration(undefined,undefined,cb.name,undefined,F.createKeywordTypeNode(primitive)));
    }
    const helperName='vec_expr_'+helpers.length;
    const synthetic=F.createArrowFunction(undefined,undefined,params,undefined,undefined,body);
    const fn=lowerScalarFunction({node:synthetic,name:helperName,exported:false},constants,functions,globals,new Map(),patterns);
    helpers.push(fn.code.replace(/^pub\(crate\) /,''));
    for(const c of fn.calls)calls.add(c);for(const c of fn.constants)used.add(c);for(const p of fn.patterns)regex.add(p);
    const args=params.map(p=>p.name===cb?.name?(elem==='string'?'item':'*item'):'p_'+p.name.text);
    return {type:fn.type,code:'f_'+helperName+'('+args.join(', ')+')'};
  }
  function lower(n){
    if(ts.isParenthesizedExpression(n))return lower(n.expression);
    if(ts.isConditionalExpression(n)){
      const cond=lower(n.condition),yes=lower(n.whenTrue),no=lower(n.whenFalse);
      need(cond.type==='boolean'&&yes.elem&&yes.elem===no.elem);
      return {elem:yes.elem,code:'if '+cond.code+' { '+yes.code+' } else { '+no.code+' }'};
    }
    if(ts.isCallExpression(n)&&!n.typeArguments&&!n.questionDotToken&&n.arguments.length===1&&ts.isPropertyAccessExpression(n.expression)&&!n.expression.questionDotToken){
      const base=n.expression.expression,source=ts.isIdentifier(base)&&locals.get(base.text),method=n.expression.name.text,fn=n.arguments[0];
      if(source?.elem&&['some','map'].includes(method)){
        need(ts.isArrowFunction(fn)&&!fn.modifiers&&!fn.typeParameters&&fn.parameters.length===1);
        const cb=helper(fn.body,fn.parameters[0],source.elem);
        need(!fn.type||scalar(fn.type)===cb.type);
        if(method==='some'){need(cb.type==='boolean');return {type:'boolean',code:'p_'+base.text+'.iter().any(|item| '+cb.code+')'};}
        return {elem:cb.type,code:'p_'+base.text+'.iter().map(|item| '+cb.code+').collect::<Vec<_>>()'};
      }
    }
    if(ts.isArrayLiteralExpression(n)){
      const lines=['let mut out = Vec::new();'];let elem;
      for(const e of n.elements){
        if(ts.isSpreadElement(e)){
          const p=ts.isIdentifier(e.expression)&&locals.get(e.expression.text);need(p?.elem);
          elem??=p.elem;need(elem===p.elem);lines.push('out.extend_from_slice(p_'+p.name+');');
        }else{
          const val=helper(e);elem??=val.type;need(elem===val.type);lines.push('out.push('+val.code+');');
        }
      }
      need(elem);return {elem,code:'{ '+lines.join(' ')+' out }'};
    }
    return helper(n);
  }
  const b=ts.isBlock(node.body)?node.body.statements.length===1&&ts.isReturnStatement(node.body.statements[0])&&node.body.statements[0].expression:node.body;
  need(b);const value=lower(b),out=array(node.type,globals);
  need(value.elem&&value.elem===out);
  return {name,exported,type:'array['+out+']',params:[...locals.values()].map(({name,type,elem})=>({name,type:elem?'array['+elem+']':type})),
    constants:[...used],calls:[...calls],patterns:[...regex],
    code:(exported?'pub':'pub(crate)')+' fn f_'+name+'('+[...locals.values()].map(p=>'p_'+p.name+': '+p.rust).join(', ')+') -> Vec<'+rust[out]+'> {\n'+
      [...helpers,value.code].join('\n').split('\n').map(l=>'    '+l).join('\n')+'\n}'};
}
