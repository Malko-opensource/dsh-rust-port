import ts from 'typescript';
import {posix} from 'node:path';
import {slotCorePath} from './root-slots.mjs';

const localeBase=()=>posix.join('app/src/ported',posix.dirname(slotCorePath),'locale-types.d.ts');
const exposed=n=>n.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword);
const parse=(path,bytes)=>ts.createSourceFile(path,bytes.toString(),ts.ScriptTarget.Latest,true);

export function localeAlias(tree,name){
  const matches=tree.statements.filter(s=>ts.isTypeAliasDeclaration(s)&&exposed(s)&&s.name.text===name);
  if(matches.length!==1||matches[0].typeParameters)return;
  const type=matches[0].type,arg=type.typeArguments?.[0];
  if(!ts.isImportTypeNode(type)||type.isTypeOf||!ts.isStringLiteral(type.argument.literal??type)||
      !ts.isIdentifier(type.qualifier??type)||type.qualifier.text!=='TranslateNS'||type.typeArguments?.length!==1||
      !ts.isTypeQueryNode(arg)||!ts.isIdentifier(arg.exprName))return;
  const ds=tree.statements.filter(s=>ts.isVariableStatement(s)&&exposed(s)&&s.declarationList.flags&ts.NodeFlags.Const)
    .flatMap(s=>[...s.declarationList.declarations]).filter(d=>ts.isIdentifier(d.name)&&d.name.text===arg.exprName.text);
  const ns=ds.length===1&&ds[0].initializer;
  if(!ns||!ts.isStringLiteralLike(ns))return;
  const spec=type.argument.literal.text;
  const augmented=tree.statements.some(s=>ts.isModuleDeclaration(s)&&ts.isStringLiteral(s.name)&&
    s.name.text===spec&&s.body&&ts.isModuleBlock(s.body)&&s.body.statements.some(i=>
      ts.isInterfaceDeclaration(i)&&i.name.text==='LocaleNamespaceMap'&&i.members.some(m=>
        ts.isPropertySignature(m)&&m.name.text===ns.text)));
  return augmented?{spec,ns:ns.text}:undefined;
}

// The locale declaration generator already validates namespace registrations,
// dictionary keys and the one shared TranslateNS identity. Reuse its exact
// published declaration instead of declaring a second, same-shaped callback.
export function localePropType(path,name,{sources,output,localeTypes,resolvePath}){
  const target=localeTypes.get(path),bytes=target&&output.get(target),source=sources.get(path);
  if(!bytes||!source||!target.startsWith('app/src/')||posix.normalize(target)!==target||!target.endsWith('.d.ts'))return;
  const original=localeAlias(parse(path,source),name),emitted=localeAlias(parse(target,bytes),name);
  if(!original||!emitted||original.ns!==emitted.ns||resolvePath(path,original.spec)!==slotCorePath||!emitted.spec.startsWith('.'))return;
  const base=posix.join(posix.dirname(target),emitted.spec.replace(/\.js$/,'.d.ts')),baseBytes=output.get(base);
  if(base!==localeBase()||!baseBytes)return;
  const bt=parse(base,baseBytes);
  if(bt.statements.some(n=>ts.isImportDeclaration(n)||ts.isExportDeclaration(n))||
     !bt.statements.some(n=>exposed(n)&&ts.isTypeAliasDeclaration(n)&&n.name.text==='TranslateNS'))return;
  return {object:false,target,bytes:{entry:target,files:new Map([[target,bytes],[base,baseBytes]])}};
}
