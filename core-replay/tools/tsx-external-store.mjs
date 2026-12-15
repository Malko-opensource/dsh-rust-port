import ts from 'typescript';
import {retainedPropShape} from './tsx-projections.mjs';

// Match the actual imported function, including a named alias. A locally
// shadowed identifier or a similarly named function from another library does
// not give us the React subscription contract.
export function externalStoreCalls(tree){
  const options={noLib:true,noResolve:true,types:[],jsx:ts.JsxEmit.Preserve};
  const host=ts.createCompilerHost(options);
  host.getSourceFile=file=>file===tree.fileName?tree:undefined;
  const checker=ts.createProgram([tree.fileName],options,host).getTypeChecker(),imports=new Set();
  for(const s of tree.statements){
    if(!ts.isImportDeclaration(s)||s.moduleSpecifier.text!=='react'||s.importClause?.isTypeOnly)continue;
    const names=s.importClause?.namedBindings;
    if(!names||!ts.isNamedImports(names))continue;
    for(const e of names.elements)if(!e.isTypeOnly&&(e.propertyName??e.name).text==='useSyncExternalStore'){
      const symbol=checker.getSymbolAtLocation(e.name);
      if(symbol)imports.add(symbol);
    }
  }
  return call=>ts.isIdentifier(call.expression)&&imports.has(checker.getSymbolAtLocation(call.expression));
}

// Initial hydration uses React's third argument. An identical stable binding
// gives the same read on both sides. Different server/client readers need an
// explicit hydration boundary before they can be converted.
export function externalStoreRead(call,tree,cell,subscriptions){
  const [subscribe,read,server]=call.arguments;
  if(call.questionDotToken||!read||call.arguments.length>3||call.arguments.some(ts.isSpreadElement))
    throw Error('Unsupported external-store call '+call.getText(tree));
  if(server&&(!ts.isIdentifier(read)||!ts.isIdentifier(server)||server.text!==read.text))
    throw Error('External store needs a separate hydration snapshot');
  const args=[subscribe,read,...(server?[server]:[])].map(a=>a.getText(tree));
  return cell+'.read('+subscriptions+', '+args.join(', ')+')';
}

// Preserve the same named, structural props and the identity of the shared
// toolbar labels in the public Svelte module. Types come from the same pinned
// source set as the two runtime bodies.
export function readBlockDeclarations(sources){
  const base='packages/client/ui-primitives/src/client/',out='app/src/markdown/';
  const read=name=>ts.createSourceFile(base+name,sources.get(base+name).toString(),ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  const component=read('ReadBlock.tsx'),toolbar=read('CodeToolbar.tsx');
  const published=n=>n.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword);
  const labels=toolbar.statements.find(s=>ts.isInterfaceDeclaration(s)&&published(s)&&s.name.text==='CodeToolbarLabels');
  const rows=component.statements.filter(published);
  const types=rows.filter(s=>ts.isTypeAliasDeclaration(s)||ts.isInterfaceDeclaration(s));
  const functions=rows.filter(ts.isFunctionDeclaration),values=rows.filter(ts.isVariableStatement);
  if(!labels||functions.length!==1||functions[0].name?.text!=='ReadBlock'||functions[0].parameters.length!==1||
    !functions[0].parameters[0].type||!ts.isTypeReferenceNode(functions[0].parameters[0].type)||
    functions[0].parameters[0].type.typeName.getText(component)!=='ReadBlockProps'||
    rows.length!==types.length+functions.length+values.length)throw Error('Unrecognized public ReadBlock declarations');
  const printer=ts.createPrinter({removeComments:true}),print=(s,t)=>printer.printNode(ts.EmitHint.Unspecified,s,t);
  const baseType=print(labels,toolbar),own=types.map(s=>print(s,component));
  const closed=[baseType,...own].join('\n');
  if(!types.every(s=>retainedPropShape('read-block.ts',closed,s.name.text)))throw Error('Open ReadBlock prop declaration');
  const constants=[];
  for(const s of values)for(const d of s.declarationList.declarations){
    if(!(s.declarationList.flags&ts.NodeFlags.Const)||!ts.isIdentifier(d.name)||!d.initializer||!ts.isNumericLiteral(d.initializer))
      throw Error('Unrecognized ReadBlock value declaration');
    constants.push('export declare const '+d.name.text+': '+d.initializer.text+';');
  }
  return new Map([[out+'generated/CodeToolbarLabels.d.ts',baseType+'\n'],[out+'ReadBlock.svelte.d.ts',[
    'import type {Component} from "svelte";','import type {CodeToolbarLabels} from "./generated/CodeToolbarLabels.js";',
    ...own,...constants,'declare const ReadBlock: Component<ReadBlockProps>;','export default ReadBlock;','',
  ].join('\n')]]);
}
