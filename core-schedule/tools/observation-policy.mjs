import ts from 'typescript';
import {createHash} from 'node:crypto';
import {contracts, rustString} from './contracts.mjs';

export const observationRoot = 'packages/fs/fs-observation-policy/src/';
export const fsTypesPath = 'packages/fs/fs/src/types.ts';
const modelShapes = { 'index.ts': '1c43fc699313e65f526ba2f132cffd5b3e995b7be37aa1f9fdd4d302ebe97d0a', 'types.ts': '1b95713162ec13b381691d4184a5ae76208b3cae9b37bc56b901a917ffcf0346' };
const entries = new Map([['writeIntent','Write'],['editIntent','Edit'],['deleteIntent','Delete'],['observe','Observed']]);

// The two diagnostics carry JS strings. Build their output in UTF-16 so a
// display path can contain any sequence of code units, including lone halves.
function message(expression, code, tree, codes) {
  if (!ts.isTemplateExpression(expression) || (!/^FS_[A-Z_]+$/.test(code) || !codes.includes(code))) throw Error('Unrecognized observation error');
  const lines=['    let mut out = Vec::new();'];
  function literal(value) {
    if(value.length) lines.push('    out.extend_from_slice(&['+
      Array.from({length:value.length},(_,i)=>value.charCodeAt(i)).join(', ')+']);');
  }
  literal(expression.head.text);
  for(const span of expression.templateSpans) {
    switch(span.expression.getText(tree)) {
      case 'verb': lines.push('    out.extend(verb.encode_utf16());'); break;
      case 'target.displayPath': lines.push('    out.extend_from_slice(&path.0);'); break;
      default: throw Error('Unrecognized observation message argument');
    }
    literal(span.literal.text);
  }
  lines.push('    FsIssue::new(FsCode::V_'+code+', WireText(out))');
  return lines.join('\n');
}

// An enum's Rust variant numbers follow declaration order. Derive the version
// projection from the TS arms so reordered provider types keep their meaning.
function versionProjection(tree, name, withVersion, withoutVersion, rust, fn) {
  const decl=tree.statements.find(s=>ts.isTypeAliasDeclaration(s)&&s.name.text===name);
  if(!decl||!ts.isUnionTypeNode(decl.type)||decl.type.types.length!==2) throw Error('Unsupported '+name);
  const arms=new Map();
  for (const [index,arm] of decl.type.types.entries()) {
    if(!ts.isTypeLiteralNode(arm)||!arm.members.every(m=>ts.isPropertySignature(m)&&!m.questionToken))
      throw Error('Invalid record in '+name);
    const tag=arm.members.find(m=>m.name.getText(tree)==='kind')?.type;
    if(!tag||!ts.isLiteralTypeNode(tag)||!ts.isStringLiteral(tag.literal))throw Error('Missing '+name+' tag');
    const choice=tag.literal.text,version=arm.members.find(m=>m.name.getText(tree)==='version');
    if(arms.has(choice)||(choice===withVersion ? arm.members.length!==2||version?.type?.getText(tree)!=='FsVersion' :
      choice!==withoutVersion||arm.members.length!==1))throw Error('Unexpected '+name+' variant '+choice);
    arms.set(choice,index);
  }
  return 'pub(crate) fn '+fn+'(value: &'+rust+') -> Option<&Version> {\n    match value {\n        '+
    rust+'::V'+arms.get(withVersion)+'(entry) => Some(&entry.f_version),\n        '+
    rust+'::V'+arms.get(withoutVersion)+'(_) => None,\n    }\n}';
}

