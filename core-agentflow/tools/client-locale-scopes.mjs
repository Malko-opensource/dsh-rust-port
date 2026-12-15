import ts from 'typescript';
import {createHash} from 'node:crypto';
import {posix} from 'node:path';
import {localeOwner,slotOwner,localeBaseTypeTarget} from './locale-namespaces.mjs';

const slots='@deepseek-ai/dsh-client-ui-slots/client',locale='@deepseek-ai/dsh-client-locale/client';
const keyTypes=new Set(['TranslateNS','LocaleKeysOf','LocaleDictOf','PropsLocale']);
const base=localeBaseTypeTarget;
function relative(from,target){
  const s=posix.relative(posix.dirname(from),target.replace(/\.d\.ts$/,'.js'));
  return s.startsWith('.')?s:'./'+s;
}

function namespaceUses(path,declaration,accept,importedKey){
  const tree=ts.createSourceFile(path+'.d.ts',declaration,ts.ScriptTarget.Latest,true);
  const bindings=new Set(),keys=new Map(),reads=new Set(),specs=new Set([slots,locale]);
  for(const s of tree.statements){
    if(ts.isImportDeclaration(s)&&!s.attributes&&ts.isStringLiteral(s.moduleSpecifier)&&s.moduleSpecifier.text.startsWith('.')){
      const list=s.importClause?.namedBindings;
      if(list&&ts.isNamedImports(list))for(const b of list.elements){
        const literal=importedKey(s.moduleSpecifier.text,(b.propertyName??b.name).text);
        if(literal!==undefined)keys.set(b.name.text,literal);
      }
    }
    if(ts.isVariableStatement(s)&&(s.declarationList.flags&ts.NodeFlags.Const))for(const d of s.declarationList.declarations){
      const value=literalString(d);
      if(value!==undefined&&ts.isIdentifier(d.name))keys.set(d.name.text,value);
    }
  }
  for(const n of tree.statements)if(ts.isImportDeclaration(n)&&!n.attributes&&specs.has(n.moduleSpecifier.text)){
    const list=n.importClause?.namedBindings;
    if(list&&ts.isNamedImports(list))for(const b of list.elements){
      const name=(b.propertyName??b.name).text;
      if(keyTypes.has(name)&&accept(n.moduleSpecifier.text,name))bindings.add(b.name.text);
    }
  }
  function shadowed(n){
    const name=n.name&&ts.isIdentifier(n.name)&&n.name.text;
    if(name&&(ts.isTypeParameterDeclaration(n)||n.parent!==tree&&(ts.isTypeAliasDeclaration(n)||ts.isInterfaceDeclaration(n)||
      ts.isClassDeclaration(n)||ts.isEnumDeclaration(n)||ts.isModuleDeclaration(n))))bindings.delete(name);
    if(name&&(ts.isParameter(n)||ts.isVariableDeclaration(n)&&n.parent.parent?.parent!==tree||
      n.parent!==tree&&(ts.isClassDeclaration(n)||ts.isFunctionDeclaration(n)||ts.isEnumDeclaration(n)||ts.isModuleDeclaration(n))))keys.delete(name);
    ts.forEachChild(n,shadowed);
  }
  shadowed(tree);
  function visit(n){
    const named=ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName)&&bindings.has(n.typeName.text);
    const inline=ts.isImportTypeNode(n)&&!n.isTypeOf&&n.qualifier&&ts.isIdentifier(n.qualifier)&&keyTypes.has(n.qualifier.text)&&specs.has(n.argument.literal?.text)&&accept(n.argument.literal.text,n.qualifier.text);
    if((named||inline)&&n.typeArguments?.length===1){
      const arg=n.typeArguments[0];
      if(ts.isLiteralTypeNode(arg)&&ts.isStringLiteral(arg.literal))reads.add(arg.literal.text);
      else if(ts.isTypeQueryNode(arg)&&ts.isIdentifier(arg.exprName)&&keys.has(arg.exprName.text))reads.add(keys.get(arg.exprName.text));
    }
    ts.forEachChild(n,visit);
  }
  visit(tree);return reads;
}

function literalString(decl){
  if(decl.initializer&&ts.isStringLiteral(decl.initializer))return decl.initializer.text;
  if(!decl.initializer&&decl.type&&ts.isLiteralTypeNode(decl.type)&&ts.isStringLiteral(decl.type.literal))return decl.type.literal.text;
}

