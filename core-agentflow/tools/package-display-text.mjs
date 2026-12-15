import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const displayTextPath='packages/boot/app-boot/src/package-meta.ts';
export const displayProfilePath='packages/boot/app-boot/src/profile.ts';
export const displayTextTarget='runtime/src/package_display_text.rs';
const expression=source=>ts.createSourceFile('expression.ts',source,ts.ScriptTarget.Latest,true);
function normalized(node){
  const tokens=[],scan=ts.createScanner(ts.ScriptTarget.Latest,true,ts.LanguageVariant.Standard,node.getText());
  while(scan.scan()!==ts.SyntaxKind.EndOfFileToken)tokens.push(scan.getTokenText());
  return JSON.stringify(tokens);
}
function check(node,fragment){
  if(!node||normalized(node)!==normalized(expression(fragment)))throw Error('Unsupported package metadata expression: '+fragment);
}
function dependencyFields(bytes){
  const file=ts.createSourceFile(displayProfilePath,bytes.toString(),ts.ScriptTarget.Latest,true);
  const fn=file.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name?.text==='profileDependencyNames');
  const statements=fn?.body?.statements;
  if(file.parseDiagnostics.length||statements?.length!==1||!ts.isReturnStatement(statements[0]))throw Error('Missing profile dependency fields');
  const list=statements[0].expression;
  if(!list||!ts.isArrayLiteralExpression(list)||!list.elements.length)throw Error('Unsupported profile dependency collection');
  return list.elements.map(item=>{
    if(!ts.isSpreadElement(item)||!ts.isCallExpression(item.expression)||item.expression.expression.getText()!=='Object.keys'||
       item.expression.arguments.length!==1)throw Error('Unsupported profile dependency source');
    const expression=item.expression.arguments[0];
    if(!ts.isBinaryExpression(expression)||expression.operatorToken.kind!==ts.SyntaxKind.QuestionQuestionToken||
       !ts.isObjectLiteralExpression(expression.right)||expression.right.properties.length||
       !ts.isPropertyAccessExpression(expression.left)||expression.left.expression.getText()!==fn.parameters[0].name.getText())
      throw Error('Unsupported profile dependency property');
    return expression.left.name.text;
  });
}

export function packageDisplayText(bytes,profile){
  const file=ts.createSourceFile(displayTextPath,bytes.toString(),ts.ScriptTarget.Latest,true);
  const find=name=>file.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name?.text===name);
  const language=file.statements.filter(ts.isVariableStatement).flatMap(s=>[...s.declarationList.declarations])
    .find(d=>d.name.getText()==='LANGUAGE_ID')?.initializer;
  if(!language||!ts.isRegularExpressionLiteral(language)||language.text!=='/^[A-Za-z]{2,8}(?:-[A-Za-z0-9]{1,8})*$/u')
    throw Error('Unsupported package locale identifier pattern');
  const func=find('localizedText');
  if(file.parseDiagnostics.length||!func||func.parameters.map(p=>p.name.getText()).join(',')!=='field,dictionaries,fallback,finalFallback')throw Error('Missing package locale map');
  const statements=func.body?.statements;
  if(statements?.length!==3)throw Error('Unsupported locale fallback statements');
  check(statements[0],`const entries = [...dictionaries].flatMap(([language, fields]): [string, string][] => {
    const value = fields[field]
    return value === undefined ? [] : [[language, value]]
  })`);
  check(statements[1],'if (entries.length === 0) return fallback');
  const result=statements[2].expression;
  if(!ts.isReturnStatement(statements[2])||!result||!ts.isObjectLiteralExpression(result)||result.properties.length!==2)throw Error('Unsupported locale record');
  const [head,spread]=result.properties;
  if(!ts.isPropertyAssignment(head)||!(ts.isIdentifier(head.name)||ts.isStringLiteral(head.name))||
      !/^[A-Za-z]{2,8}$/.test(head.name.text)||!ts.isSpreadAssignment(spread))throw Error('Unknown locale fallback key or spread order');
  check(head.initializer,'fallback ?? finalFallback');check(spread.expression,'Object.fromEntries(entries)');
  const calls=[];
  function visit(n){
    if(ts.isVariableDeclaration(n)&&ts.isIdentifier(n.name)&&n.initializer&&ts.isCallExpression(n.initializer)&&n.initializer.expression.getText()==='localizedText'){
      const [field,dict,fallback,last]=n.initializer.arguments;
      if(n.initializer.arguments.length!==4||!ts.isStringLiteral(field)||field.text!==n.name.text||!['title','description'].includes(field.text)||
          !ts.isCallExpression(fallback)||fallback.expression.getText()!=='fallbackText'||fallback.arguments.length!==1)throw Error('Unsupported locale field projection');
      check(dict,'dictionaries');
      const p=fallback.arguments[0];
      if(!ts.isPropertyAccessExpression(p)||!p.questionDotToken||p.expression.getText()!=='manifest')throw Error('Unknown manifest fallback');
      const defaultValue=ts.isStringLiteral(last)?rustString(last.text):last.getText()==='specifier'?'specifier':undefined;
      if(defaultValue===undefined)throw Error('Unsupported locale default');
      calls.push('('+rustString(field.text)+', '+rustString(p.name.text)+', '+defaultValue+')');
    }
    ts.forEachChild(n,visit);
  }
  visit(find('readPluginMeta'));
  if(calls.length!==2)throw Error('Missing package display fields');
  return [
    'use serde_json::{Map, Value};',
    'pub(super) const PROFILE_DEPENDENCY_FIELDS: &[&str] = &['+dependencyFields(profile).map(rustString).join(', ')+'];',
    'static LANGUAGE_ID: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new('+
      rustString(language.text.slice(1,-2))+').expect("generated language pattern"));',
    'pub(super) fn is_language_id(value: &str) -> bool { LANGUAGE_ID.is_match(value) }',
    "pub(super) fn fields(specifier: &str) -> [(&'static str, &'static str, &str); 2] {",
    '    ['+calls.join(', ')+']','}',
    'pub(super) fn localized_text(field: &str, dictionaries: &[(String, Map<String, Value>)], fallback: Option<&str>, final_fallback: &str) -> Option<Value> {',
    '    let mut entries = dictionaries.iter().filter_map(|(language, fields)| fields.get(field).map(|value| (language.clone(), value.clone()))).peekable();',
    '    if entries.peek().is_none() { return fallback.map(Value::from); }',
    '    let mut result = Map::new();',
    '    result.insert('+rustString(head.name.text)+'.into(), fallback.unwrap_or(final_fallback).into());',
    '    result.extend(entries);',
    '    Some(Value::Object(result))','}','',
  ].join('\n');
}
