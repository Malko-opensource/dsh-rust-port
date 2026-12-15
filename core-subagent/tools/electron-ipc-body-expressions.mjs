import ts from 'typescript';
import {rustString} from './contracts.mjs';
import {scalarRegex,rustPattern} from './scalar-regex.mjs';

const kinds=['missing','null','boolean','number','string','array','object'];
const all=new Set(kinds);
const unsupported=Symbol('unsupported payload expression');
function requireShape(ok){if(!ok)throw unsupported;}
function unwrap(n){while(n&&(ts.isParenthesizedExpression(n)||ts.isAsExpression(n)||ts.isTypeAssertionExpression(n)||ts.isNonNullExpression(n)))n=n.expression;return n;}
function literal(n){
  n=unwrap(n);
  if(ts.isStringLiteralLike(n)){requireShape(n.text.isWellFormed());return n.text;}
  if(ts.isNumericLiteral(n)){const value=Number(n.text);requireShape(Number.isFinite(value));return value;}
  if(n.kind===ts.SyntaxKind.TrueKeyword||n.kind===ts.SyntaxKind.FalseKeyword)return n.kind===ts.SyntaxKind.TrueKeyword;
  if(n.kind===ts.SyntaxKind.NullKeyword)return null;
  throw unsupported;
}
function json(n){
  n=unwrap(n);
  if(ts.isArrayLiteralExpression(n))return '['+n.elements.map(json).join(', ')+']';
  if(ts.isObjectLiteralExpression(n)){
    const keys=new Set();
    return '{'+n.properties.map(p=>{
      requireShape(ts.isPropertyAssignment(p)&&(ts.isIdentifier(p.name)||ts.isStringLiteral(p.name))&&p.name.text.isWellFormed()&&p.name.text!=='__proto__'&&!keys.has(p.name.text));
      keys.add(p.name.text);return rustString(p.name.text)+': '+json(p.initializer);
    }).join(', ')+'}';
  }
  const value=literal(n);
  if(typeof value==='number'){
    if(Number.isSafeInteger(value))return String(value)+'_i64';
    return String(value)+'_f64';
  }
  return typeof value==='string'?rustString(value):JSON.stringify(value);
}
function facts(i,values){return new Map([[i,new Set(values)]]);}
function intersect(a,b){
  const out=new Map(a);
  for(const [key,v] of b)out.set(key,new Set([...v].filter(x=>!a.has(key)||a.get(key).has(x))));
  return out;
}
function truth(code,yes=new Map(),no=new Map()){return {code,yes,no};}
function oneKind(i,accepted,code){
  return truth(code,facts(i,accepted),facts(i,kinds.filter(k=>!accepted.includes(k))));
}
function negate(r){return truth('!('+r.code+')',r.no,r.yes);}
function baseName(channel){return channel.toLowerCase().replace(/[^a-z0-9]/g,'_');}

