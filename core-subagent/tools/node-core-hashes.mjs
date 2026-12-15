import ts from 'typescript';
import {binding} from './electron-forwarding-shape.mjs';
import {units} from './language.mjs';

const K=ts.SyntaxKind;
export const outsideHashBody=Symbol('outside the typed Node hash fragment');
const need=v=>{if(!v)throw outsideHashBody;return v;};
const literalString=n=>n&&ts.isStringLiteralLike(n);
const ordinary=n=>ts.isIdentifier(n)&&/^[A-Za-z_][\w]*$/.test(n.text)&&n.text!=='this';
const isPublic=n=>n.modifiers?.some(m=>m.kind===K.ExportKeyword)??false;
const allowedModifiers=n=>!n.modifiers?.some(m=>m.kind!==K.ExportKeyword);
const value=(type,code,borrowed=false,extra={})=>({type,code,borrowed,...extra});
const text=s=>value('string','&['+units(s).map(n=>n+'u16').join(', ')+'][..]',true);
const number=n=>{const bytes=Buffer.alloc(8);bytes.writeDoubleBE(n);return value('number','f64::from_bits(0x'+bytes.toString('hex')+')',false,{constant:n});};
const slice=v=>v.borrowed?v.code:'('+v.code+').as_slice()';
const own=v=>v.borrowed?'('+v.code+').to_vec()':v.code;
const rustType={string:'Vec<u16>',number:'f64',bytes:'Vec<u8>'};
const argType={string:'&[u16]',number:'f64',bytes:'&[u8]'};
function literal(n){
  if(literalString(n))return text(n.text);
  if(ts.isNumericLiteral(n))return number(Number(n.text));
  if(ts.isPrefixUnaryExpression(n)&&n.operator===K.MinusToken&&ts.isNumericLiteral(n.operand))return number(-Number(n.operand.text));
}
function type(node,file,checker){
  if(node?.kind===K.StringKeyword)return 'string';
  if(node?.kind===K.NumberKeyword)return 'number';
  if(node&&ts.isTypeReferenceNode(node)&&ts.isIdentifier(node.typeName)&&node.typeName.text==='Uint8Array'&&!node.typeArguments&&
    !checker.getSymbolAtLocation(node.typeName)?.declarations?.length&&!file.locals?.has('Uint8Array'))return 'bytes';
}
function memberCall(n,name){
  return ts.isCallExpression(n)&&!n.questionDotToken&&!n.typeArguments&&ts.isPropertyAccessExpression(n.expression)&&
    !n.expression.questionDotToken&&n.expression.name.text===name;
}
const arithmetic=new Map([[K.PlusToken,['+',(a,b)=>a+b]],[K.MinusToken,['-',(a,b)=>a-b]],
  [K.AsteriskToken,['*',(a,b)=>a*b]],[K.SlashToken,['/',(a,b)=>a/b]],[K.PercentToken,['%',(a,b)=>a%b]],
  [K.AsteriskAsteriskToken,['**',(a,b)=>a**b]]]);
const at=(node,source)=>({start:node.getStart(source),end:node.end});
const formats=new Set(['hex','base64','base64url']);

// These functions own no external resources. Each string update is encoded
// separately: unmatched surrogates across two update calls must not pair.
export const nodeCoreSupport=`#[allow(dead_code)]
fn sha1(chunks: &[Vec<u8>]) -> Vec<u8> {
    let mut hash = sha1_smol::Sha1::new();
    for bytes in chunks { hash.update(bytes); }
    hash.digest().bytes().to_vec()
}

#[allow(dead_code)]
fn sha256(chunks: &[Vec<u8>]) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    for bytes in chunks { hash.update(bytes); }
    hash.finalize().to_vec()
}

#[allow(dead_code)]
fn encode(bytes: &[u8], format: &str) -> Vec<u16> {
    use base64::{engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD}, Engine};
    let s = match format {
        "hex" => crate::digest::hex(bytes),
        "base64" => STANDARD.encode(bytes),
        "base64url" => URL_SAFE_NO_PAD.encode(bytes),
        _ => unreachable!("literal Node digest format"),
    };
    s.encode_utf16().collect()
}
`;

