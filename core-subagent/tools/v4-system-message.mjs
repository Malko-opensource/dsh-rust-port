import ts from 'typescript';
import {createHash} from 'node:crypto';
import {binding,preloadChecker,untyped} from './electron-forwarding-shape.mjs';
import {rustString} from './contracts.mjs';
import {checkSystemAdmission,systemAdmissionSources} from './v4-system-admission.mjs';
import {wireModuleId} from './wire-catalog.mjs';

export const systemMessageSource='packages/session/session-format-v3-to-v4/src/system-message.ts';
export const systemMessageSources=[systemMessageSource,...systemAdmissionSources];
export const systemMessageTarget='runtime/src/session_generation/system_message_fields.rs';
const format='packages/session/session-format/src/';
const S=ts.SyntaxKind;
function need(value,description){if(!value)throw Error('Unsupported V4 system field '+description);return value;}
const id=n=>n&&ts.isIdentifier(n);
const str=n=>ts.isStringLiteral(n)&&n.text.isWellFormed();
const string=n=>rustString(need(str(n),'string literal')&&n.text);
const call=(n,count)=>ts.isCallExpression(n)&&!n.questionDotToken&&!n.typeArguments&&n.arguments.length===count;
const member=(n,k)=>ts.isPropertyAccessExpression(n)&&!n.questionDotToken&&n.name.text===k;