export function lowerPayloadGuard(st,handler,checker,channel,index) {
  if(!ts.isIfStatement(st)||st.elseStatement)return;
  const body=ts.isBlock(st.thenStatement)&&st.thenStatement.statements.length===1?st.thenStatement.statements[0]:st.thenStatement;
  if(!ts.isThrowStatement(body)&&!ts.isReturnStatement(body))return;
  const params=handler.parameters.slice(1),used=new Set(),patterns=[];
  // The first parameter is the Electron event and deliberately has no value projection.
  function input(n){
    n=unwrap(n);requireShape(n&&ts.isIdentifier(n));
    const decl=checker.getSymbolAtLocation(n)?.declarations?.[0],i=params.indexOf(decl);
    requireShape(i>=0&&ts.isIdentifier(decl.name)&&!decl.dotDotDotToken&&!decl.initializer);
    used.add(i);return i;
  }
  function global(n,name){return ts.isIdentifier(n)&&n.text===name&&!checker.getSymbolAtLocation(n)?.declarations?.length;}
  function known(domain,i,k){const v=domain.get(i)??all;return v.size===1&&v.has(k);}
  const number=n=>Number.isInteger(n)?n.toFixed(1):String(n);
  function num(n,domain){
    n=unwrap(n);
    if(ts.isNumericLiteral(n)){const x=Number(n.text);requireShape(Number.isFinite(x));return number(x);}
    if(ts.isPropertyAccessExpression(n)&&n.name.text==='length'){
      const i=input(n.expression);requireShape(known(domain,i,'string'));
      return 'arg_'+i+'.and_then(Value::as_str).map_or(0, |s| s.encode_utf16().count()) as f64';
    }
    const i=input(n);requireShape(known(domain,i,'number'));return 'arg_'+i+'.and_then(Value::as_f64).unwrap_or(f64::NAN)';
  }
  function predicate(raw,domain){
    const n=unwrap(raw),K=ts.SyntaxKind;
    if(ts.isPrefixUnaryExpression(n)&&n.operator===K.ExclamationToken)return negate(predicate(n.operand,domain));
    if(ts.isBinaryExpression(n)){
      const op=n.operatorToken.kind;
      if(op===K.BarBarToken||op===K.AmpersandAmpersandToken){
        const left=predicate(n.left,domain),or=op===K.BarBarToken;
        const right=predicate(n.right,intersect(domain,or?left.no:left.yes));
        return truth('('+left.code+(or?' || ':' && ')+right.code+')',or?new Map():intersect(left.yes,right.yes),or?intersect(left.no,right.no):new Map());
      }
      if(op===K.EqualsEqualsEqualsToken||op===K.ExclamationEqualsEqualsToken){
        const left=unwrap(n.left),right=unwrap(n.right);
        let comparison;
        if(ts.isTypeOfExpression(left)){
          const i=input(left.expression),v=literal(right);
          requireShape(['object','undefined','boolean','number','string'].includes(v));
          const matches=v==='object'?['null','array','object']:v==='undefined'?['missing']:[v];
          requireShape(matches.every(x=>kinds.includes(x)));
          comparison=oneKind(i,matches,'js_type(arg_'+i+') == '+rustString(v));
        }else if(ts.isPropertyAccessExpression(left)&&left.name.text==='length'&&ts.isNumericLiteral(right)){
          comparison=truth('('+num(left,domain)+') == '+num(right,domain));
        }else{
          const i=input(left),v=literal(right),a='arg_'+i;
          if(v===null)comparison=oneKind(i,['null'],'matches!('+a+', Some(Value::Null))');
          else if(typeof v==='string')comparison=truth(a+'.and_then(Value::as_str) == Some('+rustString(v)+')',facts(i,['string']));
          else if(typeof v==='boolean')comparison=truth(a+'.and_then(Value::as_bool) == Some('+v+')',facts(i,['boolean']));
          else comparison=truth(a+'.and_then(Value::as_f64) == Some('+number(v)+')',facts(i,['number']));
        }
        return op===K.ExclamationEqualsEqualsToken?negate(comparison):comparison;
      }
      if([K.LessThanToken,K.GreaterThanToken,K.LessThanEqualsToken,K.GreaterThanEqualsToken].includes(op))
        return truth('('+num(n.left,domain)+') '+ts.tokenToString(op)+' ('+num(n.right,domain)+')');
    }
    if(ts.isCallExpression(n)&&!n.questionDotToken&&ts.isPropertyAccessExpression(n.expression)&&
       !n.expression.questionDotToken&&n.arguments.length===1){
      const e=n.expression,owner=unwrap(e.expression),key=e.name.text,i=input(n.arguments[0]),a='arg_'+i;
      if(global(owner,'Array')&&key==='isArray')return oneKind(i,['array'],'matches!('+a+', Some(Value::Array(_)))');
      if(global(owner,'Number')&&['isFinite','isInteger','isSafeInteger'].includes(key)){
        const check=key==='isFinite'?'f64::is_finite':'ported_runtime::scalar_ops::'+(key==='isInteger'?'integer':'safe_integer');
        return truth(a+'.and_then(Value::as_f64).is_some_and('+check+')',facts(i,['number']));
      }
      if(ts.isArrayLiteralExpression(owner)&&key==='includes'){
        const values=owner.elements.map(literal);requireShape(values.length&&values.every(x=>typeof x==='string'));
        return truth(a+'.and_then(Value::as_str).is_some_and(|s| ['+values.map(rustString).join(', ')+'].contains(&s))',facts(i,['string']));
      }
      if(owner.kind===K.RegularExpressionLiteral&&key==='test'){
        requireShape(known(domain,i,'string'));
        const shape=scalarRegex(owner.text);requireShape(shape&&!shape.global);
        const name='MATCH_'+patterns.length;
        patterns.push('static '+name+': std::sync::LazyLock<ported_runtime::scalar_pattern::Pattern> = std::sync::LazyLock::new(|| '+
          rustPattern(shape).replace('crate::','ported_runtime::')+');');
        return truth(a+'.and_then(Value::as_str).is_some_and(|s| '+name+'.test_str(s))');
      }
    }
    throw unsupported;
  }
  try {
    let terminal,kind;
    if(ts.isThrowStatement(body)){
      const e=unwrap(body.expression);
      requireShape(ts.isNewExpression(e)&&global(e.expression,'Error')&&e.arguments?.length===1);
      const message=literal(e.arguments[0]);requireShape(typeof message==='string');kind='throw';terminal=rustString(message);
    }else if(!body.expression){kind='return-undefined';}
    else{kind='return-json';terminal='serde_json::json!('+json(body.expression)+')';}
    const expr=predicate(st.expression,new Map()),ids=[...used].sort((a,b)=>a-b);requireShape(ids.length);
    const name='ipc_'+baseName(channel)+'_guard_'+index;
    const args=ids.map(i=>'arg_'+i+': Option<&Value>').join(', ');
    const dom=expr.no.get(ids[0]);
    const narrowed=ids.length===1&&dom?.size===1?[...dom][0]:null;
    const cast={string:['&str','as_str'],boolean:['bool','as_bool'],number:['f64','as_f64'],object:['&serde_json::Map<String, Value>','as_object']}[narrowed];
    const spec={function:name,statement:index,terminal:kind,arguments:ids.map(i=>({index:i,name:params[i].name.text})),narrowed:cast?narrowed:null};
    let signature,lines;
    if(cast&&kind!=='return-undefined'){
      signature='Result<'+cast[0]+', '+(kind==='throw'?"&'static str":'Value')+'>';
      const native='arg_'+ids[0]+'.and_then(Value::'+cast[1]+')';
      const cond=unwrap(st.expression);
      const typeReject=n=>ts.isBinaryExpression(n)&&n.operatorToken.kind===ts.SyntaxKind.ExclamationEqualsEqualsToken&&
        ts.isTypeOfExpression(unwrap(n.left))&&ts.isStringLiteralLike(unwrap(n.right))&&unwrap(n.right).text===narrowed;
      if(typeReject(cond))lines=[native+'.ok_or_else(|| '+terminal+')'];
      else if(ts.isBinaryExpression(cond)&&cond.operatorToken.kind===ts.SyntaxKind.BarBarToken&&typeReject(unwrap(cond.left))&&
        ts.isPrefixUnaryExpression(unwrap(cond.right))&&unwrap(cond.right).operator===ts.SyntaxKind.ExclamationToken&&
        ts.isCallExpression(unwrap(unwrap(cond.right).operand))&&patterns.length===1&&
        ts.isPropertyAccessExpression(unwrap(unwrap(cond.right).operand).expression)&&
        unwrap(unwrap(cond.right).operand).expression.expression.kind===ts.SyntaxKind.RegularExpressionLiteral)
        lines=[native+'.filter(|text| MATCH_0.test_str(text)).ok_or_else(|| '+terminal+')'];
      else lines=['if let Some(valid) = '+native+' {',
        '    if !('+expr.code+') { return Ok(valid); }','}', 'Err('+terminal+')'];
    }else if(kind==='throw'){signature="Result<(), &'static str>";lines=['if '+expr.code+' { Err('+terminal+') } else { Ok(()) }'];}
    else if(kind==='return-json'){signature='Option<Value>';lines=['if '+expr.code+' { Some('+terminal+') } else { None }'];}
    else {signature='bool';lines=[expr.code];}
    return {...spec,code:['pub(crate) fn '+name+'('+args+') -> '+signature+' {',...[...patterns,...lines].map(x=>'    '+x),'}'].join('\n')};
  }catch(e){if(e===unsupported)return {reason:'non-payload-condition-or-nonliteral-exit'};throw e;}
}

