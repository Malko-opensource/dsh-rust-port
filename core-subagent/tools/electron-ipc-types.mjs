import ts from 'typescript';
import {createHash} from 'node:crypto';
import {posix} from 'node:path';
import {clientResolver} from './client-modules.mjs';

export function ipcTypeProgram(sources,packages=new Map(),paths={}) {
  const options={target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,
    allowImportingTsExtensions:true,noEmit:true,skipLibCheck:true,strictNullChecks:true,allowJs:true};
  const roots=[],parsed=new Map();
  for(const [path,raw] of sources){
    if(!/\.(?:[cm]?[jt]s|[jt]sx)$/.test(path))continue;
    const tree=ts.createSourceFile(path,raw.toString(),ts.ScriptTarget.ES2022,true);
    if(tree.statements.some(s=>ts.isImportDeclaration(s)&&['electron','electron/main','electron/renderer'].includes(s.moduleSpecifier.text))){
      roots.push(path);parsed.set(path,tree);
    }
  }
  const host=ts.createCompilerHost(options);
  const portable=name=>name.replaceAll('\\','/');
  const libraryDir=posix.dirname(portable(ts.getDefaultLibFilePath(options)));
  const localLibrary=p=>p.startsWith(libraryDir+'/')&&/^lib\.[a-z.\d-]+\.d\.ts$/.test(posix.basename(p));
  const resolve=clientResolver(sources,packages,paths);
  host.getCurrentDirectory=()=>'/ipc-source';
  host.getSourceFile=(name,lang)=>{
    const path=portable(name).replace(/^\/ipc-source\//,'');
    if(parsed.has(path))return parsed.get(path);
    const raw=sources.get(path)??(localLibrary(path)?ts.sys.readFile(name):undefined);
    if(raw===undefined)return;
    const tree=ts.createSourceFile(path,raw.toString(),lang,true);
    parsed.set(path,tree);return tree;
  };
  host.resolveModuleNames=(names,parent)=>names.map(name=>{
    const p=resolve(name,portable(parent).replace(/^\/ipc-source\//,''));
    if(!p)return;
    return {resolvedFileName:p,extension:p.endsWith('.d.ts')?ts.Extension.Dts:p.endsWith('.tsx')?ts.Extension.Tsx:ts.Extension.Ts};
  });
  const program=ts.createProgram(roots,options,host);
  return {trees:roots.map(p=>program.getSourceFile(p)),checker:program.getTypeChecker()};
}

function unsupported(type,checker,reason='type') {
  return {kind:'unsupported',reason,display:checker.typeToString(type).slice(0,160)};
}

// Only closed, required field records and full scalar domains have a direct
// Rust data type. Unresolved imports, brands and open signatures remain visible.
export function plainType(checker,type,seen=new Set()) {
  if(!type)return {kind:'unsupported',reason:'missing-type'};
  const flag=ts.TypeFlags;
  for(const [mask,kind] of [[flag.Boolean,'boolean'],[flag.String,'string'],[flag.Number,'number'],[flag.Void,'void']])
    if(type.flags&mask)return {kind};
  if(!(type.flags&flag.Object)||seen.has(type)||seen.size>=12||checker.isArrayType(type)||checker.isTupleType(type)||
    type.getCallSignatures().length||type.getConstructSignatures().length||checker.getIndexInfosOfType(type).length)
    return unsupported(type,checker);
  const properties=checker.getPropertiesOfType(type);
  if(!properties.length||properties.length>64)return unsupported(type,checker);
  const fields=[];
  const next=new Set([...seen,type]);
  for(const property of properties){
    const declarations=property.declarations;
    const field=declarations?.[0];
    if(declarations?.length!==1||!field||!(ts.isPropertySignature(field)||ts.isPropertyAssignment(field)||ts.isShorthandPropertyAssignment(field))||
       field.questionToken||!ts.isIdentifier(field.name)&&!ts.isStringLiteral(field.name)||property.flags&ts.SymbolFlags.Optional)
      return unsupported(type,checker,'open-or-non-data-record');
    const typeOfField=field.type?checker.getTypeFromTypeNode(field.type):checker.getTypeOfSymbolAtLocation(property,field);
    const child=plainType(checker,typeOfField,next);
    if(child.kind==='unsupported'||child.kind==='void')return unsupported(type,checker,'non-data-field');
    fields.push({name:property.name,type:child});
  }
  return {kind:'record',fields};
}
export function samePlainType(a,b) {
  if(!a||!b||a.kind==='unsupported'||b.kind==='unsupported'||a.kind!==b.kind)return false;
  if(a.kind!=='record')return true;
  return a.fields.length===b.fields.length&&a.fields.every(f=>samePlainType(f.type,b.fields.find(g=>g.name===f.name)?.type));
}
function returnType(checker,f) {
  const sig=checker.getSignatureFromDeclaration(f);
  return sig&&checker.getReturnTypeOfSignature(sig);
}
function promisePayload(checker,type) {
  const promised=type&&checker.getPromisedTypeOfPromise(type);
  return promised?plainType(checker,promised):{kind:'unsupported',reason:'no-typed-promise'};
}
export function rendererSignature(n,checker) {
  const args=n.arguments.slice(1).map(a=>({name:ts.isIdentifier(a)?a.text:null,type:plainType(checker,checker.getTypeAtLocation(a))}));
  let expr=n,rtype;
  while(ts.isParenthesizedExpression(expr.parent))expr=expr.parent;
  if(ts.isAsExpression(expr.parent)||ts.isTypeAssertionExpression(expr.parent))rtype=checker.getTypeFromTypeNode(expr.parent.type);
  else{
    const outer=ts.isReturnStatement(expr.parent)&&ts.isBlock(expr.parent.parent)?expr.parent.parent.parent:expr.parent;
    if(ts.isFunctionLike(outer)){
      const type=checker.getContextualType(outer);
      const signatures=type?.getCallSignatures();
      if(signatures?.length===1)rtype=checker.getReturnTypeOfSignature(signatures[0]);
      else if(outer.type)rtype=checker.getTypeFromTypeNode(outer.type);
    }
  }
  return {args,reply:promisePayload(checker,rtype)};
}
function guardType(param,handler,checker) {
  if(!handler.body||!ts.isBlock(handler.body))return;
  // A normal-returning fallback (false, null, etc.) is a separate valid
  // response for malformed input. It cannot become a typed serde rejection.
  const event=handler.parameters[0]?.name;
  for(const s of handler.body.statements){
    if(!ts.isIfStatement(s)){
      let call=ts.isExpressionStatement(s)?s.expression:undefined;
      if(ts.isVariableStatement(s)&&s.declarationList.declarations.length===1&&s.declarationList.flags&ts.NodeFlags.Const)
        call=s.declarationList.declarations[0].initializer;
      if(call&&ts.isCallExpression(call)&&call.arguments.length===1&&ts.isIdentifier(call.arguments[0])&&event&&
         checker.getSymbolAtLocation(call.arguments[0])===checker.getSymbolAtLocation(event))continue;
      return;
    }
    if(s.elseStatement)return;
    const t=s.expression,block=s.thenStatement;
    const rejected=ts.isThrowStatement(block)||ts.isBlock(block)&&block.statements.length===1&&ts.isThrowStatement(block.statements[0]);
    if(!rejected||!ts.isBinaryExpression(t)||t.operatorToken.kind!==ts.SyntaxKind.ExclamationEqualsEqualsToken||
      !ts.isTypeOfExpression(t.left)||!ts.isIdentifier(t.left.expression)||!ts.isStringLiteral(t.right)||
      !['boolean','number','string'].includes(t.right.text))return;
    if(checker.getSymbolAtLocation(t.left.expression)===checker.getSymbolAtLocation(param.name))return {kind:t.right.text};
  }
}
export function ipcOwnerGuard(f,checker){
  if(!ts.isBlock(f.body))return;
  const first=f.body.statements[0];
  if(!first)return;
  let call=ts.isExpressionStatement(first)?first.expression:undefined;
  if(ts.isVariableStatement(first)&&first.declarationList.flags&ts.NodeFlags.Const&&first.declarationList.declarations.length===1)
    call=first.declarationList.declarations[0].initializer;
  if(!call||!ts.isCallExpression(call)||!ts.isIdentifier(call.expression)||call.arguments.length!==1||!ts.isIdentifier(call.arguments[0])||
    checker.getSymbolAtLocation(call.arguments[0])!==checker.getSymbolAtLocation(f.parameters[0].name))return;
  const decl=checker.getSymbolAtLocation(call.expression)?.valueDeclaration;
  if(!decl||!ts.isVariableDeclaration(decl)&&!ts.isFunctionDeclaration(decl))return;
  const lex=ts.createScanner(ts.ScriptTarget.Latest,true,ts.LanguageVariant.Standard,decl.getText()),tokens=[];
  for(let k=lex.scan();k!==ts.SyntaxKind.EndOfFileToken;k=lex.scan())tokens.push([k,lex.getTokenText()]);
  return {name:call.expression.text,sha256:createHash('sha256').update(JSON.stringify(tokens)).digest('hex')};
}
export function mainSignature(n,checker) {
  const f=n.arguments[1];
  if(!f||!(ts.isArrowFunction(f)||ts.isFunctionExpression(f))||!f.parameters.length)
    return {args:null,reply:{kind:'unsupported',reason:'unresolved-handler'}};
  const args=f.parameters.slice(1).map(p=>{
    const source=plainType(checker,checker.getTypeAtLocation(p.name));
    const narrowed=source.kind==='unsupported'&&p.type?.kind===ts.SyntaxKind.UnknownKeyword&&guardType(p,f,checker);
    return {name:ts.isIdentifier(p.name)?p.name.text:null,type:narrowed||source,...(narrowed?{guard:'throwing-typeof'}:{})};
  });
  const rt=returnType(checker,f);
  const result=rt&&(checker.getPromisedTypeOfPromise(rt)??rt);
  return {args,reply:plainType(checker,result),ownerGuard:ipcOwnerGuard(f,checker)};
}
