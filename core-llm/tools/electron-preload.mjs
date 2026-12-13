import {posix} from 'node:path';
import ts from 'typescript';
import {binding,untyped,forwardingShape,preloadChecker} from './electron-forwarding-shape.mjs';
import {inspectPreloadListeners} from './electron-preload-listeners.mjs';
import {mountedElectronForwarders} from './electron-preload-carriers.mjs';

const electron = n => ts.isStringLiteralLike(n) && ['electron', 'electron/renderer'].includes(n.text);
const parse = (p,raw) => ts.createSourceFile(p,raw.toString(),ts.ScriptTarget.Latest,true);
function visit(n, fn) { fn(n); ts.forEachChild(n, child => visit(child,fn)); }
function member(n) {
  if(ts.isPropertyAccessExpression(n)) return n.name.text;
  if(ts.isElementAccessExpression(n)&&ts.isStringLiteralLike(n.argumentExpression))return n.argumentExpression.text;
}
export function electronReceiver(node,checker,service='ipcRenderer') {
  const face=service==='ipcMain'?'electron/main':'electron/renderer';
  const owns=n=>ts.isStringLiteralLike(n)&&['electron',face].includes(n.text);
  if(!node)return false;
  const n=untyped(node);
  if(ts.isIdentifier(n)){
    const d=binding(n,checker);
    return d && ts.isImportSpecifier(d) && !d.isTypeOnly && !d.parent.parent.isTypeOnly &&
      (d.propertyName??d.name).text===service && owns(d.parent.parent.parent.moduleSpecifier);
  }
  if(member(n)!==service||n.questionDotToken||!ts.isIdentifier(n.expression))return false;
  const d=binding(n.expression,checker);
  return d && ts.isNamespaceImport(d) && !d.parent.isTypeOnly && owns(d.parent.parent.moduleSpecifier);
}

function literalValue(n, key) {
  n=untyped(n);
  if(!n)return;
  if(key===undefined) return ts.isStringLiteralLike(n)?n.text:undefined;
  if(!ts.isObjectLiteralExpression(n))return;
  let result;
  for(const p of n.properties){
    if(!ts.isPropertyAssignment(p)||!(ts.isIdentifier(p.name)||ts.isStringLiteralLike(p.name))||p.name.text==='__proto__')return;
    if(p.name.text===key){
      if(result!==undefined)return;
      const value=untyped(p.initializer);
      if(!ts.isStringLiteralLike(value))return;
      result=value.text;
    }
  }
  return result;
}

// A TypeScript "as const" assertion does not freeze an object. Reject direct
// writes, aliases or escapes visible in the consuming scope. Carrier execution
// still uses the original runtime lookup unless the target actually freezes it.
function observedReadOnly(declaration,checker) {
  let safe=true;
  visit(declaration.getSourceFile(),n=>{
    if(!safe||!ts.isIdentifier(n)||n===declaration.name||binding(n,checker)!==declaration)return;
    if(ts.isImportSpecifier(n.parent)||ts.isTypeQueryNode(n.parent))return;
    const prop=n.parent;
    if(!(ts.isPropertyAccessExpression(prop)||ts.isElementAccessExpression(prop))||prop.expression!==n){safe=false;return;}
    let expr=prop;
    while(expr.parent&&untyped(expr.parent)===untyped(expr))expr=expr.parent;
    const p=expr.parent;
    if(ts.isDeleteExpression(p)||ts.isPostfixUnaryExpression(p)||
       ts.isPrefixUnaryExpression(p)&&[ts.SyntaxKind.PlusPlusToken,ts.SyntaxKind.MinusMinusToken].includes(p.operator)||
       ts.isBinaryExpression(p)&&p.left===expr&&p.operatorToken.kind>=ts.SyntaxKind.FirstAssignment&&p.operatorToken.kind<=ts.SyntaxKind.LastAssignment)
       safe=false;
  });
  return safe;
}

