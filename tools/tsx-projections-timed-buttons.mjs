import ts from 'typescript';
import {posix} from 'node:path';
import {localeAlias} from './tsx-projections-locale-types.mjs';
import {slotCorePath} from './root-slots.mjs';
import {popupMarkup} from './popup-markup.mjs';
import {popupTree,popupBody,raw,unwrap} from './popup-hooks.mjs';

const K=ts.SyntaxKind;
function requireShape(ok,part) { if(!ok) throw Error('Unsupported timed feedback button '+part); }
const identifier=(n,name)=>n&&ts.isIdentifier(n)&&n.text===name;
const call=(n,name)=>n&&ts.isCallExpression(n)&&!n.questionDotToken&&identifier(n.expression,name);
const literal=(n,value)=>n&&ts.isStringLiteralLike(n)&&n.text===value;
function only(statements){return statements?.length===1?statements[0]:undefined;}
function declaration(s) {
  return s&&ts.isVariableStatement(s)&&(s.declarationList.flags&ts.NodeFlags.Const)?only(s.declarationList.declarations):undefined;
}
function arrow(n,args) {return n&&ts.isArrowFunction(n)&&!n.modifiers?.length&&n.parameters.length===args;}
function callback(fn,args) {
  if(!arrow(fn,args)||!ts.isBlock(fn.body))return;
  const s=only(fn.body.statements);
  return s&&ts.isExpressionStatement(s)?s.expression:undefined;
}
function imported(tree,spec,name) {
  return tree.statements.some(s=>ts.isImportDeclaration(s)&&s.moduleSpecifier.text===spec&&
    (name==='default'?s.importClause?.name?.text==='css':
      s.importClause?.namedBindings?.elements?.some(b=>!b.propertyName&&identifier(b.name,name))));
}