export function compileNodeHashModule(file,checker){
  need(!file.parseDiagnostics.length&&ts.isExternalModule(file));
  const functions=new Map(),constants=new Map(),factories=new Set(),namespaces=new Set(),names=new Set(),localCode=[],observations=[];
  function unique(node){need(ordinary(node)&&!names.has(node.text));names.add(node.text);}
  for(const s of file.statements){
    if(ts.isImportDeclaration(s)){
      const clause=s.importClause,b=clause?.namedBindings;
      need(s.moduleSpecifier.text==='node:crypto'&&clause&&!clause.name&&!clause.isTypeOnly&&!s.attributes&&b);
      if(ts.isNamespaceImport(b)){unique(b.name);namespaces.add(b);}
      else{need(b.elements.length);for(const e of b.elements){
        need(!e.isTypeOnly&&(e.propertyName??e.name).text==='createHash');unique(e.name);factories.add(e);
      }}
    }else if(ts.isFunctionDeclaration(s)){
      need(allowedModifiers(s)&&s.name&&s.body&&!s.asteriskToken&&!s.typeParameters);unique(s.name);
      const params=s.parameters.map(p=>{need(ordinary(p.name)&&!p.modifiers&&!p.questionToken&&!p.dotDotDotToken&&!p.initializer);
        return {name:p.name.text,type:need(type(p.type,file,checker))};});
      need(new Set(params.map(p=>p.name)).size===params.length);
      const result=type(s.type,file,checker);need(result==='string'||result==='number');
      functions.set(s,{name:s.name.text,params,type:result,exported:isPublic(s),calls:new Set()});
    }else if(ts.isVariableStatement(s)){
      need(allowedModifiers(s)&&(s.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const);
      for(const d of s.declarationList.declarations){
        unique(d.name);const v=need(d.initializer&&literal(d.initializer));need(!d.type||type(d.type,file,checker)===v.type);
        const sym='C_'+d.name.text, t=v.type==='string'?'&[u16]':'f64', rhs=v.type==='string'?v.code.replace(/\[\.\.\]$/,''):v.code;
        constants.set(d,{...v,code:sym,name:d.name.text,exported:isPublic(s)});
        localCode.push((isPublic(s)?'pub ':'')+'const '+sym+': '+t+' = '+rhs+';');
      }
    }else throw outsideHashBody;
  }
  need(factories.size||namespaces.size);
  function lowerFunction(node,fn){
    const locals=new Map(constants),lines=[];
    for(const [i,p]of node.parameters.entries()){const a=fn.params[i];locals.set(p,value(a.type,'p_'+a.name,a.type!=='number'));}
    function of(v,t){need(v.type===t);return v;}
    function hash(n){
      if(!memberCall(n,'digest'))return;
      const enc=n.arguments[0];need(!n.arguments.length||n.arguments.length===1&&literalString(enc)&&formats.has(enc.text));
      const stages=[];let init=n.expression.expression;
      while(memberCall(init,'update')){
        const [data,encoding]=init.arguments;need(data&&init.arguments.length<=2);
        stages.unshift({data,encoding});init=init.expression.expression;
      }
      need(ts.isCallExpression(init)&&!init.typeArguments&&!init.questionDotToken&&init.arguments.length===1&&literalString(init.arguments[0]));
      const c=init.expression;
      need(ts.isIdentifier(c)&&factories.has(binding(c,checker))||
        ts.isPropertyAccessExpression(c)&&!c.questionDotToken&&c.name.text==='createHash'&&ts.isIdentifier(c.expression)&&namespaces.has(binding(c.expression,checker)));
      const alg=init.arguments[0].text;need(alg==='sha1'||alg==='sha256');
      const chunks=stages.map(({data,encoding})=>{
        const x=expression(data);need(!encoding||literalString(encoding)&&['utf8','utf-8'].includes(encoding.text.toLowerCase()));
        if(x.type==='string')return 'String::from_utf16_lossy('+slice(x)+').into_bytes()';
        return own(of(x,'bytes'));
      });
      observations.push({operation:'createHash',algorithm:alg,encoding:enc?.text??'buffer',updates:chunks.length,...at(n,file)});
      const out='super::'+alg+'(&['+chunks.join(', ')+'])';
      return enc?value('string','super::encode(&'+out+', "'+enc.text+'")'):value('bytes',out,false,{width:alg==='sha1'?20:32});
    }
    function expression(n){
      if(ts.isParenthesizedExpression(n))return expression(n.expression);
      const lit=literal(n);if(lit)return lit;
      if(ts.isIdentifier(n))return need(locals.get(binding(n,checker)));
      if(ts.isTemplateExpression(n)){
        const parts=[slice(text(n.head.text))];
        for(const span of n.templateSpans){
          const v=expression(span.expression);
          parts.push(v.type==='number'?'crate::scalar_ops::number_text('+v.code+').encode_utf16().collect::<Vec<_>>().as_slice()':slice(of(v,'string')),slice(text(span.literal.text)));
        }
        return value('string','['+parts.join(', ')+'].concat()');
      }
      if(ts.isBinaryExpression(n)){
        const [op,calculate]=need(arithmetic.get(n.operatorToken.kind));
        const a=expression(n.left),b=expression(n.right);
        if(op==='+'&&a.type==='string'&&b.type==='string')return value('string','['+slice(a)+', '+slice(b)+'].concat()');
        of(a,'number');of(b,'number');
        if(Object.hasOwn(a,'constant')&&Object.hasOwn(b,'constant'))return number(calculate(a.constant,b.constant));
        need(op!=='**');return value('number','('+a.code+' '+op+' '+b.code+')');
      }
      need(ts.isCallExpression(n)&&!n.typeArguments&&!n.questionDotToken);
      const digest=hash(n);if(digest)return digest;
      const c=n.expression;
      if(ts.isIdentifier(c)){
        const dest=need(functions.get(binding(c,checker)));need(dest.params.length===n.arguments.length);
        const args=n.arguments.map((p,i)=>{const v=of(expression(p),dest.params[i].type);return v.type==='number'?v.code:slice(v);});
        fn.calls.add(dest.name);return value(dest.type,'f_'+dest.name+'('+args.join(', ')+')');
      }
      need(ts.isPropertyAccessExpression(c)&&!c.questionDotToken);
      const input=expression(c.expression),op=c.name.text;
      if(op==='trim'&&!n.arguments.length)return value('string','crate::scalar_ops::trim('+slice(of(input,'string'))+').to_vec()');
      if(op==='slice'&&input.type==='string'&&n.arguments.length<=2){
        const args=n.arguments.map(a=>of(expression(a),'number').code);
        return value('string','crate::scalar_ops::slice('+slice(input)+', '+(args[0]??'0.0')+', '+(args[1]?'Some('+args[1]+')':'None')+').to_vec()');
      }
      if((op==='readUInt32LE'||op==='readUInt32BE')&&n.arguments.length<=1){
        of(input,'bytes');const offset=n.arguments.length?of(expression(n.arguments[0]),'number').constant:0;
        need(Number.isSafeInteger(offset)&&offset>=0&&offset+4<=input.width);
        const endian=op.endsWith('LE')?'le':'be';
        return value('number','(u32::from_'+endian+'_bytes(('+slice(input)+')['+offset+'..'+(offset+4)+'].try_into().expect("checked digest width")) as f64)');
      }
      throw outsideHashBody;
    }
    const body=node.body.statements;need(body.length);
    for(const [i,st] of body.entries()){
      if(ts.isReturnStatement(st)){need(i===body.length-1&&st.expression);lines.push('    '+own(of(expression(st.expression),fn.type)));}
      else{
        need(i<body.length-1&&ts.isVariableStatement(st)&&!st.modifiers&&(st.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const);
        for(const d of st.declarationList.declarations){
          need(ordinary(d.name)&&!d.exclamationToken&&d.initializer);const v=expression(d.initializer);need(!d.type||type(d.type,file,checker)===v.type);
          need(![...locals.keys()].some(other=>!constants.has(other)&&other.name?.text===d.name.text));
          lines.push('    let v_'+d.name.text+' = '+own(v)+';');
          locals.set(d,{...v,code:'v_'+d.name.text+(v.type==='number'?'':'.as_slice()'),borrowed:v.type!=='number'});
        }
      }
    }
    return (fn.exported?'pub ':'')+'fn f_'+fn.name+'('+fn.params.map(p=>'p_'+p.name+': '+argType[p.type]).join(', ')+') -> '+rustType[fn.type]+' {\n'+lines.join('\n')+'\n}';
  }
  for(const [node,fn]of functions)localCode.push(lowerFunction(node,fn));
  need(observations.length&&[...functions.values()].some(f=>f.exported));
  const byName=new Map([...functions.values()].map(f=>[f.name,f])),done=new Set(),active=new Set();
  function acyclic(f){if(done.has(f))return;need(!active.has(f));active.add(f);for(const name of f.calls)acyclic(byName.get(name));active.delete(f);done.add(f);}
  for(const f of functions.values())acyclic(f);
  return {whole:true,rust:['#![allow(non_snake_case, non_upper_case_globals, unused_parens, dead_code)]',...localCode,''].join('\n\n'),
    functions:[...functions.values()].map(f=>({...f,calls:[...f.calls]})),constants:[...constants.values()].filter(v=>v.exported).map(({name,type})=>({name,type})),operations:observations};
}
