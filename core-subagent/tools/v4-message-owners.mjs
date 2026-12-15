import ts from 'typescript';
import {createHash} from 'node:crypto';
import {rustString} from './contracts.mjs';

const base='packages/session/session-format-v3-to-v4/src/';
export const messageOwnerSource=base+'developer.ts';
const sourcePath=base+'message-sources.ts',slotsPath=base+'sources.ts';
const selection=new Map([
  [messageOwnerSource,null],[sourcePath,null],[slotsPath,['mapEventMessages']],
  [base+'codec.ts',['assertV4RowAdmission']],
  [base+'validation.ts',['restoreReleasedV4Artifact','assertReleasedV4Relationships']],
]);
export const messageOwnerSources=[...selection.keys()];
export const messageOwnerTarget='runtime/src/session_generation/message_owner_contract.rs';
const need=(ok,why)=>{if(!ok)throw Error('Unsupported V4 message owner '+why);return ok;};
const str=(node)=>need(ts.isStringLiteral(node),'literal')&&node.text;
const prop=(node,obj,key)=>ts.isElementAccessExpression(node)&&ts.isIdentifier(node.expression)&&node.expression.text===obj&&node.argumentExpression.text===key;
const member=(node,obj,key)=>ts.isPropertyAccessExpression(node)&&ts.isIdentifier(node.expression)&&node.expression.text===obj&&node.name.text===key;
function tags(cmp,owner){
  need(ts.isBinaryExpression(cmp),'event tag predicate');
  if(cmp.operatorToken.kind===ts.SyntaxKind.BarBarToken)return [...tags(cmp.left,owner),...tags(cmp.right,owner)];
  need(cmp.operatorToken.kind===ts.SyntaxKind.EqualsEqualsEqualsToken&&(prop(cmp.left,owner,'type')||member(cmp.left,owner,'type')),'event tag');
  return [str(cmp.right)];
}
function walk(node,visit){visit(node);ts.forEachChild(node,c=>walk(c,visit));}
function doc(sources){
  const printer=ts.createPrinter({removeComments:true}),h=createHash('sha256'),f=new Map();
  for(const [p,names] of selection){
    const s=ts.createSourceFile(p,sources.get(p).toString(),ts.ScriptTarget.Latest,true);
    need(!s.parseDiagnostics.length,'syntax');
    for(const node of s.statements){
      if(!names||ts.isImportDeclaration(node)||names.includes(node.name?.text)){
        const src=printer.printNode(ts.EmitHint.Unspecified,node,s);
        h.update(p+'\n'+src+'\n');
        if(ts.isFunctionDeclaration(node))f.set(node.name.text,node);
      }
    }
    if(names)need(names.every(n=>f.has(n)),'declaration in '+p);
  }
  const digest=h.digest('hex');
  need(digest==='694560232e0df3c791a294a64ec27025baa1b184e5634f458ee232a1d6e50a73','source contracts/imports/reader order '+digest);
  return f;
}

export function messageOwnerContract(sources){
  const funcs=doc(sources),out=['// Generated from the released Session message validators and their slot selectors.'];
  function rustMatch(name,rows){
    out.push('fn '+name+'(name: &str) -> Option<Slot> {','    match name {');
    for(const [names,expr] of rows)out.push('        '+names.map(rustString).join(' | ')+' => Some('+expr+'),');
    out.push('        _ => None,','    }','}');
  }
  const physical=[],fn=funcs.get('assertV4SourceRowAdmission');
  let n=fn.body.statements[2].declarationList.declarations[0].initializer;
  while(ts.isConditionalExpression(n)){
    const names=tags(n.condition,'row'),v=n.whenTrue;
    if(ts.isArrayLiteralExpression(v)){
      need(v.elements.length===1,'single slot');const item=v.elements[0];
      physical.push([names,ts.isIdentifier(item)&&item.text==='data'?'Slot::Data':
        'Slot::One('+rustString(str(item.argumentExpression))+')']);
    }else{
      need(ts.isElementAccessExpression(v)&&v.expression.text==='data','list slot');
      physical.push([names,'Slot::Many('+rustString(str(v.argumentExpression))+')']);
    }
    n=n.whenFalse;
  }
  need(ts.isArrayLiteralExpression(n)&&n.elements.length===0,'empty physical fallback');
  rustMatch('physical_source_slot',physical);
  const visit=funcs.get('mapEventMessages').body.statements;
  const one=visit[3].thenStatement.statements[1].declarationList.declarations[0].initializer.arguments[0];
  const logical=[[tags(visit[2].expression,'event'),'Slot::Data'],[tags(visit[3].expression,'event'),'Slot::One('+rustString(str(one.argumentExpression))+')']];
  n=visit[4].declarationList.declarations[0].initializer;
  while(ts.isConditionalExpression(n)){
    logical.push([tags(n.condition,'event'),'Slot::Many('+rustString(str(n.whenTrue))+')']);n=n.whenFalse;
  }
  need(ts.isIdentifier(n)&&n.text==='undefined','logical fallback');
  rustMatch('logical_source_slot',logical);
  const developer=funcs.get('assertV4DeveloperData'),relevant=new Set(physical.flatMap(([names])=>names));
  walk(developer.body,node=>{
    if(ts.isCaseClause(node))relevant.add(str(node.expression));
    if(ts.isBinaryExpression(node)&&member(node.left,'event','type')&&ts.isStringLiteral(node.right))relevant.add(node.right.text);
  });
  out.push('fn participates(name: &str) -> bool { matches!(name, '+[...relevant].map(rustString).join(' | ')+') }');
  function errors(fn,names){
    const values=[];
    walk(funcs.get(fn).body,node=>{if(ts.isThrowStatement(node))values.push(node.expression.arguments[0]);});
    need(values.length===names.length,'diagnostics in '+fn);
    for(const [i,node] of values.entries()){
      const name=names[i];if(!name)continue;
      if(ts.isStringLiteral(node))out.push('const '+name+': &str = '+rustString(node.text)+';');
      else if(ts.isTemplateExpression(node)){
        need(node.templateSpans.length===1,'single diagnostic interpolation');
        out.push('fn '+name+'(item: &str) -> String { format!('+rustString(node.head.text+'{}'+node.templateSpans[0].literal.text)+', item) }');
      }else{
        need(ts.isBinaryExpression(node)&&member(node.left,'event','type')&&ts.isStringLiteral(node.right),'message owner diagnostic');
        out.push('const '+name+': &str = '+rustString(str(node.right))+';');
      }
    }
  }
  errors('source',['BAD_SOURCE']);
  errors('assertToolChange',['change_role','change_name','INLINE_TOOL']);
  errors('assertOrdinaryMessage',['ORDINARY_ROLE']);
  errors('assertDeveloperMessage',['BAD_DEVELOPER']);
  errors('assertV4DeveloperData',['DEVELOPER_DATA','DEVELOPER_MESSAGE','positive_coordinate','UNEXPECTED_HEADER','STREAM_CHANGE','DEFER_LOADING']);
  errors('mapEventMessages',['ONE_MESSAGE','MESSAGE_ARRAY','MESSAGE_OBJECTS']);
  const coords=developer.body.statements[2].thenStatement.statements.find(ts.isForOfStatement);
  need(ts.isArrayLiteralExpression(coords.expression),'coordinate iteration');
  out.push('const COORDINATES: &[&str] = &['+coords.expression.elements.map(e=>rustString(str(e))).join(', ')+'];');
  return out.join('\n')+'\n';
}
