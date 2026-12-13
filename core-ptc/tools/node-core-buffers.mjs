import ts from 'typescript';
import {binding} from './electron-forwarding-shape.mjs';
import {rustPattern,scalarRegex} from './scalar-regex.mjs';
import {units} from './language.mjs';

const K=ts.SyntaxKind;
const outside=Symbol('outside the byte codec subset');
const need=v=>{if(!v)throw outside;return v;};
const name=n=>n&&ts.isIdentifier(n)&&/^[A-Za-z_][\w]*$/.test(n.text)&&n.text!=='this';
const V=(type,code,borrowed=false,bounds)=>({type,code,borrowed,bounds});
const view=v=>v.borrowed?v.code:'('+v.code+').as_slice()';
const own=v=>v.borrowed?'('+v.code+').to_vec()':v.code;
const same=(v,type)=>{need(v.type===type);return v;};
const seq=t=>['string','bytes','buffer'].includes(t);
const ranges={string:'Vec<u16>',buffer:'Vec<u8>','maybe-buffer':'Option<Vec<u8>>'};
const argumentsFor={string:'&[u16]',bytes:'&[u8]'};
const builtIn=(n,c)=>ts.isIdentifier(n)&&!c.getSymbolAtLocation(n)?.declarations?.length;
export function bufferType(n,c){
  if(n?.kind===K.StringKeyword)return 'string';
  if(n&&ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName)&&!n.typeArguments&&(!c||builtIn(n.typeName,c))){
    if(n.typeName.text==='Buffer')return 'buffer';
    if(n.typeName.text==='Uint8Array')return 'bytes';
  }
  if(n&&ts.isUnionTypeNode(n)&&n.types.length===2&&n.types.some(t=>t.kind===K.UndefinedKeyword)&&n.types.some(t=>bufferType(t,c)==='buffer'))return 'maybe-buffer';
}
const maybe=v=>v.type==='buffer'?'Some('+own(v)+')':same(v,'undefined').code;

