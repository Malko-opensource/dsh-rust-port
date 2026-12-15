import ts from 'typescript';
import {createHash} from 'node:crypto';
import {rustString} from './contracts.mjs';
import {systemAdmissionSources,checkSystemAdmission} from './v4-system-admission.mjs';

const base='packages/session/session-format-v3-to-v4/src/';
export const toolResultSource=base+'fork-result.ts';
const roleSource=base+'tool-role.ts';
export const toolResultSources=[toolResultSource,roleSource,...systemAdmissionSources];
export const toolResultTarget='runtime/src/session_generation/tool_result_contract.rs';
const printer=ts.createPrinter({removeComments:true});
const print=(node,src)=>printer.printNode(ts.EmitHint.Unspecified,node,src);
function need(ok,what){if(!ok)throw Error('Unsupported V4 tool result '+what);return ok;}
const isId=(node,name)=>ts.isIdentifier(node)&&node.text===name;

// A pinned lexical skeleton binds the handwritten JSON primitives to their
// original owners. Conditions and error messages are compiled separately below.
function selected(sources,path,name){
  const src=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  const fn=src.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name?.text===name);
  need(!src.parseDiagnostics.length&&fn?.body,'declaration '+name);
  const imports=src.statements.filter(ts.isImportDeclaration);
  const run=src.statements.filter(s=>!imports.includes(s)&&s!==fn);
  const context=[...imports,...run].map(n=>print(n,src));
  const header=ts.factory.updateFunctionDeclaration(fn,fn.modifiers,fn.asteriskToken,fn.name,fn.typeParameters,fn.parameters,fn.type,undefined);
  context.push(print(header,src));
  return {src,fn,context};
}
function check(context,expected){
  const hash=createHash('sha256').update(context.join('\n')).digest('hex');
  need(hash===expected,'binding or initialization '+hash);
}
const nameOf=n=>n.text.replace(/[A-Z]/g,s=>'_'+s.toLowerCase());
const types={string:'text',boolean:'boolean'};
function outer(code){return code.startsWith('(')&&code.endsWith(')')?code.slice(1,-1):code;}
function condition(n){
  if(ts.isPrefixUnaryExpression(n)&&n.operator===ts.SyntaxKind.ExclamationToken)return '!('+condition(n.operand)+')';
  if(ts.isCallExpression(n)&&ts.isIdentifier(n.expression)&&isId(n.expression,'isSessionFormatJsonObject')){
    need(n.arguments.length===1,'isObject arguments');return value(n.arguments[0])+'.is_some_and(is_object)';
  }
  if(ts.isCallExpression(n)&&n.expression.getText()==='Array.isArray'&&n.arguments.length===1){
    return value(n.arguments[0])+'.and_then(JsonRef::items).is_some()';
  }
  if(ts.isCallExpression(n)&&n.expression.getText()==='content.some'){
    need(n.arguments.length===1&&ts.isArrowFunction(n.arguments[0])&&n.arguments[0].parameters.length===1&&isId(n.arguments[0].parameters[0].name,'block'),'content.some callback');
    return 'content.and_then(JsonRef::items).is_some_and(|mut items| items.any(|item| { let block = Some(item); '+outer(condition(n.arguments[0].body))+' }))';
  }
  if(ts.isBinaryExpression(n)){
    const {left,right}=n,operator=n.operatorToken.kind,S=ts.SyntaxKind;
    if(operator===S.BarBarToken||operator===S.AmpersandAmpersandToken)return '('+condition(left)+(operator===S.BarBarToken?' || ':' && ')+condition(right)+')';
    const ne=operator===S.ExclamationEqualsEqualsToken;
    need(ne||operator===S.EqualsEqualsEqualsToken,'comparison');
    let test;
    if(ts.isTypeOfExpression(left)&&ts.isStringLiteral(right)&&Object.hasOwn(types,right.text))test=value(left.expression)+'.and_then(JsonRef::'+types[right.text]+').is_some()';
    else if(ts.isPropertyAccessExpression(left)&&left.name.text==='length'&&ts.isNumericLiteral(right)&&right.text==='0'){
      test=value(left.expression)+'.and_then(JsonRef::text).is_some_and(|s| s.0.is_empty())';
    }else if(ts.isStringLiteral(right))test='equal('+value(left)+', '+rustString(right.text)+')';
    else if(isId(right,'undefined'))test=value(left)+'.is_none()';
    else if(right.kind===S.TrueKeyword)test=value(left)+'.and_then(JsonRef::boolean) == Some(true)';
    else if(isId(left,'sourceCallId')&&isId(right,'toolCallId'))test='source_call_id.and_then(JsonRef::text) == tool_call_id.and_then(JsonRef::text)';
    else throw Error('Unsupported V4 tool result equality '+n.getText());
    return ne?'!('+test+')':test;
  }
  throw Error('Unsupported V4 tool result condition '+n.getText());
}
function value(n){
  if(ts.isIdentifier(n)&&['event','data','message','id','role','toolCallId','source','isError','content','sourceCallId','block'].includes(n.text))return nameOf(n);
  if((ts.isElementAccessExpression(n)&&ts.isStringLiteral(n.argumentExpression))||ts.isPropertyAccessExpression(n)){
    return value(n.expression)+'.and_then(|v| v.member('+rustString((n.argumentExpression??n.name).text)+'))';
  }
  throw Error('Unsupported V4 tool result operand '+n.getText());
}
export function toolResultContract(sources){
  checkSystemAdmission(sources); // Includes the codec and detached dispatch orders, ordinary-message and source guards.
  const {fn,src,context}=selected(sources,roleSource,'assertV4ToolResultMessage');
  const lines=['// Generated from V4 tool-role.ts and fork-result.ts.','pub fn assert_tool_result_message(event: Option<JsonRef<\'_>>) -> Result<(), NativeError> {',
    '    if event.is_none_or(|v| v.kind() == JsonKind::Null) { return Err(null_event(event.is_some())); }'];
  const declarations=[];
  for(const node of fn.body.statements){
    if(ts.isVariableStatement(node)){
      declarations.push(print(node,src));
      const [decl]=node.declarationList.declarations;
      if(decl.name.text==='subject'){
        lines.push('    let mut subject = WireText::from("format v4 tool/result at seq ");','    append_js_text(&mut subject.0, event.and_then(|r| r.member("seq")))?;');
      }else if(decl.name.text==='sourceCallId'){
        lines.push('    let source_call_id = source.and_then(|s| s.member("callId"));');
      }else lines.push('    let '+nameOf(decl.name)+' = '+value(decl.initializer)+';');
      continue;
    }
    need(ts.isIfStatement(node)&&!node.elseStatement,'tool guard');
    const then=ts.isBlock(node.thenStatement)?node.thenStatement.statements[0]:node.thenStatement;
    if(ts.isReturnStatement(then)){
      context.push(print(node,src));
      lines.push('    if '+outer(condition(node.expression))+' { return Ok(()); }');
    }else{
      need(ts.isThrowStatement(then)&&ts.isNewExpression(then.expression)&&isId(then.expression.expression,'SessionFormatError')&&then.expression.arguments.length===1,'throw');
      if(ts.isBlock(node.thenStatement))need(node.thenStatement.statements.length===1,'extra throw statements');
      const msg=then.expression.arguments[0];
      need(ts.isTemplateExpression(msg)&&msg.head.text===''&&msg.templateSpans.length===1&&isId(msg.templateSpans[0].expression,'subject'),'tool diagnostic');
      // Prove type narrowing and the finite set of in-scope locals at this exact guard.
      context.push(declarations.join('\n')+'\n'+print(node.expression,src));
      lines.push('    if '+outer(condition(node.expression))+' { return Err(field_failure(&subject, '+rustString(msg.templateSpans[0].literal.text)+')); }');
    }
  }
  check([...context,...declarations],'d4005f43c1b7927e2357f5cb9e8cf8b2685ac5f4e3d09cd625cee4b61f154073');
  lines.push('    Ok(())','}');
  const fork=selected(sources,toolResultSource,'assertV4ForkResult');
  const body=fork.fn.body.statements,final=body.at(-1);
  need(ts.isIfStatement(final)&&!final.elseStatement&&ts.isBlock(final.thenStatement)&&final.thenStatement.statements.length===1,'fork guard');
  const fail=final.thenStatement.statements[0];
  need(ts.isThrowStatement(fail)&&ts.isNewExpression(fail.expression)&&isId(fail.expression.expression,'SessionFormatError')&&
    fail.expression.arguments.length===1&&ts.isStringLiteral(fail.expression.arguments[0]),'fork diagnostic');
  check([...fork.context,...body.slice(0,-1).map(n=>print(n,fork.src)),print(final.expression,fork.src)],'12a0162b04f6056780db73db697a43ba53a4a55b85232f26617e4c335c570fdd');
  lines.push('const FORK_ERROR: &str = '+rustString(fail.expression.arguments[0].text)+';');
  return lines.join('\n')+'\n';
}
