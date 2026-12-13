import ts from 'typescript';
import {binding,preloadChecker,untyped} from './electron-forwarding-shape.mjs';
import {channelResolver,electronReceiver} from './electron-preload.mjs';
import {inspectPreloadListeners} from './electron-preload-listeners.mjs';

const K=ts.SyntaxKind;
const prop=(node,name)=>ts.isPropertyAccessExpression(node)&&!node.questionDotToken&&node.name.text===name;
const pinnedWindowEvents=new Set(['closed','close','destroyed','did-finish-load','did-start-navigation','render-process-gone','blur','focus','show','hide','enter-full-screen','leave-full-screen','ready-to-show','will-navigate','will-redirect','before-input-event','dom-ready','did-navigate','did-navigate-in-page']);

function directFunction(call){
  const read=call.parent;
  if(!prop(read,'catch')||read.expression!==call)return;
  const caught=read.parent;if(!ts.isCallExpression(caught)||caught.expression!==read||caught.questionDotToken||caught.arguments.length!==1||caught.typeArguments)return;
  const empty=caught.arguments[0];if(!(ts.isArrowFunction(empty)||ts.isFunctionExpression(empty))||empty.modifiers?.length||empty.asteriskToken||empty.typeParameters||
      empty.parameters.length>1||empty.parameters.some(p=>!ts.isIdentifier(p.name)||p.dotDotDotToken||p.initializer||p.modifiers)||!ts.isBlock(empty.body)||empty.body.statements.length)return;
  const discard=caught.parent;if(!ts.isVoidExpression(discard))return;
  const statement=discard.parent;if(!ts.isExpressionStatement(statement)||!ts.isBlock(statement.parent)||statement.parent.statements.length!==1)return;
  const fn=statement.parent.parent;
  if(!(ts.isArrowFunction(fn)||ts.isMethodDeclaration(fn)||ts.isFunctionExpression(fn))||fn.asteriskToken||fn.modifiers?.length||fn.typeParameters||
    fn.parameters.some(p=>!ts.isIdentifier(p.name)||p.name.text==='this'||p.dotDotDotToken||p.initializer||p.modifiers))return;
  const field=ts.isMethodDeclaration(fn)?fn:fn.parent;
  if(!(ts.isPropertyAssignment(field)||ts.isMethodDeclaration(field))||!(ts.isIdentifier(field.name)||ts.isStringLiteral(field.name)))return;
  return {fn,field};
}
export function detachedInvoke(call,checker){
  if(call.questionDotToken||call.typeArguments||!prop(call.expression,'invoke')||!electronReceiver(call.expression.expression,checker))return;
  const context=directFunction(call);if(!context)return;
  const {fn,field}=context,indices=[];
  for(const a of call.arguments.slice(1)){
    const x=untyped(a);if(!ts.isIdentifier(x))return;
    const i=fn.parameters.indexOf(binding(x,checker));if(i<0)return;indices.push(i);
  }
  return {name:field.name.text,arity:fn.parameters.length,indices,start:fn.getStart(),end:fn.end};
}

function nativeType(n,checker){
  if(!n)return;
  if(ts.isParenthesizedTypeNode(n))return nativeType(n.type,checker);
  if(ts.isUnionTypeNode(n)){
    const concrete=n.types.filter(t=>t.kind!==K.UndefinedKeyword&&!(ts.isLiteralTypeNode(t)&&t.literal.kind===K.NullKeyword));
    return concrete.length===1?nativeType(concrete[0],checker):undefined;
  }
  if(!ts.isTypeReferenceNode(n)||!ts.isIdentifier(n.typeName))return;
  return imported(n.typeName,checker);
}
function imported(id,checker){
  const d=binding(id,checker);
  if(d&&ts.isImportSpecifier(d)&&['electron','electron/main'].includes(d.parent.parent.parent.moduleSpecifier.text)){
    const name=(d.propertyName??d.name).text;
    if(['BrowserWindow','WebContents','WebContentsView','BaseWindow'].includes(name))return name;
  }
}
function windowReceiver(n,checker,seen=new Set()){
  n=untyped(n);if(!n||seen.has(n))return;
  const next=new Set(seen).add(n);
  if(ts.isIdentifier(n)){
    const d=binding(n,checker);if(!d)return;
    if(ts.isParameter(d)||ts.isVariableDeclaration(d))return nativeType(d.type,checker)??(d.initializer&&windowReceiver(d.initializer,checker,next));
  }else if(ts.isNewExpression(n)&&ts.isIdentifier(n.expression))return imported(n.expression,checker);
  else if(ts.isPropertyAccessExpression(n)&&n.name.text==='webContents'&&['BrowserWindow','WebContentsView'].includes(windowReceiver(n.expression,checker,next)))return 'WebContents';
}
function count(map,key){map[key]=(map[key]??0)+1;}
export function electronLifecycleShapes(sources){
  const trees=new Map(),census={scanned:0,electronFiles:0,renderer:{},main:{},lifecycle:{},unresolvedReceiverEvents:{},subscriptions:0,matchingDisposers:0,detachedInvokes:0};
  for(const [path,raw]of sources){
    if(!/\.[cm]?[jt]sx?$/.test(path)||/\.d\.[cm]?ts$/.test(path))continue;
    census.scanned++;const contents=raw.toString();
    if(!/['"]electron(?:\/(?:main|renderer))?['"]/.test(contents))continue;
    const tree=ts.createSourceFile(path,contents,ts.ScriptTarget.Latest,true);
    if(tree.parseDiagnostics.length)continue;trees.set(path,tree);census.electronFiles++;
  }
  const checker=preloadChecker(trees),resolve=channelResolver(sources,checker),releases=[],listeners=[],handlers=[],removals=[],publications=[];
  for(const [path,tree] of trees){
    const ops=[];
    function visit(n){
      if(ts.isCallExpression(n)&&ts.isPropertyAccessExpression(n.expression)){
        const owner=n.expression.expression,method=n.expression.name.text,first=n.arguments[0],channel=first&&resolve(first);
        if(electronReceiver(owner,checker)){
          count(census.renderer,method);
          if(['on','off','removeListener'].includes(method))ops.push({node:n,operation:method,channel});
          if(method==='invoke'){const row=detachedInvoke(n,checker);if(row){census.detachedInvokes++;releases.push({path,channel,...row});}}
        }else if(electronReceiver(owner,checker,'ipcMain')){
          count(census.main,method);
          if(method==='handle')handlers.push({path,channel,node:n});
          if(method==='removeHandler')removals.push({path,channel,node:n});
        }else if(method==='send'&&ts.isPropertyAccessExpression(owner)&&owner.name.text==='webContents'&&typeof channel==='string'){
          publications.push({path,channel,node:n});
        }else if(['on','once','off','removeListener'].includes(method)&&ts.isStringLiteralLike(first??tree)&&pinnedWindowEvents.has(first.text)){
          const typed=windowReceiver(owner,checker);
          if(typed)count(census.lifecycle,typed+'.'+method+':'+first.text);
          else count(census.unresolvedReceiverEvents,method+':'+first.text);
        }
      }
      ts.forEachChild(n,visit);
    }
    visit(tree);listeners.push(...inspectPreloadListeners(path,ops,checker));
  }
  census.subscriptions=listeners.length;census.matchingDisposers=listeners.filter(r=>r.paired).length;
  return {census,trees,checker,releases,listeners,handlers,removals,publications};
}