export function channelResolver(sources,checker) {
  const exports=new Map(),readonly=new WeakMap();
  function safeTable(declaration){
    if(!readonly.has(declaration))readonly.set(declaration,observedReadOnly(declaration,checker));
    return readonly.get(declaration);
  }
  function moduleConstant(from,specifier,name) {
    if(!specifier.startsWith('.'))return;
    const stem=posix.join(posix.dirname(from),specifier);
    const names=[...new Set([stem,stem.replace(/\.js$/,'.ts'),stem+'.ts',posix.join(stem,'index.ts')])];
    const matches=names.filter(p=>sources.has(p));
    if(matches.length!==1)return;
    const p=matches[0];
    if(!exports.has(p)){
      const tree=parse(p,sources.get(p)),vars=new Map();
      if(!tree.parseDiagnostics.length)for(const st of tree.statements){
        if(!ts.isVariableStatement(st)||!st.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)||
          !(st.declarationList.flags & ts.NodeFlags.Const)) continue;
        for(const d of st.declarationList.declarations) if(ts.isIdentifier(d.name))vars.set(d.name.text,vars.has(d.name.text)?undefined:d.initializer);
      }
      exports.set(p,vars);
    }
    return exports.get(p).get(name);
  }
  return function resolve(n){
    n=untyped(n);
    if(!n)return;
    if(ts.isStringLiteralLike(n))return n.text;
    const key=member(n),id=key===undefined?n:n.expression;
    if(!ts.isIdentifier(id))return;
    const d=binding(id,checker);
    if(!d||key!==undefined&&!safeTable(d))return;
    if(ts.isVariableDeclaration(d)&&d.parent.flags&ts.NodeFlags.Const)return literalValue(d.initializer,key);
    if(!ts.isImportSpecifier(d)||d.isTypeOnly||d.parent.parent.isTypeOnly)return;
    const specifier=d.parent.parent.parent.moduleSpecifier.text;
    return literalValue(moduleConstant(n.getSourceFile().fileName,specifier,(d.propertyName??d.name).text),key);
  };
}

export function inspectElectronPreloads(sources) {
  const trees=new Map(), wrappers=[], listeners=[], diagnostics=[];
  for(const [path,raw] of sources){
    if(!/\.(?:[cm]?[jt]s|[jt]sx)$/.test(path))continue;
    const tree=parse(path,raw);
    if(tree.statements.some(s=>ts.isImportDeclaration(s)&&electron(s.moduleSpecifier))){
      if(tree.parseDiagnostics.length) diagnostics.push({path,reason:'syntax-error'});
      else trees.set(path,tree);
    }
  }
  const checker=preloadChecker(trees),resolve=channelResolver(sources,checker);
  for(const [path,tree] of trees){
    const operations=[];
    visit(tree,n=>{
    if(!ts.isCallExpression(n)||!n.expression.expression||!electronReceiver(n.expression.expression,checker))return;
    const op=member(n.expression),start=n.getStart(tree), site={path,start,end:n.end,operation:op??null};
    const channel=n.arguments[0]&&resolve(n.arguments[0]);
    if(['on','off','removeListener'].includes(op))operations.push({node:n,operation:op,channel});
    let reason;
    if(op!=='invoke')reason='non-invoke-operation';
    else if(n.questionDotToken||n.expression.questionDotToken||n.expression.flags&ts.NodeFlags.OptionalChain)reason='optional-call';
    else if(typeof channel!=='string')reason='unresolved-channel';
    else {
      const shape=forwardingShape(n,checker);
      if(shape){wrappers.push({...site,...shape,channel,status:'partial',reason:'no-approved-native-carrier'});return;}
      reason='non-forwarding-body-or-arguments';
    }
    diagnostics.push({...site,reason});
    });
    listeners.push(...inspectPreloadListeners(path,operations,checker));
  }
  return {wrappers,listeners,diagnostics};
}

// No files are written. Only already-produced, reviewed local bridge targets can
// be returned for replacement. Other projections remain inert inventory entries.
export function convertElectronPreloads(sources,{adapters,generated,readPort}) {
  const {wrappers,listeners,diagnostics}=inspectElectronPreloads(sources);
  const outputs=mountedElectronForwarders(wrappers,listeners,{adapters,generated,readPort});
  return {outputs,wrappers,listeners,diagnostics};
}