// Compile the record validators, including control flow and property inspection order.
// The three primitive helpers additionally pin their exception types and short-circuiting.
export function systemMessageContract(sources){
  const input=sources.get(systemMessageSource);
  const src=ts.createSourceFile(systemMessageSource,input.toString(),ts.ScriptTarget.Latest,true);
  need(!src.parseDiagnostics.length,'syntax');
  const checker=preloadChecker(new Map([[src.fileName,src]])),owners=new Map(),functions=new Map();
  const printer=ts.createPrinter({removeComments:true});
  for(const s of src.statements){
    if(ts.isImportDeclaration(s)){
      need(s.moduleSpecifier.text==='@deepseek-ai/dsh-session-format'&&!s.attributes&&!s.importClause?.isTypeOnly&&
        !s.importClause?.name&&ts.isNamedImports(s.importClause.namedBindings),'import');
      for(const spec of s.importClause.namedBindings.elements){
        const key=(spec.propertyName??spec.name).text;
        need(!spec.isTypeOnly&&['SessionFormatError','isSessionFormatJsonObject','sessionFormatCount'].includes(key),'import owner');
        owners.set(spec,key);
      }
    }else{
      need(ts.isFunctionDeclaration(s)&&id(s.name)&&!functions.has(s.name.text)&&s.body&&!s.typeParameters&&!s.asteriskToken,'module binding');
      functions.set(s.name.text,s);owners.set(s,s.name.text);
    }
  }
  const primitive=['record','string','positive'];
  const key=n=>id(n)?owners.get(binding(n,checker)):undefined;
  need(functions.size===5&&['image','assertV4SystemMessageFields',...primitive].every(x=>functions.has(x)),'module inventory');
  const digest=createHash('sha256').update(primitive.map(n=>printer.printNode(ts.EmitHint.Unspecified,functions.get(n),src)).join('\n')).digest('hex');
  need(digest==='285223d306fb9fcc5aa19e8575b339ad759c3336b8535ab73029c86c9649ea5c','primitive semantics '+digest);
  // The fingerprint covers primitive expressions. Resolve their imported callees
  // separately because an import may have been renamed to a different owner.
  const objectCall=functions.get('record').body.statements[0].expression.operand;
  const countCall=functions.get('positive').body.statements[0].expression.left;
  need(key(objectCall.expression)==='isSessionFormatJsonObject'&&key(countCall.expression)==='sessionFormatCount','primitive callees');
  const template=name=>{
    const fail=functions.get(name).body.statements[0].thenStatement;
    need(ts.isThrowStatement(fail)&&ts.isNewExpression(fail.expression)&&key(fail.expression.expression)==='SessionFormatError','primitive throw');
    const msg=fail.expression.arguments[0];
    const parts=[msg.head.text,...msg.templateSpans.map(span=>span.literal.text)];
    return rustString(parts.join('{}'));
  };
  const code=[
    '// Generated from the released V4 system-message field validator.',
    'use crate::error_classes::{NativeError, '+wireModuleId(format+'error.ts')+'::SessionFormatError};',
    'use crate::session_format_json::{count, is_object};','use crate::wire::WireText;','use crate::wire_json::JsonRef;',
    'fn failure(message: &str) -> NativeError { SessionFormatError(Some(&WireText::from(message)), None) }',
    'fn record<\'a>(value: Option<JsonRef<\'a>>, subject: &str) -> Result<Option<JsonRef<\'a>>, NativeError> {',
    '    if value.is_some_and(is_object) { Ok(value) } else { Err(failure(&format!('+template('record')+', subject))) }','}',
    'fn string(value: Option<JsonRef<\'_>>, subject: &str, nonempty: bool) -> Result<(), NativeError> {',
    '    if value.and_then(JsonRef::text).is_some_and(|s| !nonempty || !s.0.is_empty()) { return Ok(()); }',
  ];
  const ending=functions.get('string').body.statements[0].thenStatement.expression.arguments[0].templateSpans[1].expression;
  code.push('    Err(failure(&format!('+template('string')+', subject, if nonempty { '+string(ending.whenTrue)+' } else { '+string(ending.whenFalse)+' })))','}',
    'fn positive(value: Option<JsonRef<\'_>>, subject: &str) -> Result<(), NativeError> {',
    '    if count(value, &WireText::from(subject).0)? == 0 { return Err(failure(&format!('+template('positive')+', subject))); }','    Ok(())','}',
    'fn equal(value: Option<JsonRef<\'_>>, expected: &str) -> bool { value.and_then(JsonRef::text).is_some_and(|v| v.0.iter().copied().eq(expected.encode_utf16())) }');
  for(const name of ['image','assertV4SystemMessageFields']){
    const fn=functions.get(name),publicFn=name!=='image';
    need(fn.parameters.length===1&&fn.parameters[0].type.kind===S.UnknownKeyword&&id(fn.parameters[0].name)&&
      fn.type.kind===S.VoidKeyword&&!fn.parameters[0].initializer&&!fn.parameters[0].dotDotDotToken&&!fn.parameters[0].questionToken&&!fn.parameters[0].modifiers&&(publicFn?fn.modifiers?.length===1&&fn.modifiers[0].kind===S.ExportKeyword:!fn.modifiers),'validator declaration');
    const env=new Map(),objects=new Set(),arrays=new Set();
    const restoreArrays=before=>{arrays.clear();for(const item of before)arrays.add(item);};
    const set=(d,rust)=>{need(!env.has(d)&&id(d.name),'local binding');env.set(d,rust);};
    const simple=n=>need(id(n)&&env.get(binding(n,checker)),'bound value');
    const actual=fn.parameters[0];set(actual,'value');
    let dataAccess;
    function val(n){
      if(n===dataAccess)return 'data';
      n=untyped(n);
      if(id(n))return simple(n);
      if(ts.isElementAccessExpression(n)&&!n.questionDotToken&&str(n.argumentExpression)){
        need(id(n.expression)&&objects.has(binding(n.expression,checker)),'field access without a checked record');
        return val(n.expression)+'.and_then(|r| r.member('+string(n.argumentExpression)+'))';
      }
      if(call(n,2)&&key(n.expression)==='record')return 'record('+val(n.arguments[0])+', '+string(n.arguments[1])+')?';
      throw Error('Unsupported V4 system field expression '+n.getText(src));
    }
    const isArray=n=>call(n,1)&&member(n.expression,'isArray')&&id(n.expression.expression)&&n.expression.expression.text==='Array'&&!binding(n.expression.expression,checker);
    function cond(n){
      if(ts.isPrefixUnaryExpression(n)&&n.operator===S.ExclamationToken)return '!('+cond(n.operand)+')';
      if(isArray(n))return val(n.arguments[0])+'.and_then(JsonRef::items).is_some()';
      if(ts.isBinaryExpression(n)&&n.operatorToken.kind===S.ExclamationEqualsEqualsToken){
        if(str(n.right))return '!equal('+val(n.left)+', '+string(n.right)+')';
        need(id(n.right)&&n.right.text==='undefined'&&!binding(n.right,checker),'undefined comparison');return val(n.left)+'.is_some()';
      }
      if(call(n,1)&&member(n.expression,'includes')&&ts.isArrayLiteralExpression(n.expression.expression)&&n.expression.expression.elements.every(str)){
        return '['+n.expression.expression.elements.map(string).join(', ')+'].iter().any(|label| equal('+val(n.arguments[0])+', label))';
      }
      throw Error('Unsupported V4 system field condition '+n.getText(src));
    }
    const emit=(indent,line)=>code.push('    '.repeat(indent)+line);
    function statement(s,indent){
      if(ts.isBlock(s)){for(const child of s.statements)statement(child,indent);return;}
      if(ts.isVariableStatement(s)){
        const ds=s.declarationList;need(ds.declarations.length===1&&(ds.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const,'const');
        const d=ds.declarations[0];need(id(d.name)&&!d.type&&d.initializer,'const initializer');
        const initial=val(d.initializer);set(d,'v_'+d.name.text);
        if(call(d.initializer,2)&&key(d.initializer.expression)==='record')objects.add(d);
        emit(indent,'let '+env.get(d)+' = '+initial+';');return;
      }
      if(ts.isIfStatement(s)){
        need(!s.elseStatement,'guard alternative');const before=new Set(arrays);emit(indent,'if '+cond(s.expression)+' {');statement(s.thenStatement,indent+1);emit(indent,'}');restoreArrays(before);
        if(ts.isPrefixUnaryExpression(s.expression)&&s.expression.operator===S.ExclamationToken&&isArray(s.expression.operand)&&
           ts.isThrowStatement(s.thenStatement))arrays.add(binding(s.expression.operand.arguments[0],checker));
        return;
      }
      if(ts.isThrowStatement(s)){
        const exc=s.expression;need(ts.isNewExpression(exc)&&key(exc.expression)==='SessionFormatError'&&exc.arguments?.length===1,'throw');
        emit(indent,'return Err(failure('+string(exc.arguments[0])+'));');return;
      }
      if(ts.isExpressionStatement(s)){
        const c=s.expression;need(ts.isCallExpression(c),'validation call');const target=key(c.expression),args=c.arguments;
        if(target==='sessionFormatCount'){
          need(call(c,2),'count arguments');emit(indent,'count('+val(args[0])+', &WireText::from('+string(args[1])+').0)?;');return;
        }
        if(target==='string'){
          need(call(c,2)||call(c,3)&&[S.TrueKeyword,S.FalseKeyword].includes(args[2].kind),'string arguments');
          emit(indent,'string('+val(args[0])+', '+string(args[1])+', '+(args[2]?.kind===S.TrueKeyword)+')?;');return;
        }
        if(target==='positive'){need(call(c,2),'positive arguments');emit(indent,'positive('+val(args[0])+', '+string(args[1])+')?;');return;}
        need(target==='image'&&call(c,1)&&publicFn,'image arguments');emit(indent,'image('+val(args[0])+')?;');return;
      }
      if(ts.isForOfStatement(s)){
        need(!s.awaitModifier&&ts.isVariableDeclarationList(s.initializer)&&(s.initializer.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const&&
          s.initializer.declarations.length===1&&arrays.has(binding(s.expression,checker)),'checked array iteration');
        const d=s.initializer.declarations[0];set(d,'Some(item)');emit(indent,'for item in '+val(s.expression)+'.and_then(JsonRef::items).expect("checked array") {');
        const before=new Set(arrays);statement(s.statement,indent+1);emit(indent,'}');restoreArrays(before);return;
      }
      if(ts.isSwitchStatement(s)){
        emit(indent,'let tag = '+val(s.expression)+';');
        let alternatives=[],seen=false,ended=false;
        for(const clause of s.caseBlock.clauses){
          need(!ended,'unreachable switch case');
          if(ts.isDefaultClause(clause)){need(!alternatives.length&&clause.statements.length===1&&ts.isBreakStatement(clause.statements[0]),'extension fallback');ended=true;continue;}
          alternatives.push('equal(tag, '+string(clause.expression)+')');
          if(!clause.statements.length)continue;
          const last=clause.statements.at(-1);need(ts.isThrowStatement(last)||ts.isBreakStatement(last)&&!last.label,'switch termination');
          emit(indent,(seen?'else if ':'if ')+alternatives.join(' || ')+' {');
          const before=new Set(arrays);for(const child of clause.statements){if(child!==last||!ts.isBreakStatement(last))statement(child,indent+1);}
          restoreArrays(before);emit(indent,'}');seen=true;alternatives=[];
        }
        need(!alternatives.length&&ended,'switch fallback');return;
      }
      throw Error('Unsupported V4 system field statement '+s.getText(src));
    }
    const body=[...fn.body.statements];
    if(publicFn){
      const guard=body.shift(),g=guard.expression;
      need(ts.isIfStatement(guard)&&!guard.elseStatement&&ts.isReturnStatement(guard.thenStatement)&&!guard.thenStatement.expression&&
        ts.isBinaryExpression(g)&&g.operatorToken.kind===S.BarBarToken&&ts.isPrefixUnaryExpression(g.left)&&g.left.operator===S.ExclamationToken&&
        call(g.left.operand,1)&&key(g.left.operand.expression)==='isSessionFormatJsonObject'&&binding(g.left.operand.arguments[0],checker)===actual,'event guard');
      const cmp=g.right;need(ts.isBinaryExpression(cmp)&&cmp.operatorToken.kind===S.ExclamationEqualsEqualsToken&&ts.isElementAccessExpression(cmp.left)&&
        binding(cmp.left.expression,checker)===actual&&cmp.left.argumentExpression.text==='type'&&cmp.right.text==='system/message','event discriminator');
      const first=body[0].declarationList?.declarations[0]?.initializer;
      need(first&&call(first,2)&&key(first.expression)==='record','data projection');
      dataAccess=first.arguments[0];need(ts.isElementAccessExpression(dataAccess)&&binding(dataAccess.expression,checker)===actual&&dataAccess.argumentExpression.text==='data','event payload');
      // The standalone payload entry skips only the discriminant the caller already checked.
      env.delete(actual);
      checkSystemAdmission(sources);
      code.push('pub fn assert_system_message_fields(row: Option<JsonRef<\'_>>) -> Result<(), NativeError> {',
        '    if !row.is_some_and(is_object) || !equal(row.and_then(|r| r.member("type")), "system/message") { return Ok(()); }',
        '    check_data(row.and_then(|r| r.member("data")))','}',
        'fn check_data(data: Option<JsonRef<\'_>>) -> Result<(), NativeError> {');
    }else code.push('fn image(value: Option<JsonRef<\'_>>) -> Result<(), NativeError> {');
    for(const item of body)statement(item,1);emit(1,'Ok(())');code.push('}');
  }
  return code.join('\n')+'\n';
}
