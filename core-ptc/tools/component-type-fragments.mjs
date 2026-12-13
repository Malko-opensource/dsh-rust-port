import ts from 'typescript';
import {readFileSync} from 'node:fs';
import {join,posix} from 'node:path';
import {browserCompilerEnvironment} from './browser-compiler-environment.mjs';
import {installedNamedTypeScopes} from './named-type-scope.mjs';
import {moduleSpecifier} from './client-modules.mjs';

const has=(s,k)=>s.modifiers?.some(m=>m.kind===k);
const typeDeclaration=s=>ts.isInterfaceDeclaration(s)||ts.isTypeAliasDeclaration(s);
export const componentTypePath=path=>'app/src/client-type-fragments/'+path.replace(/\.tsx?$/,'.d.ts');

// A caller can import the props of an as-yet untranslated component. Give its
// type-only exports a single checked owner without declaring a callable Svelte
// component. All source module-augmentation dependencies must remain visible.
export function componentTypeFragment(path,project,matchExternal,{literalConstants=false}={}){
  if(!/\.tsx?$/.test(path)||!project)return;
  const raw=project.sourceDeclaration??project.declaration;
  const tree=ts.createSourceFile(path+'.d.ts',raw,ts.ScriptTarget.Latest,true);
  if(tree.parseDiagnostics.length||!ts.isExternalModule(tree)||tree.referencedFiles.length||tree.typeReferenceDirectives.length||tree.libReferenceDirectives.length)return;
  const names=new Set(),retained=new Set(),removedNames=new Set(),inline=new Set(),imports=[],kept=[],barrelScopes=new Set();
  let hasBarrel=false;
  function identifiers(n){if(ts.isIdentifier(n))retained.add(n.text);ts.forEachChild(n,identifiers);}
  function inlineImports(n){const lit=moduleSpecifier(n);if(lit){if(!ts.isStringLiteralLike(lit)||n.attributes)return true;inline.add(lit.text);}return ts.forEachChild(n,inlineImports);}
  const locals=new Map();
  for(const st of tree.statements.filter(typeDeclaration)){
    const name=st.name.text;
    if(!locals.has(name))locals.set(name,[]);
    locals.get(name).push(st);
    if(has(st,ts.SyntaxKind.ExportKeyword))retained.add(name);
  }
  // Private helpers used only by an omitted callable have no public binding.
  // Keep all merged declarations and the transitive lexical type dependencies.
  for(const name of retained)for(const st of locals.get(name)??[])identifiers(st);
  for(const st of tree.statements){
    if(typeDeclaration(st)&&!has(st,ts.SyntaxKind.DefaultKeyword)){
      if(has(st,ts.SyntaxKind.ExportKeyword))names.add(st.name.text);
      if(retained.has(st.name.text))kept.push(st.getText(tree));
      else if(inlineImports(st))return;
    }else if(ts.isImportDeclaration(st)&&!st.attributes&&ts.isStringLiteral(st.moduleSpecifier))imports.push(st);
    else if(ts.isFunctionDeclaration(st)&&st.name&&!has(st,ts.SyntaxKind.DefaultKeyword)){
      if(inlineImports(st))return;
      removedNames.add(st.name.text);
    }else if(ts.isVariableStatement(st)&&path.endsWith('.tsx')&&
      (st.declarationList.flags&ts.NodeFlags.Const)&&has(st,ts.SyntaxKind.DeclareKeyword)){
      for(const d of st.declarationList.declarations){
        if(!ts.isIdentifier(d.name))return;
        if(d.initializer){
          if(!literalConstants||d.type||!(ts.isStringLiteral(d.initializer)||ts.isNumericLiteral(d.initializer)||
            [ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.FalseKeyword].includes(d.initializer.kind)))return;
        }else if(!d.type||inlineImports(d.type))return;
        removedNames.add(d.name.text);
      }
    }else if(ts.isExportDeclaration(st)&&st.moduleSpecifier&&ts.isStringLiteral(st.moduleSpecifier)&&!st.attributes){
      // A named type-only import can select from a mixed barrel without
      // advertising its unported value exports. A dropped star still carries
      // its ambient scope, and never grants access to unlisted names.
      hasBarrel=true;
      const spec=st.moduleSpecifier.text;
      if(st.exportClause&&!ts.isNamedExports(st.exportClause))return;
      const selected=[];
      for(const e of st.exportClause?.elements??[]){
        if(!ts.isIdentifier(e.name)||e.propertyName&&!ts.isIdentifier(e.propertyName))return;
        if(!st.isTypeOnly&&!e.isTypeOnly)continue;
        if(names.has(e.name.text))return;
        names.add(e.name.text);
        selected.push(e.propertyName?e.propertyName.text+' as '+e.name.text:e.name.text);
      }
      if(selected.length)kept.push('export type { '+selected.join(', ')+' } from '+JSON.stringify(spec)+';');
      else barrelScopes.add(spec);
    }else if(!(ts.isExportDeclaration(st)&&!st.moduleSpecifier&&st.exportClause&&ts.isNamedExports(st.exportClause)&&!st.exportClause.elements.length))return;
  }
  if(!hasBarrel&&(!path.endsWith('.tsx')||!removedNames.size)||[...removedNames].some(n=>retained.has(n)))return;
  const dependencies=new Set([...inline,...barrelScopes]),preamble=[];
  for(const st of imports){
    const clause=st.importClause,bindings=clause?.namedBindings;
    const locals=[clause?.name?.text,...(bindings&&ts.isNamedImports(bindings)?bindings.elements.map(b=>b.name.text):[bindings?.name?.text])];
    const spec=st.moduleSpecifier.text;
    if(locals.some(name=>name&&retained.has(name))){preamble.push(st.getText(tree));if(!project.externalScopes?.[spec]?.effects?.length)dependencies.delete(spec);}
    else dependencies.add(spec);
  }
  const directives=new Set(),scope=[];
  for(const spec of dependencies){
    const proof=project.externalScopes?.[spec];
    if(proof&&!proof.internal&&proof.effects?.length){
      const name=matchExternal(spec,proof,componentTypePath(path));if(!name)return;
      directives.add(name);
    }else if(proof?.target===null&&!proof.effects?.length){continue;}
    else scope.push('import type {} from '+JSON.stringify(spec)+';');
  }
  const proof={names:[...names].sort(),removed:[...removedNames].sort(),scopes:[...directives].sort()};
  const declaration=[...proof.scopes.map(n=>'/// <reference types="'+n+'" preserve="true" />'),...preamble,...scope,...kept,'export {};',''].join('\n');
  return {declaration,proof};
}

