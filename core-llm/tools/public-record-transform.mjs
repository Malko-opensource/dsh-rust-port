import ts from 'typescript';
import {plain,proof,unrepresented} from './public-type-graph.mjs';
const K=ts.SyntaxKind;
const rt=s=>s.replaceAll('super::','crate::public_types::');
const missing='crate::public_types::MaybeMissing',undef='crate::public_types::MaybeUndefined';
const unwrap=(s,outer)=>s.startsWith(outer+'<')&&s.endsWith('>')?s.slice(outer.length+1,-1):undefined;
const bare=t=>t&&ts.isTypeReferenceNode(t)&&ts.isIdentifier(t.typeName)&&!t.typeArguments;
function callback(ctx,t,home=ctx.path,seen=new Set()){
  proof(t&&!seen.has(t));if(bare(t)){
    const d=ctx.checked(t.typeName,home);proof(ts.isTypeAliasDeclaration(d.node)&&!d.node.typeParameters);return callback(ctx,d.node.type,d.path,new Set(seen).add(t));
  }
  proof(ts.isFunctionTypeNode(t)&&!t.typeParameters&&t.parameters.length===1&&t.parameters[0].type&&!t.parameters[0].questionToken&&!t.parameters[0].dotDotDotToken);
  const arg=ctx.type(t.parameters[0].type,home),out=ctx.type(t.type,home);return {arg:arg.rust,out:out.rust};
}
function info(ctx,f){
  proof(!f.typeParameters&&f.parameters.length&&f.parameters.every(p=>ts.isIdentifier(p.name)));const params=[];
  for(const p of f.parameters){
    try{const type=ctx.type(p.type);params.push(type.shape==='callable'?{callback:callback(ctx,p.type)}:{type});}catch(e){if(e!==unrepresented)throw e;params.push({callback:callback(ctx,p.type)});}
  }
  const out=ctx.type(f.type);proof(out.fields?.length&&params.some(p=>p.type?.fields?.length));proof(params.filter(p=>p.callback).length<=1);
  return {params,out,cb:params.find(p=>p.callback)?.callback};
}
// Native records contain exactly their generated own properties. Spread and
// rest eagerly capture these handles. Callback invocations never retain a
// RefCell borrow, and can change a later source field or array slot.
export function recordTransform(ctx,f){
  const sig=info(ctx,f),target=sig.out,cb=sig.cb,names=new Map(),callees=new Set(),sourceUses=new Set();
  const eq=(a,b)=>ctx.model.canon(a)===ctx.model.canon(b);let serial=0,lines=[],narrow=new Set();
  const fresh=()=>('v_'+serial++),emit=text=>lines.push(text);
  const save=(code,type)=>{const name=fresh();emit('let '+name+'='+code+';');return {code:name,type};};
  for(const [i,p]of f.parameters.entries()){
    const a=sig.params[i];names.set(p.name.text,a.callback?{cb:a.callback,code:'a'+i}:{type:a.type,code:'a'+i+'.clone()'});
  }
  function field(type,name){return proof(type.fields?.find(f=>f.name===name));}
  function typed(rust){return ctx.model.value(rt(rust));}
  function read(raw){
    if(!raw.field?.optional)return raw;
    const full=rt(raw.field.rust),inner=proof(unwrap(full,missing)),explicit=unwrap(inner,undef);
    return {code:'match '+raw.code+'{'+missing+'::Missing=>'+undef+'::Undefined,'+missing+'::Present(v)=>'+(explicit?'v':undef+'::Value(v)')+'}',
      type:typed(undef+'<'+(explicit??inner)+'>')};
  }
  function route(x){if(ts.isIdentifier(x))return x.text;if(ts.isPropertyAccessExpression(x)&&!x.questionDotToken)return route(x.expression)+'.'+x.name.text;throw unrepresented;}
  function member(x){
    if(ts.isIdentifier(x)){const a=proof(names.get(x.text));proof(a.type);return a;}
    proof(ts.isPropertyAccessExpression(x)&&!x.questionDotToken);const obj=scalar(x.expression),v=field(obj.type,x.name.text);sourceUses.add(x.name.text);
    return {code:'('+obj.code+').'+v.id+'()',type:typed(v.rust),field:v};
  }
  function scalar(x){
    const t=read(member(x)),inner=unwrap(t.type.rust,undef);
    if(inner&&narrow.has(route(x)))return {code:'match '+t.code+'{'+undef+'::Value(v)=>v,_=>unreachable!("checked native property")}',type:typed(inner)};
    return t;
  }
  function owner(n){
    // A Rust stack overflow aborts the process. Leave recursive source calls
    // unresolved until their JS call-stack failure can be represented.
    proof(n.text!==f.name.text);
    return proof(ctx.owner(n));
  }
  function call(x,dest){
    proof(ts.isIdentifier(x.expression)&&!x.typeArguments&&!x.questionDotToken);const local=names.get(x.expression.text);
    if(local){
      proof(local.cb&&x.arguments.length===1&&eq(local.cb.out,dest.rust));const arg=expr(x.arguments[0],typed(local.cb.arg));
      narrow.clear();return {code:local.code+'(&('+arg.code+')).map_err(crate::public_record_consumers::FlowFailure::Callback)?',type:dest};
    }
    const d=owner(x.expression);proof(['nominal-call','record-transform'].includes(d.kind)&&eq(d.result,dest.rust)&&d.params.length===x.arguments.length);
    const args=x.arguments.map((a,i)=>{
      if(d.params[i]==='callback'){proof(ts.isIdentifier(a));const v=proof(names.get(a.text));proof(v.cb&&eq(v.cb.arg,d.callback.arg)&&eq(v.cb.out,d.callback.out));return v.code;}
      if(d.kind==='nominal-call'&&d.params[i]==='crate::wire::WireText'){
        const v=scalar(a);if(v.type.nominal?.primitive==='String')return save('('+v.code+').value().clone()',typed(d.params[i])).code;
      }
      const v=expr(a,typed(d.params[i]));return save(v.code,v.type).code;
    });
    callees.add(d.name);ctx.deps.add(d.path);
    const flags=d.callback;
    if(flags)narrow.clear();
    const result=d.fn+'('+args.map((a,i)=>d.params[i]==='callback'||d.kind==='nominal-call'&&d.params[i]==='f64'?a:'&'+a).join(',')+')';
    return {code:result+(cb&&!flags?'.map_err(crate::public_record_consumers::FlowFailure::Native)':'')+'?',type:dest};
  }
  function snapshot(obj,excluded=new Set()){
    obj=save(obj.code,obj.type);const fields=new Map();for(const v of obj.type.fields??[]){if(excluded.has(v.name))continue;const a=save('('+obj.code+').'+v.id+'()',typed(v.rust));fields.set(v.name,{...a,field:v});}return fields;
  }
  function object(x,dest){
    proof(dest.fields?.length);const stored=new Map();
    function accept(name,v,raw=false){
      const d=field(dest,name),target=rt(d.rust);
      if(raw){proof(eq(v.type.rust,target));return v.code;}
      const inner=d.optional?proof(unwrap(target,missing)):target;
      const exact=eq(v.type.rust,inner),explicit=unwrap(inner,undef);
      proof(exact||explicit&&eq(v.type.rust,explicit));
      let code=exact?v.code:undef+'::Value('+v.code+')';if(d.optional)code=missing+'::Present('+code+')';return code;
    }
    function simple(p){
      proof(ts.isPropertyAssignment(p)||ts.isShorthandPropertyAssignment(p));const key=p.name.text;proof((ts.isIdentifier(p.name)||ts.isStringLiteral(p.name))&&key!=='__proto__');
      const d=field(dest,key),base=rt(d.rust),inner=d.optional?proof(unwrap(base,missing)):base;
      const node=ts.isPropertyAssignment(p)?p.initializer:p.name;
      const explicit=unwrap(inner,undef);
      // Calls and object/array literals return concrete values. Plain reads may
      // carry an explicit undefined value from a present source property.
      const v=explicit&&(ts.isCallExpression(node)||ts.isObjectLiteralExpression(node))
        ?expr(node,typed(explicit)):explicit?scalar(node):expr(node,typed(inner));
      return [key,save(accept(key,v),typed(base))];
    }
    for(const p of x.properties){
      if(!ts.isSpreadAssignment(p)){const [k,v]=simple(p);stored.set(k,v);continue;}
      let n=p.expression;while(ts.isParenthesizedExpression(n))n=n.expression;
      if(!ts.isConditionalExpression(n)){
        const rest=ts.isIdentifier(n)&&names.get(n.text)?.rest,fields=rest||snapshot(scalar(n));
        for(const [k,a] of fields)stored.set(k,{...a,code:accept(k,a,true)});continue;
      }
      const c=n.condition;proof(ts.isBinaryExpression(c)&&[K.EqualsEqualsEqualsToken,K.ExclamationEqualsEqualsToken].includes(c.operatorToken.kind)&&ts.isIdentifier(c.right)&&c.right.text==='undefined'&&!names.has('undefined')&&!ctx.g.file(ctx.path).locals.has('undefined'));
      const omit=c.operatorToken.kind===K.EqualsEqualsEqualsToken?n.whenTrue:n.whenFalse,include=omit===n.whenTrue?n.whenFalse:n.whenTrue;
      proof(ts.isObjectLiteralExpression(omit)&&!omit.properties.length&&ts.isObjectLiteralExpression(include)&&include.properties.length===1);
      const tested=read(member(c.left));proof(unwrap(tested.type.rust,undef));const when=save(tested.code,tested.type),key=route(c.left);
      const outer=lines,saved=narrow;lines=[];narrow=new Set(narrow).add(key);
      const [k,v]=simple(include.properties[0]);const inner=lines;lines=outer;narrow=new Set([...saved].filter(x=>narrow.has(x)));
      const d=field(dest,k);proof(d.optional);
      const fallback=stored.get(k)?.code??missing+'::Missing';
      const code='if matches!('+when.code+','+undef+'::Undefined){'+fallback+'}else{'+inner.join('')+v.code+'}';
      stored.set(k,save(code,typed(d.rust)));
    }
    return {type:dest,code:'<'+dest.rust+'>::new('+dest.fields.map(d=>stored.has(d.name)?stored.get(d.name).code:(proof(d.optional),missing+'::Missing')).join(',')+')'};
  }
  function arrayMap(x,dest){
    proof(ts.isPropertyAccessExpression(x.expression)&&x.expression.name.text==='map'&&!x.questionDotToken&&!x.expression.questionDotToken&&!x.typeArguments&&x.arguments.length===1);
    const src=scalar(x.expression.expression),input=unwrap(src.type.rust,'crate::public_types::ReadonlyArray')??unwrap(src.type.rust,'crate::public_types::NativeArray'),
      output=unwrap(dest.rust,'crate::public_types::ReadonlyArray')??unwrap(dest.rust,'crate::public_types::NativeArray');proof(input&&output);
    const callback=x.arguments[0],ref=save(src.code,src.type),it=fresh(),i=fresh(),out=fresh();
    emit('let mut '+out+'=Vec::new();for '+i+' in 0..'+ref.code+'.slot_length(){match '+ref.code+'.slot('+i+'){'+missing+'::Missing=>'+out+'.push('+missing+'::Missing),'+missing+'::Present('+it+')=>{');
    narrow.clear();let v;
    if(ts.isArrowFunction(callback)){
      proof(!callback.modifiers&&!callback.typeParameters&&callback.parameters.length===1&&!callback.parameters[0].initializer&&!callback.parameters[0].dotDotDotToken&&ts.isIdentifier(callback.parameters[0].name));
      const name=callback.parameters[0].name.text,prior=names.get(name);proof(!prior&&!ts.isBlock(callback.body));names.set(name,{code:it+'.clone()',type:typed(input)});
      let b=callback.body;while(ts.isParenthesizedExpression(b))b=b.expression;v=expr(b,typed(output));names.delete(name);
    }else{
      proof(ts.isIdentifier(callback)&&!names.has(callback.text));const d=owner(callback);proof(d.kind==='record-transform'&&!d.callback&&d.params.length===1&&eq(d.params[0],input)&&eq(d.result,output));callees.add(d.name);ctx.deps.add(d.path);
      v={code:d.fn+'(&'+it+')'+(cb?'.map_err(crate::public_record_consumers::FlowFailure::Native)':'')+'?'};
    }
    narrow.clear();emit(out+'.push('+missing+'::Present('+v.code+'));}}}');return {type:dest,code:'<'+dest.rust+'>::new('+out+')'};
  }
  function expr(x,dest){
    if(ts.isParenthesizedExpression(x))return expr(x.expression,dest);
    if(ts.isObjectLiteralExpression(x))return object(x,dest);
    if(ts.isCallExpression(x))return ts.isPropertyAccessExpression(x.expression)?arrayMap(x,dest):call(x,dest);
    const v=scalar(x);proof(eq(v.type.rust,dest.rust));return v;
  }
  for(const s of f.body.statements.slice(0,-1)){
    proof(ts.isVariableStatement(s)&&!s.modifiers&&(s.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const&&s.declarationList.declarations.length===1);
    const d=s.declarationList.declarations[0];proof(ts.isObjectBindingPattern(d.name)&&d.initializer&&!d.type&&ts.isIdentifier(d.initializer));const obj=scalar(d.initializer),excluded=new Set();
    for(const b of d.name.elements){
      proof(ts.isIdentifier(b.name)&&!names.has(b.name.text)&&!b.initializer);
      if(b.dotDotDotToken){proof(b===d.name.elements.at(-1)&&!b.propertyName);names.set(b.name.text,{rest:snapshot(obj,excluded)});continue;}
      const pname=b.propertyName??b.name;proof(ts.isIdentifier(pname));const v=field(obj.type,pname.text);excluded.add(v.name);
      const raw=save('('+obj.code+').'+v.id+'()',typed(v.rust));const value=read({...raw,field:v}),local=save(value.code,value.type);names.set(b.name.text,{...local,code:local.code+'.clone()'});
    }
  }
  const ret=f.body.statements.at(-1);proof(ret&&ts.isReturnStatement(ret)&&ret.expression&&ts.isObjectLiteralExpression(ret.expression));
  const value=expr(ret.expression,target);emit('Ok('+value.code+')');
  const parameters=sig.params.map((p,i)=>'a'+i+':'+(p.callback?'&mut impl FnMut(&'+p.callback.arg+')->Result<'+p.callback.out+',E>':'&'+p.type.rust));
  return {kind:'record-transform',params:sig.params.map(p=>p.type?.rust??'callback'),result:target.rust,...(cb?{callback:cb}:{}),callees:[...callees],fields:[...sourceUses],
    body:(cb?'<E>':'')+'('+parameters.join(', ')+')->Result<'+target.rust+','+(cb?'super::FlowFailure<E>':'super::Rejection')+'>{\n    '+lines.join('\n    ')+'\n}'};
}
