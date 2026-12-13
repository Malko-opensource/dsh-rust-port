import ts from 'typescript';
import {binding,untyped} from './electron-forwarding-shape.mjs';

function plainParameters(fn) {
  return !fn.asteriskToken && !fn.modifiers?.some(m => m.kind === ts.SyntaxKind.AsyncKeyword) &&
    fn.parameters.every(p => ts.isIdentifier(p.name) && !p.dotDotDotToken && !p.initializer && p.name.text !== 'this');
}
function sourceName(fn) {
  const name=fn.name ?? (ts.isPropertyAssignment(fn.parent)||ts.isVariableDeclaration(fn.parent) ? fn.parent.name : undefined);
  return name?.text ?? null;
}
function ownerStatement(call) {
  const statement=call.parent;
  return ts.isExpressionStatement(statement) && statement.expression===call ? statement : undefined;
}
function sameChannel(a,b,checker) {
  const l=untyped(a),r=untyped(b);
  if(ts.isStringLiteralLike(l)&&ts.isStringLiteralLike(r))return l.text===r.text;
  if(ts.isIdentifier(l)&&ts.isIdentifier(r))return binding(l,checker)===binding(r,checker);
  const key=n=>ts.isPropertyAccessExpression(n)?n.name.text:
    ts.isElementAccessExpression(n)&&ts.isStringLiteralLike(n.argumentExpression)?n.argumentExpression.text:undefined;
  return key(l)!==undefined && key(l)===key(r) && ts.isIdentifier(l.expression)&&ts.isIdentifier(r.expression) &&
    binding(l.expression,checker)===binding(r.expression,checker);
}
function projection(on,off,handler,checker) {
  const attached=ownerStatement(on),removed=ownerStatement(off);
  if(!attached||!removed||!ts.isBlock(attached.parent)||!ts.isBlock(removed.parent))return;
  const block=attached.parent,cleanup=removed.parent.parent,outer=block.parent;
  if(!ts.isFunctionLike(outer)||!plainParameters(outer)||outer.parameters.length!==1||block.statements.length!==3)return;
  if(!ts.isArrowFunction(cleanup)||!plainParameters(cleanup)||cleanup.parameters.length||removed.parent.statements.length!==1)return;
  const [declaration,add,ret]=block.statements;
  if(!ts.isVariableStatement(declaration)||!(declaration.declarationList.flags&ts.NodeFlags.Const)||
    declaration.declarationList.declarations.length!==1||declaration.declarationList.declarations[0]!==handler||
    add!==attached||!ts.isReturnStatement(ret)||untyped(ret.expression)!==cleanup)return;
  const fn=untyped(handler.initializer);
  if(!fn||!(ts.isArrowFunction(fn)||ts.isFunctionExpression(fn))||!plainParameters(fn)||fn.parameters.length===0)return;
  // Accept precisely a call on the caller's listener. This excludes filters,
  // transforms, forwarding the Electron event, and returning a Promise.
  if(!ts.isBlock(fn.body)||fn.body.statements.length!==1||!ts.isExpressionStatement(fn.body.statements[0]))return;
  const delivery=untyped(fn.body.statements[0].expression);
  if(!ts.isCallExpression(delivery)||delivery.questionDotToken||!ts.isIdentifier(delivery.expression)||
    binding(delivery.expression,checker)!==outer.parameters[0])return;
  const payloadIndices=[];
  for(const a of delivery.arguments){
    const id=untyped(a);
    if(!ts.isIdentifier(id))return;
    const i=fn.parameters.indexOf(binding(id,checker));
    if(i<1)return;
    payloadIndices.push(i-1);
  }
  return {name:sourceName(outer),payloadIndices,payloadParameters:fn.parameters.length-1,
    listener:handler.name.text,callback:outer.parameters[0].name.text,body:'discard-event-forward-payload',
    subscribeStart:block.getStart(),subscribeEnd:block.end};
}

export function inspectPreloadListeners(path,operations,checker) {
  const registrations=operations.filter(s=>s.operation==='on');
  const removals=operations.filter(s=>s.operation==='off'||s.operation==='removeListener');
  const rows=[];
  for(const {node:on,channel} of registrations){
    const row={path,start:on.getStart(),end:on.end,channel:channel??null,paired:false,status:'partial',reason:'no-matched-disposer'};
    rows.push(row);
    if(typeof channel!=='string'||on.arguments.length!==2||!ts.isIdentifier(on.arguments[1]))continue;
    const handler=binding(on.arguments[1],checker);
    if(!handler||!ts.isVariableDeclaration(handler))continue;
    const sameSite=s=>s.channel===channel&&s.node.arguments.length===2&&ts.isIdentifier(s.node.arguments[1])&&
      binding(s.node.arguments[1],checker)===handler&&sameChannel(on.arguments[0],s.node.arguments[0],checker);
    const release=removals.filter(sameSite);
    if(release.length!==1||registrations.filter(sameSite).length!==1)continue;
    const off=release[0].node;
    Object.assign(row,{paired:true,disposeStart:off.getStart(),disposeEnd:off.end,disposeMethod:release[0].operation,reason:'unproved-listener-body-or-disposer'});
    if(on.questionDotToken||on.expression.flags&ts.NodeFlags.OptionalChain||off.questionDotToken||off.expression.flags&ts.NodeFlags.OptionalChain)continue;
    const projected=projection(on,off,handler,checker);
    if(projected)Object.assign(row,projected,{reason:'no-approved-event-carrier'});
  }
  return rows;
}

// Preserve the original positional projection and its void return value; only
// the payload is passed by the approved carrier. The native event never leaves it.
export function renderListenerBody(row,owner,callback) {
  if(row.body!=='discard-event-forward-payload'||row.payloadIndices.some(i=>!Number.isInteger(i)||i<0||i>=row.payloadParameters))
    throw Error('Invalid preload listener projection');
  const params=Array.from({length:row.payloadParameters},(_,i)=>'payload'+i);
  // Avoid capturing the caller's identifier when its name happens to be payload0.
  while(params.includes(callback))params[params.indexOf(callback)]+='_';
  const args=row.payloadIndices.map(i=>params[i]);
  return '{ return '+owner+'.subscribe(('+params.join(', ')+') => { '+callback+'('+args.join(', ')+'); }); }';
}