export function componentFragmentResolver(root,projects,options){
  const env=browserCompilerEnvironment(root,new Map(),new Map());
  const match=installedNamedTypeScopes(ts,root,env.host,env.options),cache=new Map();
  return path=>{
    if(!cache.has(path))cache.set(path,componentTypeFragment(path,projects.get(path),match,options));
    return cache.get(path);
  };
}

export function acceptsComponentFragment(node,fragment){
  const names=fragment.proof.names;
  if(ts.isImportTypeNode(node))return !node.isTypeOf&&node.qualifier&&ts.isIdentifier(node.qualifier)&&names.includes(node.qualifier.text);
  const list=ts.isImportDeclaration(node)?!node.importClause?.name&&node.importClause?.namedBindings:ts.isExportDeclaration(node)?node.exportClause:undefined;
  return !!list&&(ts.isNamedImports(list)||ts.isNamedExports(list))&&list.elements.every(s=>names.includes((s.propertyName??s.name).text));
}

export function verifyComponentFragmentLinks(root,manifest){
  const fragments=new Map(manifest.componentTypeFragments.map(r=>[r.target,{proof:r.componentFragment}]));
  for(const row of [...manifest.browserValues.filter(r=>r.whole),...manifest.browserTypes,...manifest.componentTypeFragments]){
    const target=row.declarationTarget??row.target;
    const tree=ts.createSourceFile(target,readFileSync(join(root,target),'utf8'),ts.ScriptTarget.Latest,true);
    function visit(n){
      const literal=moduleSpecifier(n);
      if(literal&&ts.isStringLiteralLike(literal)&&literal.text.startsWith('.')){
        const to=posix.join(posix.dirname(target),literal.text.replace(/\.js$/,'.d.ts'));
        if(to.startsWith('app/src/client-type-fragments/')&&(!fragments.has(to)||!acceptsComponentFragment(n,fragments.get(to))))
          throw Error('Unpublished component binding in '+target+' -> '+to);
      }
      ts.forEachChild(n,visit);
    }
    visit(tree);
  }
}
