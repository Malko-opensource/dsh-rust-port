import ts from 'typescript';
import {posix} from 'node:path';

const parse=(path,bytes)=>ts.createSourceFile(path,bytes.toString(),ts.ScriptTarget.Latest,true);
const isPublic=node=>node.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword);

// Extend a deliberately partial named-export facade with exports whose entire
// original module, including initialization and its declarations, was converted.
// Resolve public aliases from the pinned barrel. The projected file basename
// never determines the name presented to a caller.
export function projectedBarrelExports({path,target,original,current,rows,resolvePath,output}){
  const source=parse(path,original),code=current.toString(),barrel=parse(target,code);
  const unchanged={code,exports:[]};
  if(source.parseDiagnostics.length||barrel.parseDiagnostics.length)return unchanged;
  const emitted=new Map(),anchors=new Map(),additions=new Map(),exports=[];
  for(const st of barrel.statements){
    if(!ts.isExportDeclaration(st)||!st.exportClause||!ts.isNamedExports(st.exportClause))return unchanged;
    for(const e of st.exportClause.elements){
      if(emitted.has(e.name.text))return unchanged;
      emitted.set(e.name.text,st.getStart(barrel));
    }
  }
  const owners=new Map(rows.filter(r=>r.whole).map(r=>[r.path,r]));
  const seen=new Set();
  for(const [position,st] of source.statements.entries()){
    if(!ts.isExportDeclaration(st)||!st.moduleSpecifier||!ts.isStringLiteral(st.moduleSpecifier)||st.attributes||
        !st.exportClause||!ts.isNamedExports(st.exportClause))continue;
    for(const e of st.exportClause.elements){
      if(seen.has(e.name.text))return unchanged;
      seen.add(e.name.text);
      if(emitted.has(e.name.text))anchors.set(position,emitted.get(e.name.text));
    }
    const owner=resolvePath(path,st.moduleSpecifier.text),row=owners.get(owner);
    if(!row)continue;
    const facade=row.targets.find(t=>t.endsWith('/index.js'));
    const declarations=facade?.replace(/\.js$/,'.d.ts');
    if(!facade||!output.get(facade)||!output.get(declarations))continue;
    const entry=parse(facade,output.get(facade)),types=parse(declarations,output.get(declarations));
    if(entry.parseDiagnostics.length||types.parseDiagnostics.length)continue;
    const live=new Set(entry.statements.flatMap(s=>ts.isExportDeclaration(s)&&!s.isTypeOnly&&s.exportClause&&
      ts.isNamedExports(s.exportClause)?s.exportClause.elements.filter(e=>!e.isTypeOnly).map(e=>e.name.text):[]));
    const declared=new Set(types.statements.flatMap(s=>{
      if(!isPublic(s))return [];
      if(ts.isFunctionDeclaration(s)&&s.name)return [s.name.text];
      return ts.isVariableStatement(s)?s.declarationList.declarations.filter(d=>ts.isIdentifier(d.name)).map(d=>d.name.text):[];
    }));
    const typeNames=new Set(types.statements.filter(s=>isPublic(s)&&(ts.isInterfaceDeclaration(s)||ts.isTypeAliasDeclaration(s)))
      .map(s=>s.name.text));
    const parts=[];
    for(const e of st.exportClause.elements){
      const local=e.propertyName??e.name;
      if(!ts.isIdentifier(local)||!ts.isIdentifier(e.name)||emitted.has(e.name.text))continue;
      const typeOnly=st.isTypeOnly||e.isTypeOnly;
      if(typeOnly?!typeNames.has(local.text):!live.has(local.text)||!declared.has(local.text))continue;
      parts.push((typeOnly&&!st.isTypeOnly?'type ':'')+local.text+(local.text===e.name.text?'':' as '+e.name.text));
      exports.push({owner,facade,local:local.text,name:e.name.text,...(typeOnly&&{typeOnly:true})});
    }
    if(parts.length){
      const rel=posix.relative(posix.dirname(target),facade);
      additions.set(position,(st.isTypeOnly?'export type { ':'export { ')+parts.join(', ')+' } from '+JSON.stringify(rel.startsWith('.')?rel:'./'+rel)+';\n');
    }
  }
  // Keep existing facade declarations intact and place each new export at its
  // next known source-order neighbour, including when that neighbour is a type.
  const insertions=new Map();
  for(const [position,line] of additions){
    const at=[...anchors].find(([index])=>index>position)?.[1]??code.length;
    insertions.set(at,(insertions.get(at)??'')+line);
  }
  let result=code;
  for(const [at,lines] of [...insertions].sort(([a],[b])=>b-a)){
    const newline=at>0&&code[at-1]!=='\n'?'\n':'';
    result=result.slice(0,at)+newline+lines+result.slice(at);
  }
  return {code:result,exports};
}
