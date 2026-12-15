import ts from 'typescript';
import {binding} from './electron-forwarding-shape.mjs';
import {units} from './language.mjs';
const K=ts.SyntaxKind;
export const unsupported=Symbol('unrepresented host expression');
export function need(v){if(!v)throw unsupported;return v;}
const key=s=>'WireText(vec!['+units(s).join(',')+'])';
const quoted=s=>'Value::Text('+key(s)+')';
const numeric=n=>{const b=Buffer.alloc(8);b.writeDoubleBE(n);return 'Value::Number(f64::from_bits(0x'+b.toString('hex')+'))';};
const val=(code,type='value')=>({code,type});
export function primitive(n){
  if(!n)return;
  if(ts.isStringLiteralLike(n))return val(quoted(n.text),'string');
  if(ts.isNumericLiteral(n))return val(numeric(Number(n.text)),'number');
  if(n.kind===K.TrueKeyword||n.kind===K.FalseKeyword)return val('Value::Boolean('+String(n.kind===K.TrueKeyword)+')','boolean');
  if(n.kind===K.NullKeyword)return val('Value::Null','null');
  if(ts.isPrefixUnaryExpression(n)&&n.operator===K.MinusToken&&ts.isNumericLiteral(n.operand))return val(numeric(-Number(n.operand.text)),'number');
}
// Own-data dictionaries model OrdinaryObject. The source checker separately
// limits String and Array access to indexed slots and length.
const forbidden=new Set(['constructor','__proto__','toString','toLocaleString','valueOf','hasOwnProperty',
  'isPrototypeOf','propertyIsEnumerable','__defineGetter__','__defineSetter__','__lookupGetter__','__lookupSetter__']);
