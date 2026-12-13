import ts from 'typescript';
import {createHash} from 'node:crypto';
import {rustString} from './contracts.mjs';

export const bootPatchInputsSource='packages/boot/app-boot/src/index.ts';
export const bootPatchInputsTarget='runtime/src/profile_preflight/patch_input_contract.rs';
const owners=['loadOptionalPatches','loadOverlayPatches','anchorInsertedPluginNames','parsePatchList'];
const need=(ok,why)=>{if(!ok)throw Error('Unsupported boot patch input '+why);};
function walk(node,visit){visit(node);ts.forEachChild(node,n=>walk(n,visit));}
export function bootPatchInputsContract(sources){
  const doc=ts.createSourceFile(bootPatchInputsSource,sources.get(bootPatchInputsSource).toString(),ts.ScriptTarget.Latest,true);
  need(!doc.parseDiagnostics.length,'syntax');
  const nodes=owners.map(name=>doc.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name?.text===name));need(nodes.every(Boolean),'declaration');
  const printer=ts.createPrinter({removeComments:true,newLine:ts.NewLineKind.LineFeed});
  const imports=doc.statements.filter(s=>ts.isImportDeclaration(s)&&['node:path','node:url','node:fs','@deepseek-ai/cordis-plugin-include'].includes(s.moduleSpecifier.text));
  const shape=[...imports,...nodes].map(n=>printer.printNode(ts.EmitHint.Unspecified,n,doc)).join('\n');
  const sig=createHash('sha256').update(shape).digest('hex');
  need(sig==='61bdddbe8da3b72fc7c22f834446ec4c7bbd1d8d3eff485a9995b9fe433b4829','AST contracts '+sig);
  const out=['// Generated from the original patch loading, validation and anchoring functions.'];
  function literal(n){need(ts.isStringLiteral(n),'literal');return rustString(n.text);}
  for(const [i,key] of [[0,'OPTIONAL'],[1,'REQUIRED']]){
    const stmt=nodes[i].body.statements.at(-1);need(ts.isReturnStatement(stmt)&&ts.isCallExpression(stmt.expression),'reader return');
    out.push('pub(super) const '+key+': &str = '+literal(stmt.expression.arguments[3])+';');
  }
  const anchor=nodes[2];const prefixes=[];
  walk(anchor,n=>{if(ts.isCallExpression(n)&&n.expression.getText()==='entry.name.startsWith')prefixes.push(literal(n.arguments[0]));});
  out.push('pub(super) const RELATIVE_PREFIXES: &[&str] = &['+prefixes.join(', ')+'];');
  function diagnostic(name,params,node,args){
    const t=node.expression.arguments[0];need(ts.isTemplateExpression(t)&&t.templateSpans.length===args.length,'diagnostic template');
    const fmt=t.head.text+t.templateSpans.map(s=>'{}'+s.literal.text).join('');
    out.push('pub(super) fn '+name+'('+params+') -> String { format!('+rustString(fmt)+', '+args.join(', ')+') }');
  }
  const throws=n=>{const all=[];walk(n,node=>{if(ts.isThrowStatement(node))all.push(node);});return all;};
  for(const [i,fn] of [[0,'optional_read_error'],[1,'required_read_error']])diagnostic(fn,'bin: &str, file: &str, detail: &str',throws(nodes[i])[0],['bin','file','detail']);
  const [syntax,top,entry]=throws(nodes[3]);
  diagnostic('yaml_error','bin: &str, label: &str, file: &str, detail: &str',syntax,['bin','label','file','detail']);
  diagnostic('list_error','bin: &str, label: &str, file: &str',top,['bin','label','file']);
  diagnostic('entry_error','bin: &str, label: &str, index: usize, file: &str',entry,['bin','label','index + 1','file']);
  return out.join('\n')+'\n';
}
