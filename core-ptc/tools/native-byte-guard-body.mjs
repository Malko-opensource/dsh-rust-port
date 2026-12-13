import ts from 'typescript';
import {binding} from './electron-forwarding-shape.mjs';
import {units} from './language.mjs';

const K=ts.SyntaxKind;
export const outsideByteGuard=Symbol('unsupported byte guard');
export const need=v=>{if(!v)throw outsideByteGuard;return v};
export const id=n=>n&&ts.isIdentifier(n)&&/^[A-Za-z_][\w]*$/.test(n.text);
export function argType(t){
  if(t?.kind===K.StringKeyword)return 'text';
  if(t?.kind===K.NumberKeyword)return 'num';
  if(t&&ts.isTypeReferenceNode(t)&&id(t.typeName)&&t.typeName.text==='Uint8Array'&&!t.typeArguments)return 'bytes';
}
export const rustType={bytes:'&dyn super::ByteInput',num:'f64',text:'&[u16]'};
const literal=s=>'&['+units(s).join(',')+']';
const number=n=>{const b=Buffer.alloc(8);b.writeDoubleBE(n);return 'f64::from_bits(0x'+b.toString('hex')+')';};
const typed=(v,t)=>{need(v.t===t);return v.r;};
const prop=(v,key)=>ts.isPropertyAccessExpression(v)&&!v.questionDotToken&&v.name.text===key;
function nat(n){need(n&&ts.isNumericLiteral(n));const v=Number(n.text);need(Number.isSafeInteger(v)&&v>=0&&v<=0xffffffff);return v;}
export function guardBody(tree,fn,checker,imports,arrays,classes){
  const vars=new Map(),operations=new Set(),calls=new Set(),params=[];
  const zero=n=>!binding(n,checker);
  for(const p of fn.parameters){const t=need(argType(p.type));need(id(p.name)&&!p.modifiers&&!p.dotDotDotToken&&!p.questionToken&&!p.initializer);
    if(t==='bytes')need(zero(p.type.typeName));vars.set(p,{t,r:'p_'+p.name.text});params.push({name:p.name.text,type:t});}
  need(params.some(p=>p.type==='bytes')&&fn.type?.kind===K.NumberKeyword&&!fn.typeParameters&&!fn.asteriskToken&&fn.body);
  const symbol=n=>binding(n,checker);
  const row=(t,r)=>({t,r});
  function expr(n,facts=new Map()){
    if(ts.isParenthesizedExpression(n))return expr(n.expression,facts);
    if(id(n)){const b=symbol(n);return need(vars.get(b)??arrays.get(b));}
    if(ts.isStringLiteralLike(n))return row('text',literal(n.text));
    if(ts.isNumericLiteral(n))return row('num',number(Number(n.text)));
    if(ts.isTemplateExpression(n)){
      const code=['let mut text=('+literal(n.head.text)+').to_vec();'];
      for(const s of n.templateSpans){const v=expr(s.expression,facts);need(v.t==='text'||v.t==='num');
        code.push(v.t==='text'?'text.extend_from_slice('+v.r+');':'text.extend(crate::scalar_ops::number_text('+v.r+').encode_utf16());',
          'text.extend_from_slice('+literal(s.literal.text)+');');}
      return row('text','&{ '+code.join(' ')+'text }');
    }
    if(ts.isPrefixUnaryExpression(n)&&n.operator===K.ExclamationToken)return row('bool','(!'+typed(expr(n.operand,facts),'bool')+')');
    if(ts.isPropertyAccessExpression(n)&&!n.questionDotToken){
      const o=expr(n.expression,facts);if(o.t==='bytes'&&n.name.text==='byteLength')return row('num','('+o.r+'.byte_length() as f64)');
      need(o.t==='buffer'&&n.name.text==='length');return {...row('num','('+o.r+'.len() as f64)'),length:o.r};
    }
    if(ts.isBinaryExpression(n)){
      const left=expr(n.left,facts),op=n.operatorToken.getText(tree);
      const carry=(op==='||'?left.no:op==='&&'?left.yes:null)??facts;
      const right=expr(n.right,carry);
      const result=(t)=>row(t,'('+left.r+' '+({'===':'==','!==':'!='}[op]??op)+' '+right.r+')');
      if(['||','&&'].includes(op)){
        need(left.t==='bool'&&right.t==='bool');
        return {...result('bool'),...(op==='||'?{no:right.no??carry}:{yes:right.yes??carry})};
      }
      if(['===','!=='].includes(op)){need(left.t===right.t&&['num','text','bool'].includes(left.t));return result('bool');}
      need(left.t==='num'&&right.t==='num');
      if(['<','>','<=','>='].includes(op)){
        const r=result('bool');
        if(left.length&&ts.isNumericLiteral(n.right)){
          const limit=nat(n.right)+(op==='>'||op==='<='?1:0),out=new Map(facts);
          out.set(left.length,Math.max(out.get(left.length)??0,limit));r[op.startsWith('<')?'no':'yes']=out;
        }
        return r;
      }
      need(['+','-','*','/','%'].includes(op));return result('num');
    }
    need(ts.isCallExpression(n)&&!n.questionDotToken&&!n.typeArguments);
    const fn=n.expression,args=n.arguments;
    if(id(fn)){
      const target=need(imports.get(symbol(fn)));need(args.length===target.params.length);
      const r=args.map((a,i)=>typed(expr(a,facts),target.params[i].type));calls.add(target.path);operations.add('import-call');
      return row('num',target.rust+'(realm, '+r.join(',')+')?');
    }
    need(ts.isPropertyAccessExpression(fn)&&!fn.questionDotToken);
    if(prop(fn,'from')&&id(fn.expression)&&fn.expression.text==='Buffer'&&zero(fn.expression)){
      need(args.length===3&&[...args].every((a,i)=>prop(a,['buffer','byteOffset','byteLength'][i])&&id(a.expression)));
      const src=symbol(args[0].expression);need(src&&args.every(a=>symbol(a.expression)===src));
      operations.add('buffer-view');return row('buffer',typed(expr(args[0].expression,facts),'bytes')+'.buffer_view()?');
    }
    const receiver=expr(fn.expression,facts),name=fn.name.text;
    if(receiver.t==='array'&&name==='includes'){
      need(args.length===1);operations.add('string-includes');return row('bool','super::includes(&'+receiver.r+'(realm),'+typed(expr(args[0],facts),'text')+')');
    }
    need(receiver.t==='buffer');
    if(name==='toString'){
      need(args.length===3&&ts.isStringLiteralLike(args[0])&&args[0].text==='ascii');const start=nat(args[1]),end=nat(args[2]);
      operations.add('node-ascii');return row('text','&'+receiver.r+'.ascii('+start+','+end+')');
    }
    const width={readUInt32LE:4,readUInt16LE:2}[name];need(width&&args.length===1);const offset=nat(args[0]);
    need((facts.get(receiver.r)??0)>=offset+width);
    operations.add('uint-le');return row('num',receiver.r+'.read_le('+offset+','+width+')?');
  }
  function thrown(st,facts,cause){
    need(ts.isThrowStatement(st)&&ts.isNewExpression(st.expression));const e=st.expression,c=e.expression;
    need(id(c)&&!e.typeArguments&&e.arguments?.length>=1&&e.arguments.length<=2);
    let ctor;if(c.text==='Error'&&zero(c))ctor='crate::error_classes::ERROR_CONSTRUCTOR';else ctor=need(classes.get(symbol(c)));
    let why='None';
    if(e.arguments.length===2){const opt=e.arguments[1];need(cause&&ts.isObjectLiteralExpression(opt)&&opt.properties.length===1);const p=opt.properties[0];
      need(ts.isPropertyAssignment(p)&&p.name.getText()==='cause'&&id(p.initializer)&&symbol(p.initializer)===cause);why='Some(crate::error_classes::NativeCause::from_error(caught))';}
    const msg=typed(expr(e.arguments[0],facts),'text');
    return 'super::error(realm,&'+ctor+','+msg+','+why+')';
  }
  const code=[];let facts=new Map();let last=false;
  for(const st of fn.body.statements){need(!last);
    if(ts.isVariableStatement(st)){
      need(!st.modifiers&&(st.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const);
      for(const d of st.declarationList.declarations){need(id(d.name)&&d.initializer&&!d.type);const v=expr(d.initializer,facts);need(v.t==='num'||v.t==='buffer');
        const r='local_'+d.name.text;vars.set(d,{...v,r});code.push('    let '+r+' = '+v.r+';');}
    }else if(ts.isIfStatement(st)){
      const guard=expr(st.expression,facts);need(!st.elseStatement);const body=ts.isBlock(st.thenStatement)?st.thenStatement.statements:[st.thenStatement];need(body.length===1);
      code.push('    if '+typed(guard,'bool')+' { return Err('+thrown(body[0],guard.yes??facts)+'); }');facts=guard.no??facts;
    }else if(ts.isReturnStatement(st)&&st.expression){code.push('    Ok('+typed(expr(st.expression,facts),'num')+')');last=true;}
    else if(ts.isTryStatement(st)){
      const c=st.catchClause;need(c?.variableDeclaration&&id(c.variableDeclaration.name)&&!c.variableDeclaration.type&&!st.finallyBlock&&c.block.statements.length===1&&st.tryBlock.statements.length===1);
      const r=st.tryBlock.statements[0];need(ts.isReturnStatement(r)&&r.expression&&ts.isCallExpression(r.expression)&&id(r.expression.expression)&&imports.has(symbol(r.expression.expression)));
      const fail=thrown(c.block.statements[0],facts,c.variableDeclaration);
      const call=typed(expr(r.expression,facts),'num');need(call.endsWith('?'));code.push('    (|| -> Result<f64,crate::error_classes::NativeError> { Ok('+call+') })().map_err(|caught| '+fail+')');last=true;
    }else need(false);
  }
  need(last);return {name:fn.name.text,params,code,operations:[...operations].sort(),calls:[...calls].sort()};
}