const staticKey=k=>{need(typeof k==='string'&&!forbidden.has(k));return key(k);};
const nameKey=n=>(ts.isIdentifier(n)||ts.isStringLiteralLike(n)||ts.isNumericLiteral(n))?n.text:undefined;
const comparison=new Map([[K.LessThanToken,'<'],[K.GreaterThanToken,'>'],[K.LessThanEqualsToken,'<='],[K.GreaterThanEqualsToken,'>=']]);
const arithmetic=new Map([[K.MinusToken,'-'],[K.AsteriskToken,'*'],[K.SlashToken,'/'],[K.PercentToken,'%']]);
const predicate=new Set(['startsWith','endsWith']);
export function bodyCompiler(node,checker,constants,args){
  const local=new Map(constants),ops=new Set();let sequence=0,partial=false;
  function owner(n){return binding(n,checker);}
  function compilerLib(d){return /[\\/]typescript[\\/]lib[\\/]lib\.[a-z0-9.-]+\.d\.ts$/.test(d?.getSourceFile().fileName??'');}
  function free(n,name){if(!ts.isIdentifier(n)||n.text!==name)return false;const d=owner(n);return !d||compilerLib(d);}
  function fieldPermitted(base,name){
    const type=checker.getTypeAtLocation(base),types=type.isUnion()?type.types:[type];
    return types.every(t=>{
      if(t.flags&(ts.TypeFlags.Null|ts.TypeFlags.Undefined))return true;
      if(t.flags&ts.TypeFlags.StringLike)return name==='length'||/^(0|[1-9][0-9]*)$/.test(name);
      if(checker.isArrayType(t)||checker.isTupleType(t))return name==='length'||/^(0|[1-9][0-9]*)$/.test(name);
      if(t.flags&(ts.TypeFlags.Any|ts.TypeFlags.Unknown)||t.intrinsicName==='error')return false;
      const member=checker.getPropertyOfType(t,name);
      if(!member)return !!checker.getIndexTypeOfType(t,ts.IndexKind.String);
      const decls=member.declarations??[];
      return decls.length>0&&decls.every(d=>!compilerLib(d)&&(ts.isPropertySignature(d)||ts.isPropertyAssignment(d)||ts.isShorthandPropertyAssignment(d)));
    });
  }
  function builtinMethod(c){
    const t=checker.getTypeAtLocation(c.expression),m=checker.getPropertyOfType(checker.getNonNullableType(t),c.name.text);
    const ds=m?.declarations;
    return ds?.length&&ds.every(d=>compilerLib(d)&&ts.isInterfaceDeclaration(d.parent)&&
      (d.parent.name.text==='String'||c.name.text==='includes'&&['Array','ReadonlyArray'].includes(d.parent.name.text)));
  }
  const use=k=>ops.add(k);
  function expr(n,vars){
    const lit=primitive(n);if(lit)return lit;
    if(ts.isParenthesizedExpression(n)||ts.isSatisfiesExpression(n)||ts.isNonNullExpression(n))return expr(n.expression,vars);
    if(ts.isAsExpression(n)||ts.isTypeAssertionExpression(n)){
      // A checked project may use an assertion to refine a plugin or brand.
      // Runtime values are unchanged, but this does not certify the full ABI.
      partial=true;return expr(n.expression,vars);
    }
    if(ts.isIdentifier(n)){
      if(free(n,'undefined'))return val('Value::Undefined','undefined');
      const decl=owner(n),v=need(vars.get(decl));
      if(constants.has(decl))use('module-literal');
      return v;
    }
    if(ts.isPropertyAccessExpression(n)||ts.isElementAccessExpression(n)){
      const chain=[];let base=n;
      do {
        if(ts.isPropertyAccessExpression(base)){need(fieldPermitted(base.expression,base.name.text));chain.unshift({key:staticKey(base.name.text),optional:!!base.questionDotToken});}
        else{
          const k=base.argumentExpression;need(k&&(ts.isStringLiteralLike(k)||ts.isNumericLiteral(k)));
          need(fieldPermitted(base.expression,k.text));chain.unshift({key:staticKey(k.text),optional:!!base.questionDotToken});
        }
        base=base.expression;
      }while(ts.isPropertyAccessExpression(base)||ts.isElementAccessExpression(base));
      const v=expr(base,vars);partial=true;use('property');
      function read(i,b){if(i===chain.length)return b;const s=chain[i];
        if(s.optional)return '{ let receiver = '+b+'; if nullish(&receiver) { Value::Undefined } else { '+read(i+1,'get(receiver, '+s.key+')?')+' } }';
        return read(i+1,'get('+b+', '+s.key+')?');}
      return val(read(0,v.code));
    }
    if(ts.isTypeOfExpression(n))return val('type_name(&'+expr(n.expression,vars).code+')','string');
    if(ts.isPrefixUnaryExpression(n)){
      const v=expr(n.operand,vars);use('unary');
      if(n.operator===K.ExclamationToken)return val('Value::Boolean(!truth(&'+v.code+'))','boolean');
      need(n.operator===K.MinusToken||n.operator===K.PlusToken);if(v.type!=='number')partial=true;
      return val('Value::Number('+(n.operator===K.MinusToken?'-':'')+'numeric('+v.code+')?)','number');
    }
    if(ts.isConditionalExpression(n)){
      const check=expr(n.condition,vars),a=expr(n.whenTrue,vars),b=expr(n.whenFalse,vars);use('conditional');
      return val('if truth(&'+check.code+') { '+a.code+' } else { '+b.code+' }',a.type===b.type?a.type:'value');
    }
    if(ts.isBinaryExpression(n)){
      const a=expr(n.left,vars),b=expr(n.right,vars),op=n.operatorToken.kind;use('binary');
      if([K.AmpersandAmpersandToken,K.BarBarToken,K.QuestionQuestionToken].includes(op)){
        const cond=op===K.QuestionQuestionToken?'nullish(&left)':(op===K.BarBarToken?'!':'')+'truth(&left)';
        return val('{ let left = '+a.code+'; if '+cond+' { '+b.code+' } else { left } }',a.type===b.type?a.type:'value');
      }
      if(op===K.EqualsEqualsEqualsToken||op===K.ExclamationEqualsEqualsToken)
        return val('Value::Boolean('+(op===K.ExclamationEqualsEqualsToken?'!':'')+'equal(&('+a.code+'), &('+b.code+')))','boolean');
      if(op===K.PlusToken){
        if(a.type==='number'&&b.type==='number')return val('Value::Number(numeric('+a.code+')? + numeric('+b.code+')?)','number');
        if(!['boolean','number','null','undefined','string'].includes(a.type)||!['boolean','number','null','undefined','string'].includes(b.type)||
          a.type!=='string'&&b.type!=='string')partial=true;
        return val('concatenate('+a.code+', '+b.code+')?',a.type==='string'||b.type==='string'?'string':'value');
      }
      if(arithmetic.has(op)){
        if(a.type!=='number'||b.type!=='number')partial=true;
        return val('Value::Number(numeric('+a.code+')? '+arithmetic.get(op)+' numeric('+b.code+')?)','number');
      }
      if(comparison.has(op)){
        if(a.type!==b.type||!['number','string'].includes(a.type))partial=true;
        return val('Value::Boolean(match ('+a.code+', '+b.code+') { (Value::Number(a), Value::Number(b)) => a '+comparison.get(op)+' b, '+
          '(Value::Text(a), Value::Text(b)) => a.0 '+comparison.get(op)+' b.0, _ => return Err(EvaluationError::OutsideDomain) })','boolean');
      }
      throw unsupported;
    }
    if(ts.isTemplateExpression(n)){
      const parts=[key(n.head.text)];use('template');
      for(const s of n.templateSpans){const v=expr(s.expression,vars);if(v.type==='value')partial=true;parts.push('text('+v.code+')?',key(s.literal.text));}
      return val('template(vec!['+parts.join(', ')+'])','string');
    }
    if(ts.isObjectLiteralExpression(n)){
      use('record');partial=true;const body=['let mut fields = Vec::new();'];
      for(const p of n.properties){
        if(ts.isSpreadAssignment(p)){body.push('spread(&mut fields, '+expr(p.expression,vars).code+')?;');continue;}
        need(ts.isShorthandPropertyAssignment(p)||ts.isPropertyAssignment(p));need(!p.objectAssignmentInitializer);
        const k=need(nameKey(p.name));need(k!=='__proto__');
        let v;if(ts.isShorthandPropertyAssignment(p)){const d=checker.getShorthandAssignmentValueSymbol(p)?.declarations?.[0];v=need(vars.get(d));}
        else v=expr(p.initializer,vars);
        body.push('fields.push(('+key(k)+', '+v.code+'));');
      }
      return val('{ '+body.join(' ')+' record(fields) }','record');
    }
    if(ts.isArrayLiteralExpression(n)){
      use('array');partial=true;const slots=n.elements.map(e=>ts.isOmittedExpression(e)?'MaybeMissing::Missing':'MaybeMissing::Present('+expr(e,vars).code+')');
      return val('array(vec!['+slots.join(', ')+'])','array');
    }
    if(ts.isCallExpression(n)){
      need(!n.questionDotToken&&!n.typeArguments&&!n.arguments.some(ts.isSpreadElement));
      const c=n.expression,argc=n.arguments.length,x=n.arguments.map(v=>expr(v,vars));
      if(free(c,'Boolean')&&argc<=1)return val('Value::Boolean('+(argc?'truth(&'+x[0].code+')':'false')+')','boolean');
      if(free(c,'String')&&argc<=1){if(argc&&x[0].type==='value')partial=true;return argc?val('Value::Text(text('+x[0].code+')?)','string'):val(quoted(''),'string');}
      need(ts.isPropertyAccessExpression(c)&&!c.questionDotToken&&!(c.flags&ts.NodeFlags.OptionalChain));
      const op=c.name.text,base=c.expression;
      if(free(base,'Array')&&op==='isArray'&&argc===1){partial=true;return val('Value::Boolean(array_kind(&'+x[0].code+')?)','boolean');}
      if(free(base,'Number')&&['isFinite','isInteger','isSafeInteger','isNaN'].includes(op)&&argc===1)
        return val('Value::Boolean(match '+x[0].code+' { Value::Number(n) => '+({isFinite:'n.is_finite()',isInteger:'crate::scalar_ops::integer(n)',isSafeInteger:'crate::scalar_ops::safe_integer(n)',isNaN:'n.is_nan()'})[op]+', _ => false })','boolean');
      need(builtinMethod(c));
      const v=expr(base,vars);if(v.type!=='string')partial=true;
      if(op==='includes'&&argc===1){
        use('includes');if(x[0].type!=='string')partial=true;
        return val('Value::Boolean(includes('+v.code+', '+x[0].code+')?)','boolean');
      }
      use('string-method');
      const s='string('+v.code+')?.0';
      if(op==='trim'&&argc===0)return val('Value::Text(WireText(crate::scalar_ops::trim(&'+s+').to_vec()))','string');
      if(predicate.has(op)&&argc===1){if(x[0].type!=='string')partial=true;const find='string('+x[0].code+')?.0';
        return val('Value::Boolean('+(s+'.'+(op==='startsWith'?'starts_with':'ends_with')+'(&'+find+')')+')','boolean');}
      if((op==='slice'||op==='substring')&&argc<=2){
        if(x.some(v=>v.type!=='number'))partial=true;
        return val('Value::Text(WireText(crate::scalar_ops::'+op+'(&'+s+', '+(argc?'numeric('+x[0].code+')?':'0.0')+', '+(argc===2?'Some(numeric('+x[1].code+')?)':'None')+').to_vec()))','string');
      }
    }
    throw unsupported;
  }
  function statements(list,vars){
    let terminal=false;const lines=[];
    for(const st of list){
      need(!terminal);
      if(ts.isVariableStatement(st)){
        need((st.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const&&!st.modifiers);
        for(const d of st.declarationList.declarations){need(ts.isIdentifier(d.name)&&d.initializer&&!d.exclamationToken);const v=expr(d.initializer,vars),id='v'+sequence++;
          lines.push('let '+id+' = '+v.code+';');vars.set(d,val(id+'.clone()',v.type));use('const');}
      }else if(ts.isReturnStatement(st)){
        const v=st.expression?expr(st.expression,vars):val('Value::Undefined','undefined');lines.push('return Ok('+v.code+');');terminal=true;
      }else if(ts.isIfStatement(st)){
        const test=expr(st.expression,vars),branch=b=>statements(ts.isBlock(b)?b.statements:[b],new Map(vars)),a=branch(st.thenStatement),b=st.elseStatement&&branch(st.elseStatement);
        use('if');lines.push('if truth(&('+test.code+')) { '+a.lines.join(' ')+' }'+(b?' else { '+b.lines.join(' ')+' }':''));
        terminal=a.terminal&&!!b?.terminal;
      }else throw unsupported;
    }
    return {lines,terminal};
  }
  const prefix=[];
  for(const [i,p]of node.parameters.entries()){
    let v=args[i],id='arg'+i;let code=v.input;
    if(p.initializer){const d=expr(p.initializer,local);id='default'+i;prefix.push('let '+id+' = match '+code+' { Value::Undefined => '+d.code+', v => v };');code=id+'.clone()';use('default');partial=true;}
    local.set(p,val(code,v.domain));
  }
  const body=statements(node.body.statements,local);need(body.terminal);
  return {lines:[...prefix,...body.lines],fullDomain:!partial,operations:[...ops].sort()};
}