export function projectLocaleScopes(projects,owners){
  const byProject=new Map();
  for(const owner of owners){
    const project=projects.get(owner.path);
    if(!project?.configBlob||!project.sourceBlob)continue;
    const id=project.project+'#'+project.configBlob;
    if(!byProject.has(id))byProject.set(id,new Map());
    const names=byProject.get(id);
    for(const name of owner.names)names.set(name,names.has(name)?null:owner);
  }
  // Check where the source compiler actually resolved these imports. Published
  // .d.ts output is accepted only with the same path and content digest.
  const digest=new Map(),loads=(consumer,spec,source)=>{
    const proof=consumer?.externalScopes?.[spec],provider=projects.get(source);
    if(!proof?.internal||!provider)return false;
    if(proof.internal===source)return true;
    if(!provider.emittedPaths?.includes(proof.internal))return false;
    if(!digest.has(source))digest.set(source,createHash('sha256').update(provider.sourceDeclaration??provider.declaration).digest('hex'));
    return proof.declarationHash===digest.get(source);
  };
  const facades=new Map();
  for(const source of [slotOwner,localeOwner]){
    const p=projects.get(source);if(!p)continue;
    const tree=ts.createSourceFile(source+'.d.ts',p.sourceDeclaration??p.declaration,ts.ScriptTarget.Latest,true),names=new Set();
    for(const s of tree.statements){
      if(source===slotOwner&&ts.isTypeAliasDeclaration(s)&&s.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword))names.add(s.name.text);
      if(source===localeOwner&&ts.isExportDeclaration(s)&&s.moduleSpecifier?.text===slots&&s.exportClause&&ts.isNamedExports(s.exportClause)&&loads(p,slots,slotOwner)){
        for(const e of s.exportClause.elements)if(!e.propertyName)names.add(e.name.text);
      }
    }
    facades.set(source,names);
  }
  const constants=new Map();
  function importedKey(project,spec,name){
    const from=project.externalScopes?.[spec]?.internal;
    if(!from||!projects.has(from)||posix.join(posix.dirname(project.path),spec)!==from)return;
    if(!constants.has(from)){
      const p=projects.get(from),tree=ts.createSourceFile(from+'.d.ts',p.sourceDeclaration??p.declaration,ts.ScriptTarget.Latest,true),fields=new Map();
      for(const s of tree.statements)if(ts.isVariableStatement(s)&&s.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)&&
        (s.declarationList.flags&ts.NodeFlags.Const))for(const d of s.declarationList.declarations)if(ts.isIdentifier(d.name)){
        fields.set(d.name.text,fields.has(d.name.text)?undefined:literalString(d));
      }
      constants.set(from,fields);
    }
    return constants.get(from).get(name);
  }
  const common=owners.find(o=>o.path===localeOwner&&o.names.includes('common'));
  const commonProjects=new Set();
  if(common)for(const p of projects.values())if(loads(p,locale,localeOwner))commonProjects.add(p.project+'#'+p.configBlob);
  const cached=new Map();
  return (path)=>{
    if(cached.has(path))return cached.get(path);
    const project=projects.get(path),id=project?.project+'#'+project?.configBlob,local=byProject.get(id);
    if(!local||path===localeOwner||path===slotOwner)return [];
    const wanted=new Map();
    function add(owner,name){
      if(!wanted.has(owner))wanted.set(owner,new Set());
      wanted.get(owner).add(name);
    }
    for(const name of namespaceUses(path,project.sourceDeclaration??project.declaration,(s,n)=>{
      const source=s===slots?slotOwner:localeOwner;
      return facades.get(source)?.has(n)&&loads(project,s,source);
    },(s,n)=>importedKey(project,s,n))){
      const owner=local.get(name);
      if(owner&&owner.path!==path)add(owner,name);
    }
    if(wanted.size&&commonProjects.has(id))add(common,'common');
    const scopes=[...wanted].sort(([a],[b])=>a.path<b.path?-1:a.path>b.path?1:0)
      .map(([owner,names])=>({path:owner.path,target:owner.target,names:[...names].sort()}));
    cached.set(path,scopes);return scopes;
  };
}

export function includeProjectLocales(target,declaration,scopes){
  if(!scopes?.length)return declaration;
  // The original package's compiler sees this registration in another project
  // source. Only its concrete dictionary key type is shared across the two
  // published declaration graphs. No runtime entry or additional export is made.
  const live='app/src/client-modules/'+slotOwner.replace(/\.ts$/,'.d.ts');
  const imports=scopes.map(s=>'import type {} from '+JSON.stringify(relative(target,s.target))+';');
  const fields=scopes.flatMap(o=>o.names).map(key=>'        '+JSON.stringify(key)+': import('+
    JSON.stringify(relative(target,base))+').LocaleNamespaceMap['+JSON.stringify(key)+'];');
  return [...imports,'declare module '+JSON.stringify(relative(target,live))+' {','    interface LocaleNamespaceMap {',
    ...fields,'    }','}',declaration].join('\n');
}