// These functions consume already evaluated numeric operands at the original
// call site. In particular, a captured native zoom factor is never fetched
// here or assumed to originate in the renderer.
export function lowerNumericNormalization(call,handler,checker,channel,index) {
  const expression=call.expression;
  if(!ts.isPropertyAccessExpression(expression)||expression.questionDotToken||call.questionDotToken||
    !ts.isIdentifier(expression.expression)||expression.expression.text!=='Math'||
    checker.getSymbolAtLocation(expression.expression)?.declarations?.length||call.arguments.length!==1)return;
  const operations={round:'js_round',floor:'f64::floor',ceil:'f64::ceil',trunc:'f64::trunc',abs:'f64::abs'};
  if(!Object.hasOwn(operations,expression.name.text))return;
  const inputs=new Map(),params=handler.parameters.slice(1);
  function numeric(n){
    n=unwrap(n);
    if(ts.isNumericLiteral(n)){const v=Number(n.text);requireShape(Number.isFinite(v));return Number.isInteger(v)?v.toFixed(1):String(v);}
    if(ts.isBinaryExpression(n)){
      requireShape([ts.SyntaxKind.AsteriskToken,ts.SyntaxKind.MinusToken,ts.SyntaxKind.SlashToken].includes(n.operatorToken.kind));
      return '('+numeric(n.left)+' '+ts.tokenToString(n.operatorToken.kind)+' '+numeric(n.right)+')';
    }
    requireShape(ts.isIdentifier(n));
    const d=checker.getSymbolAtLocation(n)?.declarations?.[0],i=params.indexOf(d);
    let sig;
    if(i>=0)sig={kind:'payload',index:i,name:n.text};
    else {
      requireShape(d&&ts.isVariableDeclaration(d)&&d.parent.flags&ts.NodeFlags.Const&&ts.isIdentifier(d.name)&&
        d.initializer&&d.getStart()>handler.getStart()&&d.end<n.getStart());
      sig={kind:'capture',name:d.name.text,initializer:d.initializer.getText()};
    }
    if(!inputs.has(d))inputs.set(d,{...sig,arg:'value_'+inputs.size});
    return inputs.get(d).arg;
  }
  try {
    const arg=numeric(call.arguments[0]),args=[...inputs.values()];
    requireShape(args.some(a=>a.kind==='payload'));
    const name='ipc_'+baseName(channel)+'_normalize_'+index;
    const method=operations[expression.name.text];
    return {function:name,terminal:'numeric-normalization',arguments:args,domain:'primitive-f64-operands-at-source-call',
      code:'pub(crate) fn '+name+'('+args.map(v=>v.arg+': f64').join(', ')+') -> f64 {\n    '+method+'('+arg+')\n}'};
  }catch(e){if(e===unsupported)return {reason:'normalization-needs-nonlocal-evaluation'};throw e;}
}
