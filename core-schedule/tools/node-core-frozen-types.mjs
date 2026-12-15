import {createHash} from 'node:crypto';
import {posix} from 'node:path';
import ts from 'typescript';

export const outsideFrozen=Symbol('outside the frozen data constructor subset');
export function need(v){if(!v)throw outsideFrozen;return v;}
export const id=n=>n&&ts.isIdentifier(n)&&/^[A-Za-z_][A-Za-z0-9_]*$/.test(n.text);
const K=ts.SyntaxKind;
const ref=t=>t&&ts.isTypeReferenceNode(t)&&id(t.typeName)&&!t.typeArguments&&t.typeName.text;
const map=t=>ts.isTypeLiteralNode(t)&&t.members.length===1&&ts.isIndexSignatureDeclaration(t.members[0])&&
  !t.members[0].modifiers?.length&&t.members[0].parameters.length===1&&t.members[0].parameters[0].type?.kind===K.StringKeyword&&ref(t.members[0].type);
function container(t,name){return t&&ts.isUnionTypeNode(t)&&t.types.length===2&&t.types.some(m=>ts.isArrayTypeNode(m)&&ref(m.elementType)===name)&&t.types.some(m=>map(m)===name);}
function recursiveJson(decl){
  if(!ts.isTypeAliasDeclaration(decl)||decl.typeParameters||!ts.isUnionTypeNode(decl.type)||decl.type.types.length!==6)return false;
  const a=decl.type.types,n=decl.name.text;
  return [K.StringKeyword,K.BooleanKeyword,K.NumberKeyword].every(k=>a.some(t=>t.kind===k))&&
    a.some(t=>ts.isLiteralTypeNode(t)&&t.literal.kind===K.NullKeyword)&&
    a.some(t=>ts.isArrayTypeNode(t)&&ref(t.elementType)===n)&&a.some(t=>map(t)===n);
}
const exported=s=>s.modifiers?.some(m=>m.kind===K.ExportKeyword);
const blob=b=>createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');
const sha=s=>createHash('sha256').update(s).digest('hex');

export function frozenTypeGraph(sources,host,publicTypes){
  const rows=new Map(host.map(r=>[r.path,r])),emitted=new Map(),owners=new Map(publicTypes.map(r=>[r.path,r])),trees=new Map();
  for(const r of host)for(const p of r.emittedPaths??[])emitted.set(p,emitted.has(p)?null:r);
  function tree(path){
    if(!trees.has(path)){const bytes=Buffer.from(need(sources.get(path)));need(blob(bytes)===rows.get(path)?.sourceBlob);
      trees.set(path,ts.createSourceFile(path,bytes.toString(),99,true));}
    return trees.get(path);
  }
  function edge(path,spec){
    if(/^\.\.?\/[\w./-]+\.ts$/.test(spec))return posix.join(posix.dirname(path),spec);
    const scope=need(rows.get(path)?.externalScopes?.[spec]),target=need(emitted.get(scope.internal));
    need(sha(target.declaration)===scope.declarationHash);return target.path;
  }
  function resolve(path,name,deps,seen=new Set()){
    need(!seen.has(path+'\0'+name));seen.add(path+'\0'+name);const file=tree(path);deps.add(path);
    const hits=[];
    for(const s of file.statements){
      if((ts.isInterfaceDeclaration(s)||ts.isTypeAliasDeclaration(s))&&s.name.text===name&&exported(s))hits.push({path,name,decl:s});
      if(ts.isExportDeclaration(s)&&s.moduleSpecifier&&s.exportClause&&ts.isNamedExports(s.exportClause)){
        for(const e of s.exportClause.elements)if(e.name.text===name)hits.push({forward:edge(path,s.moduleSpecifier.text),name:(e.propertyName??e.name).text});
      }
    }
    need(hits.length===1);const v=hits[0];return v.forward?resolve(v.forward,v.name,deps,seen):v;
  }
  return (file,decl,index)=>{
    const deps=new Set(),imports=new Map();
    for(const s of file.statements.filter(ts.isImportDeclaration)){
      const c=s.importClause;need(!s.attributes&&c?.isTypeOnly&&!c.name&&c.namedBindings&&ts.isNamedImports(c.namedBindings));
      for(const e of c.namedBindings.elements){need(!imports.has(e.name.text));imports.set(e.name.text,{spec:s.moduleSpecifier.text,name:(e.propertyName??e.name).text});}
    }
    function target(name){const i=need(imports.get(name));return resolve(edge(file.fileName,i.spec),i.name,deps);}
    const indexType=need(ref(index.type)),json=target(indexType);need(recursiveJson(json.decl));
    function describe(t){
      if(t?.kind===K.StringKeyword)return {kind:'text'};
      if(container(t,indexType))return {kind:'container'};
      let readonly=false;
      if(t&&ts.isTypeReferenceNode(t)&&id(t.typeName)&&t.typeName.text==='Readonly'&&!imports.has('Readonly')&&t.typeArguments?.length===1){
        readonly=true;t=t.typeArguments[0];
      }
      const name=need(ref(t)),origin=target(name),registry=need(owners.get(origin.path));
      need(ts.isInterfaceDeclaration(origin.decl)&&registry.gitBlob===rows.get(origin.path).sourceBlob);
      const rec=need(registry.types.find(v=>v.publicDeclaration&&v.name===origin.name&&v.shape==='record'));
      need(rec.rust==='crate::public_types::'+registry.module+'::T_'+rec.name&&rec.fields?.length);
      need(rec.fields.every(f=>/^f_\w+$/.test(f.id)&&typeof f.rust==='string'));
      return {kind:'record',readonly,name:origin.name,rust:rec.rust,fields:rec.fields.map(f=>({id:f.id,name:f.name,readonly:f.readonly,...(f.domain?{domain:f.domain}:{}),rust:f.rust.replaceAll('super::','crate::public_types::')}))};
    }
    return {describe,inputs:()=>[...deps].sort(),indexType};
  };
}
