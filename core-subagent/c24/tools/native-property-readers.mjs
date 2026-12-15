import ts from 'typescript';
import {createHash} from 'node:crypto';
import {wireModuleId} from './wire-catalog.mjs';

const K=ts.SyntaxKind;
const units=s=>Array.from({length:s.length},(_,i)=>s.charCodeAt(i)).join(', ');
const ordinary=/^(?:apps\/desktop|packages\/(?:attachment|boot|client|compaction|context|deliverables|document|host|llm|preset|schedule|sdk|session|session-query|storage|util|workspace)\/[\w-]+|packages\/api\/(?:account|conversation|job-controller|model-controller|session-controller|settings-controller|workspace-files))\/src\//;
export const propertyReaderInput=path=>ordinary.test(path)&&path.endsWith('.ts')&&!path.endsWith('.d.ts')&&
  !/(?:^|\/)(?:[\w-]*(?:remote-control|remote-connection|terminal|exec-runtime|script-realm)[\w-]*)(?:\/|$)/.test(path);
function unwrapped(node){
  while(node&&(ts.isParenthesizedExpression(node)||ts.isAsExpression(node)||ts.isTypeAssertionExpression(node)||
    ts.isNonNullExpression(node)||ts.isSatisfiesExpression(node)))node=node.expression;
  return node;
}
function oneBody(fn){
  if(!fn.body||fn.asteriskToken||fn.modifiers?.some(m=>m.kind===K.AsyncKeyword))return;
  if(!ts.isBlock(fn.body))return unwrapped(fn.body);
  const [s]=fn.body.statements;
  if(fn.body.statements.length===1&&ts.isReturnStatement(s))return unwrapped(s.expression);
}
function ownerName(node){
  for(let n=node;n;n=n.parent)if(n.name&&ts.isIdentifier(n.name))return n.name.text;
  return 'callback';
}
function readSite(fn,file){
  const body=oneBody(fn);
  if(!body||!ts.isPropertyAccessExpression(body)&&!ts.isElementAccessExpression(body))return;
  const receiver=unwrapped(body.expression);
  const prop=ts.isPropertyAccessExpression(body)?body.name:body.argumentExpression;
  if(!prop||(ts.isPropertyAccessExpression(body)?!ts.isIdentifier(prop):!ts.isStringLiteralLike(prop)))return;
  const getter=ts.isGetAccessorDeclaration(fn);
  // Setters, defaults, rest arguments, destructuring, decorators, yield and
  // await add call-entry work which this single observation does not perform.
  if(getter){
    if(receiver.kind!==K.ThisKeyword||fn.parameters.length||!ts.isIdentifier(fn.name))return;
  }else{
    const [arg]=fn.parameters;
    if(fn.parameters.length!==1||!ts.isIdentifier(arg.name)||arg.initializer||arg.dotDotDotToken||arg.modifiers?.length||
      !ts.isIdentifier(receiver)||receiver.text!==arg.name.text||receiver.text==='this')return;
  }
  if(ts.canHaveDecorators(fn)&&ts.getDecorators(fn)?.length)return;
  const start=fn.getStart(file),name=ownerName(fn),field=prop.text;
  const id=createHash('sha256').update(file.fileName+'#'+start).digest('hex').slice(0,14);
  // The site also identifies identical callbacks at different positions.
  return {name,kind:getter?'getter':ts.isArrowFunction(fn)?'arrow':'function',field,optional:!!body.questionDotToken,
    line:file.getLineAndCharacterOfPosition(start).line+1,start,end:fn.end,rust:'read_'+name.replace(/[^A-Za-z0-9_]/g,'_').toLowerCase()+'_'+id};
}

// The original receiver owns [[Get]]. Reading through that same object keeps
// prototypes, getters, proxies, returned identity and thrown values observable.
// A non-null primitive needs ECMAScript boxing and belongs outside this ABI.
export function nativePropertyReaders(path,source){
  if(!propertyReaderInput(path))return;
  const file=ts.createSourceFile(path,source.toString(),ts.ScriptTarget.Latest,true);
  if(file.parseDiagnostics.length||file.isDeclarationFile)return;
  const readers=[];
  function visit(node){
    if(ts.isArrowFunction(node)||ts.isFunctionDeclaration(node)||ts.isFunctionExpression(node)||ts.isGetAccessorDeclaration(node)||ts.isMethodDeclaration(node)){
      const site=readSite(node,file);if(site)readers.push(site);
    }
    ts.forEachChild(node,visit);
  }
  visit(file);
  if(!readers.length)return;
  const module=wireModuleId(path),target='runtime/src/property_readers/'+module+'.rs';
  const rust=['use crate::native_callback_exception::CallbackException;',
    'use crate::native_property_values::{PropertyKey, PropertyValue};',''];
  for(const r of readers){
    rust.push('#[doc = '+JSON.stringify(r.kind+' '+r.name+' at '+path+':'+r.line+'; the original object owns the property read.')+']',
      'pub fn '+r.rust+'(receiver: &PropertyValue) -> Option<Result<PropertyValue, CallbackException>> {');
    if(r.optional)rust.push('    if receiver.is_null() || receiver.js_typeof() == "undefined" {',
      '        return Some(Ok(PropertyValue::undefined()));','    }');
    rust.push('    let read = receiver.getter()?;','    Some(read(PropertyKey::Text(&['+units(r.field)+'])))','}','');
  }
  return {path,module,target,rust:rust.join('\n'),readers};
}
