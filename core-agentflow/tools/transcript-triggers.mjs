import ts from 'typescript';
import {browserModule} from './browser-declarations.mjs';
import {lowerMarkdownView,primitiveBase} from './markdown-views.mjs';

const chat='packages/client/ui-chat/src/client/';
export const triggerViewPath=chat+'chat/TurnTriggerNodeView.tsx';
export const triggerMessagePath=chat+'conversation-nodes/message.ts';
const originalIcons=primitiveBase+'icons/index.tsx',barrel=primitiveBase+'index.ts';
const primitive='@deepseek-ai/dsh-client-ui-primitives/client';
const nativeBase='app/src/transcript-triggers/',generated='app/src/markdown/generated/TurnTriggerNodeView.js';
export const triggerSources=[triggerViewPath,triggerMessagePath];
export const triggerProofs=[originalIcons,barrel];
export function triggerTargets(path){
  if(path===triggerViewPath)return [generated,...['TurnTriggerNodeView.svelte','TurnTriggerNodeView.svelte.d.ts','index.js','index.d.ts'].map(n=>nativeBase+n)];
  return path===triggerMessagePath?['message.js','message.d.ts'].map(n=>nativeBase+n):[];
}

export function transcriptTriggerFiles(sources){
  const parse=path=>ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true,path.endsWith('.tsx')?ts.ScriptKind.TSX:ts.ScriptKind.TS);
  const out=new Map(),tree=parse(triggerViewPath),icons=parse(originalIcons),publicIndex=parse(barrel);
  const bar=publicIndex.statements.filter(s=>ts.isExportDeclaration(s)&&s.moduleSpecifier?.text==='./icons/index.tsx'&&!s.isTypeOnly);
  if(bar.length!==1||bar[0].exportClause)throw Error('Missing public icon exports');
  const names=new Set();
  for(const s of icons.statements){
    if(!ts.isVariableStatement(s)||!s.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword))continue;
    for(const d of s.declarationList.declarations)if(ts.isCallExpression(d.initializer)&&d.initializer.expression.text==='productIcon')names.add(d.name.text);
  }
  const name='TurnTriggerNodeView',fn=tree.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name?.text===name);
  const data=tree.statements.filter(ts.isVariableStatement);
  if(tree.parseDiagnostics.length||!fn?.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)||data.length!==1||
    tree.statements.some(s=>s!==fn&&s!==data[0]&&!ts.isImportDeclaration(s))||
    data[0].modifiers?.length||!(data[0].declarationList.flags&ts.NodeFlags.Const))throw Error('Unsupported trigger module initialization');
  const table=data[0].declarationList.declarations[0]?.initializer;
  const bindings=tree.statements.find(s=>ts.isImportDeclaration(s)&&s.moduleSpecifier.text===primitive)?.importClause?.namedBindings;
  const glyphs=new Set(bindings?.elements?.filter(b=>!b.isTypeOnly&&names.has((b.propertyName??b.name).text)).map(b=>b.name.text));
  if(data[0].declarationList.declarations.length!==1||!table||!ts.isObjectLiteralExpression(table)||!table.properties.every(p=>
    ts.isPropertyAssignment(p)&&ts.isIdentifier(p.name)&&ts.isIdentifier(p.initializer)&&glyphs.has(p.initializer.text)))throw Error('Unsupported trigger icon map');
  const sourceType=fn.parameters[0]?.type?.getText(tree);
  if(fn.parameters.length!==1||!sourceType||!/^Pick<ChatNodeViewProps<'turn-trigger'>, 'node' \| 't'>$/.test(sourceType))
    throw Error('Unsupported trigger slot signature');
  const values=new Map(['turn-trigger','message-chrome'].map(v=>[chat+'chat/'+v+'.ts','app/src/client-modules/'+chat+'chat/'+v+'.js']));
  const controls=new Map([[primitive,{names,target:'app/src/ported/'+primitiveBase+'icons/index.ts'}]]);
  const [js,component,componentTypes,index,indexTypes]=triggerTargets(triggerViewPath);
  out.set(js,lowerMarkdownView(triggerViewPath,tree.text,s=>{throw Error('Unexpected trigger dependency '+s);},{provideId:true,controls,values}));
  out.set(component,'<script>\n  import Mounted from "../markdown/Mounted.svelte";\n  import {'+name+'} from "../markdown/generated/'+name+'.js";\n  let props=$props();\n  const instanceId=$props.id();\n</script>\n\n<Mounted factory={'+name+'} {props} {instanceId}/>\n');
  out.set(index,'export {default as '+name+'} from "./'+name+'.svelte";\n');
  out.set(componentTypes,'export {'+name+' as default} from "./index.js";\n');
  out.set(indexTypes,'import type {Component} from "svelte";\nimport type {} from "./message.js";\nimport type {ChatNodeViewProps} from "../client-modules/'+chat+'contract/slots.js";\nexport declare const '+name+': Component<'+sourceType+'>;\n');
  const [msg,dts]=triggerTargets(triggerMessagePath);
  out.set(msg,browserModule(parse(triggerMessagePath),{target:msg,imports:{
    '@deepseek-ai/dsh-session/surface':'../client-modules/packages/core/session/src/surface.js',
    './common.ts':'../client-modules/'+chat+'conversation-nodes/common.js',
    './event-projection.ts':'../client-modules/'+chat+'conversation-nodes/event-projection.js',
  }}));
  out.set(dts,'export * from "../client-types/'+triggerMessagePath.replace(/\.ts$/,'.js')+'";\n');
  return out;
}
