import ts from 'typescript';
import {posix} from 'node:path';
import {requirePopup} from './popup-hooks.mjs';

const base='packages/client/ui-primitives/src/client/';
const types='app/src/popup-types.ts';
export function componentMenu(sources) {
  const file=ts.createSourceFile('MenuSurface.tsx',sources.get(base+'MenuSurface.tsx').toString(),ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  const constant=file.statements.find(n=>ts.isVariableStatement(n)&&n.declarationList.declarations[0].name.text==='MENU_TRANSITION_MS');
  requirePopup(constant,'menu transition durations');
  return constant.getText(file)+';\n';
}

export function popupTypes(sources) {
  const declarations=['import type {Snippet} from "svelte";',
    'export type PopupContent = Snippet | string | number | bigint | boolean | null | undefined | Iterable<PopupContent> | PromiseLike<PopupContent>;',
    'type RefObject<T> = {current:T};'];
  const printer=ts.createPrinter({removeComments:true});
  function typeSource(n,tree) {
    return printer.printNode(ts.EmitHint.Unspecified,n,tree).replace(/\bReactNode\b/g,'PopupContent');
  }
  for(const file of ['Menu.tsx','Toast.tsx','pointer-grace.ts','ConnectionIndicator.tsx','StateDot.tsx']) {
    const tree=ts.createSourceFile(file,sources.get(base+file).toString(),ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
    for(const n of tree.statements) {
      if((ts.isTypeAliasDeclaration(n)||ts.isInterfaceDeclaration(n))&&n.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)) declarations.push(typeSource(n,tree));
      if(ts.isFunctionDeclaration(n)&&['Menu','Toast','StateDot','ConnectionIndicator'].includes(n.name?.text))declarations.push('export type '+n.name.text+'Props = '+typeSource(n.parameters[0].type,tree)+';');
    }
  }
  return [types,declarations.join('\n')+'\n'];
}

export function popupPublicExports(indexSource,indexTarget) {
  const tree=ts.createSourceFile('index.ts',indexSource.toString(),ts.ScriptTarget.Latest,true);
  const values=new Map([['Menu.tsx',['Menu','MenuItemButton']],['MenuSurface.tsx',['MenuSurface','MENU_TRANSITION_MS']],
    ['StateDot.tsx',['StateDot']],['ConnectionIndicator.tsx',['ConnectionIndicator']],['Toast.tsx',['Toast']],['pointer-grace.ts',['usePointerGrace']]]);
  const additions=[];
  const request=(name,target,defaultValue=false,typeOnly=false)=>{
    const relative=posix.relative(posix.dirname(indexTarget),target);
    additions.push('export '+(typeOnly?'type ':'')+'{ '+(defaultValue?'default as ':'')+name+' } from '+JSON.stringify(relative.startsWith('.')?relative:'./'+relative)+';');
  };
  for(const s of tree.statements){
    if(!ts.isExportDeclaration(s)||!s.moduleSpecifier||!s.exportClause||!ts.isNamedExports(s.exportClause))continue;
    const file=posix.basename(s.moduleSpecifier.text);
    if(!values.has(file))continue;
    for(const e of s.exportClause.elements){
      const name=e.name.text;
      if(s.isTypeOnly||e.isTypeOnly) {
        if(['Menu.tsx','StateDot.tsx','ConnectionIndicator.tsx'].includes(file))request(name,types,false,true);
        continue;
      }
      requirePopup(!e.propertyName&&values.get(file).includes(name),'public menu export '+name);
      if(name==='MENU_TRANSITION_MS')request(name,'app/src/component-menu.js');
      else if(name==='usePointerGrace')request(name,'app/src/menu-hooks.svelte.js');
      else request(name,'app/src/primitives/'+name+'.svelte',true);
    }
  }
  requirePopup(additions.length===15,'public popup exports');
  return additions.join('\n')+'\n';
}