function compile(file,checker){
  need(!file.parseDiagnostics.length&&ts.isExternalModule(file));
  const declarations=new Map(),symbols=new Set(),operations=[],compiled=[],patterns=new Map();
  for(const fn of file.statements){
    need(ts.isFunctionDeclaration(fn)&&name(fn.name)&&fn.body&&!fn.asteriskToken&&!fn.typeParameters&&
      !fn.modifiers?.some(m=>m.kind!==K.ExportKeyword)&&fn.parameters.length===1);
    const p=fn.parameters[0],type=bufferType(fn.type,checker),arg=bufferType(p.type,checker);
    need(name(p.name)&&!p.modifiers&&!p.initializer&&!p.questionToken&&!p.dotDotDotToken&&ranges[type]&&argumentsFor[arg]&&!symbols.has(fn.name.text));
    symbols.add(fn.name.text);declarations.set(fn,{name:fn.name.text,type,params:[{name:p.name.text,type:arg}],exported:!!fn.modifiers?.length,calls:new Set()});
  }
  function regex(n){
    need(ts.isRegularExpressionLiteral(n));const shape=need(scalarRegex(n.text));need(!shape.global);
    if(!patterns.has(n.text))patterns.set(n.text,{id:'re_'+patterns.size,shape});
    return patterns.get(n.text).id+'()';
  }
  for(const [fn,meta]of declarations){
    const p=fn.parameters[0],arg=meta.params[0],locals=new Map([[p,V(arg.type,'p_'+arg.name,true)]]),lines=[];
    function value(n){
      if(ts.isParenthesizedExpression(n))return value(n.expression);
      if(ts.isStringLiteralLike(n))return V('string','(&['+units(n.text).map(u=>u+'u16').join(', ')+'] as &[u16])',true);
      if(ts.isNumericLiteral(n)){const x=Number(n.text);need(Number.isInteger(x)&&x>=0&&x<=0xffffffff);return V('index',x+'usize',false,[x,x]);}
      if(ts.isIdentifier(n)){
        if(n.text==='undefined'&&builtIn(n,checker))return V('undefined','None');
        return need(locals.get(binding(n,checker)));
      }
      if(ts.isPrefixUnaryExpression(n)&&n.operator===K.ExclamationToken)return V('bool','!('+same(value(n.operand),'bool').code+')');
      if(ts.isPropertyAccessExpression(n)&&!n.questionDotToken&&n.name.text==='length'){
        const v=value(n.expression);need(seq(v.type));return V('index','('+view(v)+').len()',false,[0,0xffffffff]);
      }
      if(ts.isBinaryExpression(n)){
        const a=value(n.left),b=value(n.right),op=n.operatorToken.kind;
        if(op===K.BarBarToken||op===K.AmpersandAmpersandToken)return V('bool','('+same(a,'bool').code+(op===K.BarBarToken?' || ':' && ')+same(b,'bool').code+')');
        if(op===K.EqualsEqualsEqualsToken||op===K.ExclamationEqualsEqualsToken){
          need(a.type===b.type&&['string','index','bool'].includes(a.type));const x=seq(a.type)?view(a):a.code,y=seq(b.type)?view(b):b.code;
          return V('bool','('+x+(op===K.EqualsEqualsEqualsToken?' == ':' != ')+y+')');
        }
        if(op===K.PlusToken&&a.type==='string'&&b.type==='string')return V('string','['+view(a)+', '+view(b)+'].concat()');
        need(a.type==='index'&&b.type==='index');
        if(op===K.PercentToken){need(b.bounds[0]>0);return V('index','('+a.code+' % '+b.code+')',false,[0,b.bounds[1]-1]);}
        need(op===K.MinusToken&&a.bounds[0]>=b.bounds[1]);return V('index','('+a.code+' - '+b.code+')',false,[a.bounds[0]-b.bounds[1],a.bounds[1]-b.bounds[0]]);
      }
      if(ts.isConditionalExpression(n)){
        const c=same(value(n.condition),'bool'),yes=value(n.whenTrue),no=value(n.whenFalse);
        need([yes.type,no.type].includes('buffer')&&[yes.type,no.type].includes('undefined'));
        return V('maybe-buffer','if '+c.code+' { '+maybe(yes)+' } else { '+maybe(no)+' }');
      }
      need(ts.isCallExpression(n)&&!n.questionDotToken&&!n.typeArguments);
      const method=n.expression,args=n.arguments;
      if(ts.isIdentifier(method)){
        const called=need(declarations.get(binding(method,checker)));
        need(args.length===1);const input=value(args[0]);
        need(called.params[0].type===input.type||called.params[0].type==='bytes'&&input.type==='buffer');
        meta.calls.add(called.name);return V(called.type,'f_'+called.name+'('+view(input)+')');
      }
      need(ts.isPropertyAccessExpression(method)&&!method.questionDotToken);
      const key=method.name.text,base=method.expression;
      if(key==='from'&&ts.isIdentifier(base)&&base.text==='Buffer'&&builtIn(base,checker)){
        const x=value(need(args[0]));let code;
        if(args.length===1){need(x.type==='bytes'||x.type==='buffer');code='('+view(x)+').to_vec()';}
        else {need(args.length===2&&ts.isStringLiteralLike(args[1])&&args[1].text==='base64');code='super::decode_base64('+view(same(x,'string'))+')';}
        operations.push({kind:'Buffer.from',start:n.getStart(),end:n.end});return V('buffer',code);
      }
      if(key==='test'&&ts.isRegularExpressionLiteral(base)){
        need(args.length===1);return V('bool',regex(base)+'.test('+view(same(value(args[0]),'string'))+')');
      }
      const receiver=value(base);
      if(key==='toString'){
        need(receiver.type==='buffer'&&args.length===1&&ts.isStringLiteralLike(args[0])&&['base64','base64url','hex'].includes(args[0].text));
        return V('string','super::encode('+view(receiver)+', "'+args[0].text+'")');
      }
      need(receiver.type==='string');
      if(key==='repeat'){
        need(args.length===1);const count=same(value(args[0]),'index');
        need(count.bounds[1]<=1024&&ts.isStringLiteralLike(base)&&base.text.length<=1024);
        return V('string','('+view(receiver)+').repeat('+count.code+')');
      }
      need(args.length===2&&ts.isStringLiteralLike(args[1]));
      const replace=view(value(args[1]));
      if(key==='replace'&&ts.isRegularExpressionLiteral(args[0]))return V('string',regex(args[0])+'.replace('+view(receiver)+', '+replace+', false)');
      need(['replace','replaceAll'].includes(key)&&ts.isStringLiteralLike(args[0]));
      return V('string','crate::scalar_pattern::replace_text('+view(receiver)+', '+view(value(args[0]))+', '+replace+', '+(key==='replaceAll')+')');
    }
    function result(n){
      const v=value(n);return meta.type==='maybe-buffer'&&v.type!==meta.type?maybe(v):own(same(v,meta.type));
    }
    for(const [i,s]of fn.body.statements.entries()){
      const last=i===fn.body.statements.length-1;
      if(last){need(ts.isReturnStatement(s)&&s.expression);lines.push('    '+result(s.expression));}
      else if(ts.isIfStatement(s)){
        const r=ts.isBlock(s.thenStatement)&&s.thenStatement.statements.length===1?s.thenStatement.statements[0]:s.thenStatement;
        need(!s.elseStatement&&ts.isReturnStatement(r)&&r.expression);
        lines.push('    if '+same(value(s.expression),'bool').code+' { return '+result(r.expression)+'; }');
      }else{
        need(ts.isVariableStatement(s)&&!s.modifiers&&(s.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const);
        for(const d of s.declarationList.declarations){
          need(name(d.name)&&d.initializer&&!d.type&&!d.exclamationToken);
          const v=value(d.initializer),id='v_'+d.name.text;
          lines.push('    let '+id+' = '+own(v)+';');locals.set(d,V(v.type,seq(v.type)?id+'.as_slice()':id,seq(v.type),v.bounds));
        }
      }
    }
    need(lines.length);compiled.push((meta.exported?'pub ':'')+'fn f_'+meta.name+'(p_'+arg.name+': '+argumentsFor[arg.type]+') -> '+ranges[meta.type]+' {\n'+lines.join('\n')+'\n}');
  }
  const funcs=new Map([...declarations.values()].map(f=>[f.name,f])),active=new Set(),done=new Set();
  function check(f){if(done.has(f))return;need(!active.has(f));active.add(f);for(const k of f.calls)check(funcs.get(k));active.delete(f);done.add(f);}
  for(const f of funcs.values())check(f);
  need(operations.length&&[...funcs.values()].some(f=>f.exported));
  const regexes=[...patterns.values()].map(({id,shape})=>"fn "+id+"() -> &'static crate::scalar_pattern::Pattern {\n    static PATTERN: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();\n    PATTERN.get_or_init(|| "+rustPattern(shape)+")\n}");
  return {whole:true,rust:['#![allow(non_snake_case,unused_parens,dead_code)]',...regexes,...compiled,''].join('\n\n'),functions:[...funcs.values()].map(f=>({...f,calls:[...f.calls]})),constants:[],operations};
}
export function compileNodeBufferModule(file,checker){
  try{return compile(file,checker);}catch(e){if(e!==outside)throw e;}
}

// Node Buffer's base64 decoder accepts both alphabets, ignores non-alphabet
// UTF-16 units, and stops at the first padding symbol. Emit only complete bytes.
export const bufferDecodeSupport=`
#[allow(dead_code)]
fn decode_base64(text: &[u16]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3);
    let mut pending = 0u16;
    let mut bits = 0;
    for &unit in text {
        let digit = match unit {
            65..=90 => unit - 65,
            97..=122 => unit - 97 + 26,
            48..=57 => unit - 48 + 52,
            43 | 45 => 62,
            47 | 95 => 63,
            61 => break,
            _ => continue,
        };
        pending = (pending << 6) | digit;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((pending >> bits) as u8);
        }
    }
    bytes
}
`;
