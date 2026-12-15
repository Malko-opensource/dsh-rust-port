import ts from 'typescript';
import {pinnedModule} from './remote-errors.mjs';

export const unrepresented = Symbol('outside the native public type fragment');
export const proof = v=>{if(!v)throw unrepresented;return v;};
export const plain = n=>typeof n==='string'&&/^[a-zA-Z_][a-zA-Z0-9_]*$/.test(n);
export const isPublic = d=>!!d.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword);
const K=ts.SyntaxKind;
const unique=(items)=>{const present=[...new Set(items.filter(Boolean))];if(present.length>1)throw unrepresented;return present[0];};
const typeDecl=s=>ts.isTypeAliasDeclaration(s)||ts.isInterfaceDeclaration(s);
export function publicTypeGraph(sources,packages){
  const files=new Map(),resolved=new Map(),active=new Set(),augmented=new Set();
  const key=(p,n)=>p+'\0'+n;
  function file(path){
    if(files.has(path))return files.get(path);
    const source=proof(sources.get(path)),tree=ts.createSourceFile(path,source.toString('utf8'),ts.ScriptTarget.Latest,true);
    const locals=new Set(),exports=new Set(),stars=[],runtimeStars=[];
    const spaces=()=>({type:new Map(),value:new Map(),runtime:new Map()});
    const bindings=spaces(),publics=spaces();
    function put(table,n,entry,spaces=['type','value'],live=true){
      if(!n)return;(table===bindings?locals:exports).add(n);
      for(const space of [...spaces,...(live&&spaces.includes('value')?['runtime']:[])]){const m=table[space];m.set(n,m.has(n)?unrepresented:entry);}
    }
    for(const s of tree.statements){
      if(ts.isImportDeclaration(s)){
        const c=s.importClause,l=c?.namedBindings,dest=pinnedModule(sources,packages,s.moduleSpecifier.text,path);
        if(c?.name)put(bindings,c.name.text,{dest,name:'default'},undefined,!c.isTypeOnly);
        if(l&&ts.isNamedImports(l))for(const e of l.elements)put(bindings,e.name.text,{dest,name:(e.propertyName??e.name).text},undefined,!c.isTypeOnly&&!e.isTypeOnly);
        if(l&&ts.isNamespaceImport(l))put(bindings,l.name.text,{namespace:true,dest},undefined,!c.isTypeOnly);
      }else if(ts.isExportDeclaration(s)){
        const dest=s.moduleSpecifier&&pinnedModule(sources,packages,s.moduleSpecifier.text,path);
        if(!s.exportClause){stars.push(dest);if(!s.isTypeOnly)runtimeStars.push(dest);}
        else if(ts.isNamedExports(s.exportClause))for(const e of s.exportClause.elements){
          const name=(e.propertyName??e.name).text;
          put(publics,e.name.text,s.moduleSpecifier?{dest,name}:{local:name},undefined,!s.isTypeOnly&&!e.isTypeOnly);
        }else put(publics,s.exportClause.name.text,unrepresented);
      }else{
        function decl(n,d){
          if(!n)return;
          if(ts.isBindingPattern(n)){for(const b of n.elements)if(ts.isBindingElement(b))decl(b.name,b);return;}
          if(!ts.isIdentifier(n))return;
          const entry={path,name:n.text,node:d};
          const spaces=typeDecl(d)?['type']:ts.isClassDeclaration(d)||ts.isEnumDeclaration(d)||ts.isModuleDeclaration(d)?['type','value']:['value'];
          const live=!s.modifiers?.some(m=>m.kind===K.DeclareKeyword);
          put(bindings,n.text,entry,spaces,live);
          if(isPublic(s))put(publics,s.modifiers.some(m=>m.kind===K.DefaultKeyword)?'default':n.text,{local:n.text},spaces,live);
        }
        if(ts.isVariableStatement(s))for(const d of s.declarationList.declarations)decl(d.name,d);else decl(s.name,s);
      }
    }
    // 'var' nested in a top-level block is still module scoped.
    function hoisted(n){
      if(ts.isFunctionLike(n)||ts.isClassLike(n)||ts.isModuleDeclaration(n))return;
      if(ts.isVariableDeclarationList(n)&&!(n.flags&ts.NodeFlags.BlockScoped)&&n.parent.parent!==tree){
        function add(x){if(ts.isIdentifier(x))put(bindings,x.text,unrepresented,['value']);else if(ts.isBindingPattern(x))for(const b of x.elements)if(ts.isBindingElement(b))add(b.name);}
        for(const d of n.declarations)add(d.name);
      }else ts.forEachChild(n,hoisted);
    }
    ts.forEachChild(tree,hoisted);
    const i={path,tree,locals,exports,bindings,publics,stars,runtimeStars};files.set(path,i);return i;
  }
  function at(p,name,space='type'){
    const x=file(p).bindings[space].get(name);if(x===unrepresented||x?.namespace)throw unrepresented;
    return x?.node?x:x?exported(proof(x.dest),x.name,space):undefined;
  }
  function exported(p,name,space='type'){
    proof(p);const k=space+'\0'+key(p,name);
    if(active.has(k))throw unrepresented;
    if(resolved.has(k))return resolved.get(k);
    active.add(k);
    try{
      const i=file(p);proof(!i.tree.parseDiagnostics.length);
      const x=i.publics[space].get(name);if(x===unrepresented)throw unrepresented;
      const d=x?x.local?at(p,x.local,space):exported(proof(x.dest),x.name,space):name==='default'||i.exports.has(name)?undefined:unique((space==='runtime'?i.runtimeStars:i.stars).map(s=>exported(proof(s),name,space)));
      resolved.set(k,d);return d;
    }finally{active.delete(k);}
  }
  function qualified(path,name,space='type'){
    if(ts.isIdentifier(name))return at(path,name.text,space);
    proof(ts.isQualifiedName(name)&&ts.isIdentifier(name.left));
    const ns=file(path).bindings[space].get(name.left.text);proof(ns?.namespace&&ns.dest);
    return exported(ns.dest,name.right.text,space);
  }
  for(const [path,buf]of sources){
    if(!buf.includes('module')||!/\bdeclare\s+module\s*['"]/.test(buf.toString('utf8')))continue;
    for(const s of file(path).tree.statements){
      if(!ts.isModuleDeclaration(s)||!ts.isStringLiteral(s.name)||!s.body||!ts.isModuleBlock(s.body))continue;
      const dest=pinnedModule(sources,packages,s.name.text,path);if(!dest)continue;
      for(const d of s.body.statements)if(typeDecl(d)&&d.name){
        const n=d.name.text;augmented.add(key(dest,n));
        try{const r=exported(dest,n);if(r)augmented.add(key(r.path,r.name));}catch(e){if(e!==unrepresented)throw e;}
      }
    }
  }
  function exportNames(path,seen=new Set()){
    proof(path);if(seen.has(path))return new Set();
    const i=file(path),names=new Set(i.exports.keys()),next=new Set(seen).add(path);
    proof(!i.tree.parseDiagnostics.length&&ts.isExternalModule(i.tree));
    // Export assignments, unnamed default declarations, binding patterns and
    // namespace exports also have a surface. Refuse shapes we did not index.
    for(const s of i.tree.statements){
      if(ts.isExportAssignment(s)||ts.isNamespaceExportDeclaration(s))throw unrepresented;
      if(isPublic(s)){
        if(ts.isVariableStatement(s))proof(s.declarationList.declarations.every(d=>ts.isIdentifier(d.name)));
        else proof(s.name&&ts.isIdentifier(s.name));
      }
    }
    for(const dest of i.stars)for(const n of exportNames(dest,next))if(n!=='default')names.add(n);
    return names;
  }
  function trace(p,name,local=false,space='type'){
    const paths=new Set(),visited=new Set();
    function visit(p,n,own){
      proof(p);const k=key(p,n)+'\0'+own;if(visited.has(k))return;visited.add(k);paths.add(p);
      const i=file(p),x=(own?i.bindings:i.publics)[space].get(n);proof(x!==unrepresented);
      if(x?.local)visit(p,x.local,true);else if(x?.dest)visit(x.dest,x.name,false);
      else if(!x&&!own&&n!=='default')for(const dest of space==='runtime'?i.runtimeStars:i.stars)visit(dest,n,false);
    }
    visit(p,name,local);return paths;
  }
  function traceQualified(path,name,space='type'){
    if(ts.isIdentifier(name))return trace(path,name.text,true,space);
    proof(ts.isQualifiedName(name)&&ts.isIdentifier(name.left));
    const ns=file(path).bindings[space].get(name.left.text);proof(ns?.namespace&&ns.dest);
    return trace(ns.dest,name.right.text,false,space).add(path);
  }
  const safe=d=>{proof(d?.node&&!augmented.has(key(d.path,d.name))&&!file(d.path).tree.parseDiagnostics.length);return d;};
  return {file,at,exported,qualified,safe,exportNames,trace,traceQualified};
}

// Recognize the homomorphic, recursively readonly mapping by binder identity,
// not by a package, method, mapped parameter, or type alias spelling.
export function readProtocol(graph,d){
  const s=graph.safe(d).node;
  proof(ts.isInterfaceDeclaration(s)&&s.typeParameters?.length===1&&!s.heritageClauses&&s.members.length===1);
  const [param]=s.typeParameters;proof(!param.constraint&&!param.default&&!param.modifiers);
  const [m]=s.members;
  proof(ts.isMethodSignature(m)&&!m.questionToken&&!m.modifiers&&!m.parameters.length&&!m.typeParameters&&ts.isIdentifier(m.name)&&plain(m.name.text));
  const t=m.type;
  const ref=(n,name)=>n&&ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName)&&n.typeName.text===name&&!n.typeArguments;
  proof(t&&ts.isTypeReferenceNode(t)&&ts.isIdentifier(t.typeName)&&t.typeArguments?.length===1&&ref(t.typeArguments[0],param.name.text));
  proof(t.typeName.text!==param.name.text);
  const snap=graph.safe(graph.at(d.path,t.typeName.text));
  const a=snap.node;
  proof(ts.isTypeAliasDeclaration(a)&&a.typeParameters?.length===1&&!a.typeParameters[0].constraint&&!a.typeParameters[0].default&&!a.typeParameters[0].modifiers);
  const p=a.typeParameters[0].name.text,c=a.type;
  proof(ts.isConditionalTypeNode(c)&&ref(c.checkType,p)&&c.extendsType.kind===K.ObjectKeyword&&ref(c.falseType,p));
  const map=c.trueType;proof(ts.isMappedTypeNode(map)&&map.readonlyToken?.kind===K.ReadonlyKeyword&&!map.questionToken&&!map.nameType&&!map.members?.length);
  const member=map.typeParameter,k=member.name.text;
  proof(k!==p&&!member.default&&!member.modifiers&&member.constraint&&ts.isTypeOperatorNode(member.constraint)&&member.constraint.operator===K.KeyOfKeyword&&ref(member.constraint.type,p));
  const recur=map.type;
  proof(recur&&ts.isTypeReferenceNode(recur)&&ts.isIdentifier(recur.typeName)&&recur.typeName.text===a.name.text&&a.name.text!==k&&a.name.text!==p&&recur.typeArguments?.length===1);
  const access=recur.typeArguments[0];
  proof(ts.isIndexedAccessTypeNode(access)&&ref(access.objectType,p)&&ref(access.indexType,k));
  return {method:m.name.text,owners:[d.path,snap.path]};
}


// Follow transparent generic aliases until a primitive/unique-symbol nominal
// intersection. The declaration of the symbol, not the label alone, determines
// assignability between nominal families from independent packages.
export function nominalFamily(graph,d,seen=new Set()){
  proof(!seen.has(d));const s=graph.safe(d).node;
  proof(ts.isTypeAliasDeclaration(s)&&s.typeParameters?.length===1);
  const p=s.typeParameters[0];
  proof(p.constraint?.kind===K.StringKeyword&&!p.default&&!p.modifiers);
  const ref=n=>n&&ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName)&&n.typeName.text===p.name.text&&!n.typeArguments;
  const t=s.type;
  if(ts.isTypeReferenceNode(t)&&ts.isIdentifier(t.typeName)&&t.typeName.text!==p.name.text&&t.typeArguments?.length===1&&ref(t.typeArguments[0])){
    const out=nominalFamily(graph,graph.at(d.path,t.typeName.text),new Set(seen).add(d));
    return {...out,owners:[...new Set([d.path,...graph.traceQualified(d.path,t.typeName),...out.owners])]};
  }
  proof(ts.isIntersectionTypeNode(t)&&t.types.length===2);
  const prim=t.types.find(n=>n.kind===K.StringKeyword||n.kind===K.NumberKeyword),part=t.types.find(ts.isTypeLiteralNode);
  proof(prim&&part?.members.length===1);const field=part.members[0];
  proof(ts.isPropertySignature(field)&&field.modifiers?.length===1&&field.modifiers[0].kind===K.ReadonlyKeyword&&
    !field.questionToken&&!field.initializer&&ref(field.type)&&ts.isComputedPropertyName(field.name)&&ts.isIdentifier(field.name.expression));
  const symbol=graph.safe(graph.at(d.path,field.name.expression.text,'value')),v=symbol.node;
  proof(ts.isVariableDeclaration(v)&&!v.initializer&&v.type&&ts.isTypeOperatorNode(v.type)&&v.type.operator===K.UniqueKeyword&&v.type.type.kind===K.SymbolKeyword);
  const list=v.parent;proof(ts.isVariableDeclarationList(list)&&(list.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const&&
    list.parent.modifiers?.some(m=>m.kind===K.DeclareKeyword));
  return {family:symbol.path+'\0'+symbol.name,primitive:prim.kind===K.StringKeyword?'String':'Number',owners:[...new Set([d.path,...graph.traceQualified(d.path,field.name.expression,'value'),symbol.path])]};
}