// One click writes the scalar argument. Keep the actual promise handlers, the
// original failure path and the cleanup callback bound to its original timer.
// controlDom: the import path of app/src/primitives/control-dom.js from the output (an emitted onClick calls its
// primaryClick); the default fits an output directly under app/src/<folder>/.
export function timedFeedbackButton(tree,fn,{writer,translate='t',css,components={},controlDom='../primitives/control-dom.js'}) {
  const [param]=fn.parameters;
  requireShape(fn.parameters.length===1&&ts.isObjectBindingPattern(param.name)&&param.name.elements.every(
    e=>ts.isIdentifier(e.name)&&!e.initializer&&!e.dotDotDotToken&&!e.propertyName),'props');
  const props=new Set(param.name.elements.map(e=>e.name.text)),stmts=fn.body.statements;
  const ambient=new Set(['undefined','setTimeout','clearTimeout']);
  requireShape(!fn.modifiers?.length&&![...props].some(name=>name.startsWith('$')||['untrack','hookInput0','css'].includes(name)||ambient.has(name)),'scope');
  function reservedBinding(name){
    if(!name)return false;
    if(ts.isIdentifier(name))return ambient.has(name.text);
    return (ts.isObjectBindingPattern(name)||ts.isArrayBindingPattern(name))&&name.elements.some(e=>ts.isBindingElement(e)&&reservedBinding(e.name));
  }
  for(const s of tree.statements){
    if(ts.isImportDeclaration(s)){
      const c=s.importClause,b=c?.namedBindings;
      requireShape(!reservedBinding(c?.name)&&!reservedBinding(b?.name)&&!b?.elements?.some(e=>reservedBinding(e.name)),'timer owner');
    }else requireShape(!reservedBinding(s.name)&&(!ts.isVariableStatement(s)||!s.declarationList.declarations.some(d=>reservedBinding(d.name))),'timer owner');
  }
  const first=declaration(stmts[0]),fx=stmts[1]?.expression, local=declaration(stmts[2]),ret=stmts[3];
  requireShape(stmts.length===4&&first&&ts.isArrayBindingPattern(first.name)&&first.name.elements.length===2&&
    first.name.elements.every(e=>ts.isBindingElement(e)&&ts.isIdentifier(e.name)&&!e.propertyName&&!e.dotDotDotToken&&!e.initializer)&&
    call(first.initializer,'useState')&&first.initializer.arguments.length===1&&ts.isStringLiteralLike(first.initializer.arguments[0])&&
    imported(tree,'react','useState')&&imported(tree,'react','useEffect'),'state');
  const [state,set]=first.name.elements.map(e=>e.name.text),initial=first.initializer.arguments[0].text;
  requireShape(!props.has(state)&&!props.has(set)&&!ambient.has(state)&&!ambient.has(set)&&
    props.has(translate)&&props.has(writer.argument),'scope');
  requireShape(call(fx,'useEffect')&&fx.arguments.length===2&&arrow(fx.arguments[0],0)&&ts.isBlock(fx.arguments[0].body)&&
    ts.isArrayLiteralExpression(fx.arguments[1])&&identifier(only(fx.arguments[1].elements),state),'effect dependencies');
  const effect=fx.arguments[0].body.statements,[guard,start,stop]=effect,cond=guard?.expression;
  requireShape(effect.length===3&&ts.isIfStatement(guard)&&!guard.elseStatement&&ts.isReturnStatement(guard.thenStatement)&&
    (!guard.thenStatement.expression||identifier(guard.thenStatement.expression,'undefined'))&&ts.isBinaryExpression(cond)&&
    cond.operatorToken.kind===K.EqualsEqualsEqualsToken&&identifier(cond.left,state)&&literal(cond.right,initial),'quiet state');
  const timer=declaration(start), init=timer?.initializer;
  requireShape(timer&&ts.isIdentifier(timer.name)&&call(init,'setTimeout')&&init.arguments.length===2,'timer setup');
  const reset=callback(init.arguments[0],0),cancel=ts.isReturnStatement(stop)&&callback(stop.expression,0);
  requireShape(call(reset,set)&&literal(only(reset.arguments),initial)&&call(cancel,'clearTimeout')&&
    identifier(only(cancel.arguments),timer.name.text),'timer cleanup');
  const lines=['<script>','import {untrack} from "svelte";'];
  const delay=init.arguments[1];
  let duration=delay;
  if(ts.isIdentifier(delay)){
    const owner=tree.statements.map(declaration).find(d=>d&&identifier(d.name,delay.text));
    requireShape(owner&&!props.has(delay.text)&&delay.text!==state&&delay.text!==set,'timer constant');
    duration=owner.initializer;
    requireShape(duration&&ts.isNumericLiteral(duration),'timer constant');
    lines.push('const '+delay.text+' = '+raw(duration)+';');
  }
  requireShape(ts.isNumericLiteral(duration)&&Number(duration.text)>0&&Number(duration.text)<=2147483647,'duration');
  requireShape(local&&ts.isIdentifier(local.name)&&!props.has(local.name.text)&&
    ts.isReturnStatement(ret)&&ret.expression,'label and return');
  function scalar(n){
    if(!n)return false;
    n=unwrap(n);
    if(ts.isStringLiteralLike(n)||ts.isNumericLiteral(n))return true;
    if(ts.isIdentifier(n))return n.text===state||props.has(n.text)&&n.text!==translate&&n.text!==writer.receiver;
    if(ts.isBinaryExpression(n))return n.operatorToken.kind===K.EqualsEqualsEqualsToken&&identifier(n.left,state)&&ts.isStringLiteralLike(n.right);
    if(ts.isConditionalExpression(n))return scalar(n.condition)&&scalar(n.whenTrue)&&scalar(n.whenFalse);
    return call(n,translate)&&n.arguments.length===1&&scalar(n.arguments[0]);
  }
  requireShape(scalar(local.initializer),'derived label');
  const root=unwrap(ret.expression);
  requireShape(ts.isJsxElement(root)&&identifier(root.openingElement.tagName,'button'),'root');
  const attributes=new Map();
  for(const a of root.openingElement.attributes.properties){
    requireShape(ts.isJsxAttribute(a)&&a.initializer&&!attributes.has(raw(a.name)),'button attribute');
    attributes.set(raw(a.name),ts.isJsxExpression(a.initializer)?a.initializer.expression:a.initializer);
  }
  requireShape(literal(attributes.get('type'),'button')&&imported(tree,css.spec,'default')&&attributes.has('className')&&
    ts.isPropertyAccessExpression(attributes.get('className'))&&identifier(attributes.get('className').expression,'css'),'button owner');
  const click=attributes.get('onClick');
  requireShape(arrow(click,0)&&ts.isBlock(click.body),'click handler');
  function outcome(expr,param){
    if(!call(expr,set)||expr.arguments.length!==1)return false;
    const value=expr.arguments[0];
    return ts.isStringLiteralLike(value)||param&&ts.isConditionalExpression(value)&&identifier(value.condition,param)&&
      ts.isStringLiteralLike(value.whenTrue)&&ts.isStringLiteralLike(value.whenFalse);
  }
  let action=only(click.body.statements);
  if(action&&ts.isTryStatement(action)){
    const failure=only(action.catchClause?.block.statements);
    requireShape(!action.finallyBlock&&action.catchClause&&!action.catchClause.variableDeclaration&&failure&&ts.isExpressionStatement(failure)&&outcome(failure.expression),'sync failure');
    action=only(action.tryBlock.statements);
  }
  const chained=action&&ts.isExpressionStatement(action)&&ts.isVoidExpression(action.expression)&&action.expression.expression;
  requireShape(chained&&ts.isCallExpression(chained)&&!chained.questionDotToken&&ts.isPropertyAccessExpression(chained.expression)&&
    !chained.expression.questionDotToken&&chained.expression.name.text==='then'&&[1,2].includes(chained.arguments.length),'write settlement');
  const write=chained.expression.expression;
  requireShape(ts.isCallExpression(write)&&!write.questionDotToken&&identifier(only(write.arguments),writer.argument),'write argument');
  if(writer.receiver)requireShape(props.has(writer.receiver)&&ts.isPropertyAccessExpression(write.expression)&&!write.expression.questionDotToken&&
    identifier(write.expression.expression,writer.receiver)&&identifier(write.expression.name,writer.name),'write owner');
  else{
    requireShape(identifier(write.expression,writer.name)&&!props.has(writer.name)&&imported(tree,writer.spec,writer.name),'write owner');
    lines.push('import {'+writer.name+'} from '+JSON.stringify(writer.target)+';');
  }
  for(const handler of chained.arguments){
    const count=handler.parameters?.length;
    requireShape(count===0||count===1&&ts.isIdentifier(handler.parameters[0].name),'write callback');
    requireShape(outcome(callback(handler,count),count===1?handler.parameters[0].name.text:undefined),'write result');
  }
  for(const [key,v] of attributes)if(!['type','className','onClick'].includes(key))requireShape(
    ['aria-label','title','data-state'].includes(key)&&(identifier(v,local.name.text)||scalar(v)),'attribute binding');
  const child=only(root.children.filter(n=>!ts.isJsxText(n)||n.text.trim()));
  requireShape(child&&ts.isJsxExpression(child)&&child.expression,'button content');
  const content=unwrap(child.expression);
  if(!identifier(content,local.name.text)){
    requireShape(ts.isConditionalExpression(content)&&scalar(content.condition),'button artwork');
    for(const elem of [content.whenTrue,content.whenFalse]){
      requireShape(ts.isJsxSelfClosingElement(elem)&&ts.isIdentifier(elem.tagName)&&Object.hasOwn(components,elem.tagName.text),'icon');
      const size=only(elem.attributes.properties);
      requireShape(size&&ts.isJsxAttribute(size)&&raw(size.name)==='size'&&size.initializer&&ts.isJsxExpression(size.initializer)&&
        size.initializer.expression&&ts.isNumericLiteral(size.initializer.expression),'icon input');
    }
    requireShape(raw(content.whenTrue.tagName)!==raw(content.whenFalse.tagName),'icon identity');
  }
  const markup=popupMarkup(fn.name.text,{}, {nativeTags:new Set(['button']),expression:n=>identifier(n,local.name.text)?'{'+local.name.text+'}':undefined});
  const body=markup.render(root);
  for(const name of markup.imports){
    const owner=components[name];requireShape(imported(tree,owner.spec,name),'icon owner');
    lines.push('import {'+name+'} from '+JSON.stringify(owner.target)+';');
  }
  if(markup.helpers.has('primaryClick'))lines.push('import {primaryClick} from '+JSON.stringify(controlDom)+';');
  lines.push('import css from '+JSON.stringify(css.target)+';','let '+raw(param.name)+' = $props();',popupBody(fn),'</script>',body);
  return lines.join('\n')+'\n';
}