export function observationPolicyContract(sources) {
  const fs=sources.get(fsTypesPath).toString(),tree=ts.createSourceFile(fsTypesPath,fs,ts.ScriptTarget.Latest,true);
  const codes=contracts(fsTypesPath,fs)?.items.find(item=>item.name==='FsErrorCode')?.values;
  if(!codes) throw Error('Missing filesystem failure codes');
  const projections=[
    versionProjection(tree,'FsObservation','present','absent','Observation','observed_version'),
    versionProjection(tree,'FsWriteIntent','replaceIfVersion','createIfAbsent','WriteIntent','write_guard'),
  ];
  const fields=new Map(), hooks=[], diagnostics=[];
  for(const [file,expected] of Object.entries(modelShapes)) {
    const path=observationRoot+file, raw=sources.get(path).toString(), replacements=[];
    const tree=ts.createSourceFile(path,raw,ts.ScriptTarget.Latest,true);
    if(tree.parseDiagnostics.length) throw Error('Malformed observation policy '+path);
    function replace(node,value) {replacements.push([node.getStart(tree),node.end,JSON.stringify(value)]);}
    function field(node,name) {
      if(!ts.isStringLiteral(node)||!node.text.isWellFormed()||fields.has(name)) throw Error('Missing observation '+name);
      fields.set(name,node.text);replace(node,name);
    }
    function walk(node) {
      if(ts.isVariableDeclaration(node)&&node.name.getText(tree)==='name') field(node.initializer,'PLUGIN_NAME');
      if(ts.isCallExpression(node)&&node.expression.getText(tree)==='ctx.effect') field(node.arguments[1],'TEARDOWN_LABEL');
      if(ts.isCallExpression(node)&&node.expression.getText(tree)==='ctx.on') {
        const [name,fn]=node.arguments;
        const matches=[...fn.getText(tree).matchAll(/\bgate\.(\w+)\(/g)];
        const kind=matches.length===1 && entries.get(matches[0][1]);
        if(!kind||!ts.isStringLiteral(name)||!name.text.isWellFormed()||hooks.some(h=>h.kind===kind||h.name===name.text)) throw Error('Invalid observation listener');
        hooks.push({kind,name:name.text});replace(name,'HOOK_'+kind);
      }
      if(ts.isThrowStatement(node)) {
        const call=node.expression;
        if(!ts.isNewExpression(call)||call.expression.getText(tree)!=='FsError'||!ts.isStringLiteral(call.arguments?.[1])) throw Error('Invalid observation failure');
        const [template,code]=call.arguments, condition=node.parent.parent.expression?.getText(tree);
        const fn=new Map([['!owner || prior === undefined','unseen'],["prior.kind === 'absent'",'absent']]).get(condition);
        if(!fn||diagnostics.some(d=>d.name===fn)) throw Error('Unrecognized observation guard');
        diagnostics.push({name:fn,body:message(template,code.text,tree,codes)});
        replace(template,'TEXT_'+fn);replace(code,'CODE_'+fn);
      }
      ts.forEachChild(node,walk);
    }
    walk(tree);
    let stable=raw;
    for(const [a,b,value] of replacements.sort((x,y)=>y[0]-x[0])) stable=stable.slice(0,a)+value+stable.slice(b);
    const ast=ts.createSourceFile(path,stable,ts.ScriptTarget.Latest,true);
    const shape=ts.createPrinter({removeComments:true,newLine:ts.NewLineKind.LineFeed}).printFile(ast);
    const hash=createHash('sha256').update(shape).digest('hex');
    if(hash!==expected) throw Error('Unreviewed observation model '+file+' '+hash);
  }
  if(hooks.length!==4||fields.size!==2||diagnostics.length!==2) throw Error('Incomplete observation contract');
  return ['use super::{FsCode, FsIssue, ListenerKind, Observation, Version, WireText, WriteIntent};',...projections,
    ...[...fields].map(([k,v])=>'pub const '+k+': &str = '+rustString(v)+';'),
    'pub const LISTENERS: &[(&str, ListenerKind)] = &[',
    ...hooks.map(h=>'    ('+rustString(h.name)+', ListenerKind::'+h.kind+'),'),'];',
    ...diagnostics.map(d=>'pub(super) fn '+d.name+'(verb: &str, path: &WireText) -> FsIssue {\n'+d.body+'\n}'),''].join('\n');
}
