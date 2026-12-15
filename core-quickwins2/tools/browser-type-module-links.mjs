import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import ts from 'typescript';
import {browserCompilerEnvironment} from './browser-compiler-environment.mjs';
import {installedDeclarationModule} from './named-type-scope.mjs';
import {moduleSpecifier} from './client-modules.mjs';

export function browserTypeModuleResolver(root) {
  const {host,options}=browserCompilerEnvironment(root,new Map(),new Map());
  const {dependencies}=JSON.parse(readFileSync(join(root,'package.json')));
  return installedDeclarationModule(ts,root,host,options,dependencies);
}

export function linkedTypeModule(n,project,target,match) {
  const literal=moduleSpecifier(n);
  if(!literal||!ts.isStringLiteral(literal)||n.attributes)return;
  const spec=literal.text;
  if(!/^(?:@[\w.-]+\/)?[\w-][\w.-]*(?:\/[\w.-]+)*$/.test(spec)||spec.split('/').includes('..'))return;
  const explicit=ts.isImportDeclaration(n)&&n.importClause?.isTypeOnly||
    ts.isExportDeclaration(n)&&n.isTypeOnly||ts.isImportTypeNode(n)&&!n.isTypeOf;
  if(!explicit)return;
  return match?.(spec,project?.externalScopes?.[spec],target);
}

export function verifyLinkedTypeModules(root,rows,projects,libraries) {
  const match=browserTypeModuleResolver(root);
  let count=0;
  for(const row of rows){
    if(!row.linkedSurface&&!row.pinnedTypeModules?.length)continue;
    const target=row.declarationTarget??row.target;
    const tree=ts.createSourceFile(target,readFileSync(join(root,target),'utf8'),ts.ScriptTarget.Latest,true);
    const required=new Map((row.pinnedTypeModules??[]).map(r=>[r.specifier,r]));
    if(required.size!==(row.pinnedTypeModules?.length??0))throw Error('Duplicate public type module: '+target);
    const seen=new Set();
    function visit(n){
      const spec=moduleSpecifier(n)?.text;
      const expected=linkedTypeModule(n,projects.get(row.path),target,match);
      if(expected&&!required.has(spec)&&!libraries?.pin(spec,row.path))throw Error('Undeclared public type dependency: '+target+' -> '+spec);
      if(required.has(spec)){
        if(!expected||JSON.stringify(required.get(spec))!==JSON.stringify(expected))throw Error('Public type dependency differs: '+target+' -> '+spec);
        seen.add(spec);
      }
      ts.forEachChild(n,visit);
    }
    visit(tree);
    if(seen.size!==required.size)throw Error('Missing public type dependency: '+target);
    count+=seen.size;
  }
  return count;
}