// Recover only a private, actually called button with an injected DOM Clipboard,
// a primitive string payload and the checked locale factory. Its public module
// and the surrounding plugin initialization retain their existing diagnostics.
export function firstPassTimedButtons(path,bytes,diagnostics,{sources,styles,resolvePath}) {
  const blocked=new Set(diagnostics.filter(d=>d.endsWith(': render lifetime or control flow')).map(d=>d.split(':')[0]));
  const out=new Map();
  if(!blocked.size||!bytes.toString().includes('clearTimeout'))return out;
  const typed=ts.createSourceFile(path,bytes.toString(),ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  if(typed.parseDiagnostics.length||[...typed.pragmas.keys()].some(k=>k.startsWith('jsx')))return out;
  const names=new Set(),reserved=new Set(['Clipboard','clearTimeout','setTimeout','undefined','untrack','hookInput0']);
  for(const s of typed.statements){
    if(ts.isModuleDeclaration(s)&&s.flags&ts.NodeFlags.GlobalAugmentation)return out;
    if(s.name&&ts.isIdentifier(s.name))names.add(s.name.text);
    if(ts.isVariableStatement(s))for(const d of s.declarationList.declarations){if(!ts.isIdentifier(d.name))return out;names.add(d.name.text);}
    if(ts.isImportDeclaration(s)){
      const b=s.importClause?.namedBindings;
      for(const id of [s.importClause?.name,b?.name,...b?.elements?.map(e=>e.name)??[]])if(id)names.add(id.text);
    }
  }
  if([...reserved].some(name=>names.has(name)))return out;
  const sheet=typed.statements.filter(s=>ts.isImportDeclaration(s)&&s.importClause?.name?.text==='css'&&
    s.moduleSpecifier.text.startsWith('.')&&s.moduleSpecifier.text.endsWith('.module.css'));
  if(sheet.length!==1)return out;
  const spec=sheet[0].moduleSpecifier.text,sheetPath=posix.join(posix.dirname(path),spec);
  if(!styles.has(sheetPath))return out;
  const dir='app/src/projected-ui/'+path.replace(/\.tsx$/,'')+'/',css={spec,target:posix.relative(dir,'app/src/ported/'+sheetPath)};
  let tree;
  for(const fn of typed.statements){
    if(!ts.isFunctionDeclaration(fn)||!fn.name||fn.modifiers?.length||!blocked.has(fn.name.text)||fn.parameters.length!==1)continue;
    const type=fn.parameters[0].type;
    if(!type||!ts.isTypeReferenceNode(type)||!ts.isIdentifier(type.typeName))continue;
    const iface=typed.statements.filter(s=>ts.isInterfaceDeclaration(s)&&s.name.text===type.typeName.text);
    if(iface.length!==1||iface[0].heritageClauses||iface[0].members.length!==3)continue;
    const members=iface[0].members;
    if(!members.every(m=>ts.isPropertySignature(m)&&ts.isIdentifier(m.name)&&m.type&&!m.questionToken&&
      m.modifiers?.some(mod=>mod.kind===K.ReadonlyKeyword)))continue;
    const clipboard=members.find(m=>ts.isTypeReferenceNode(m.type)&&identifier(m.type.typeName,'Clipboard'));
    const payload=members.find(m=>m.type.kind===K.StringKeyword),locale=members.find(m=>m!==clipboard&&m!==payload);
    if(!clipboard||!payload||!locale||!ts.isTypeReferenceNode(locale.type)||!ts.isIdentifier(locale.type.typeName))continue;
    const local=locale.type.typeName.text;
    const imp=typed.statements.find(s=>ts.isImportDeclaration(s)&&s.importClause?.namedBindings?.elements?.some(b=>
      (s.importClause.isTypeOnly||b.isTypeOnly)&&!b.propertyName&&identifier(b.name,local)));
    const owner=imp&&resolvePath(path,imp.moduleSpecifier.text),src=owner&&sources.get(owner);
    const alias=src&&localeAlias(ts.createSourceFile(owner,src.toString(),ts.ScriptTarget.Latest,true),local);
    if(!alias||resolvePath(owner,alias.spec)!==slotCorePath)continue;
    // Any reference outside a JSX invocation (including a shadow declaration)
    // prevents claiming a real source caller by name alone.
    let uses=0,other=false;
    function scan(n) {
      if(identifier(n,fn.name.text)&&n!==fn.name){
        if(ts.isJsxSelfClosingElement(n.parent)&&n===n.parent.tagName)uses++;else other=true;
      }
      ts.forEachChild(n,scan);
    }
    scan(typed);
    if(!uses||other)continue;
    tree??=popupTree(path,bytes);
    const emitted=tree.statements.find(s=>ts.isFunctionDeclaration(s)&&identifier(s.name,fn.name.text));
    try {
      const code=timedFeedbackButton(tree,emitted,{writer:{name:'writeText',receiver:clipboard.name.text,argument:payload.name.text},
        translate:locale.name.text,css,controlDom:posix.relative(dir,'app/src/primitives/control-dom.js')});
      out.set(fn.name.text,{target:dir+fn.name.text+'.svelte',code});
    } catch(e){if(!e.message.startsWith('Unsupported timed feedback button'))throw e;}
  }
  return out;
}
