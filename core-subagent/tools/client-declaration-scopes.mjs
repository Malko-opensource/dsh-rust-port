import ts from 'typescript';

// Files that add declarations to another module or the shared global scope
// affect every root in a TypeScript Program. Ordinary external module exports
// only affect their importers. Group entries by the compiler's own inclusion
// graph so independent published APIs can be checked in one program.
export function declarationScopeGroups(program,entries,commonRoots=[]) {
  const reasons=program.getFileIncludeReasons?.(), kinds=ts.FileIncludeKind;
  if(!reasons||!kinds)return;
  const files=new Map(program.getSourceFiles().map(file=>[file.path,file]));
  const edges=new Map(),shared=new Set(),ambient=new Set();
  for(const [path,file] of files){
    // A package redirect can change the winning declaration of a peer when a
    // root is removed. Use the separate owner checks in that case.
    if(file.redirectInfo||file.resolvedPath!==file.path||!file.isDeclarationFile&&!ts.isExternalModule(file))return;
    if(!ts.isExternalModule(file)||file.moduleAugmentations?.length||
        file.statements.some(s=>ts.isNamespaceExportDeclaration(s)||ts.isModuleDeclaration(s)&&
          (ts.isStringLiteral(s.name)||s.flags&ts.NodeFlags.GlobalAugmentation)))ambient.add(path);
  }
  for(const [path,uses] of reasons){
    if(!files.has(path))return;
    for(const use of uses){
      if(use.kind===kinds.RootFile)continue;
      if(use.kind===kinds.LibFile||use.kind===kinds.AutomaticTypeDirectiveFile){shared.add(path);continue;}
      if(![kinds.Import,kinds.ReferenceFile,kinds.TypeReferenceDirective,kinds.LibReferenceDirective].includes(use.kind)||!files.has(use.file))return;
      if(!edges.has(use.file))edges.set(use.file,new Set());
      edges.get(use.file).add(path);
    }
  }
  for(const name of commonRoots){
    const f=program.getSourceFile(name);
    if(!f)return;
    shared.add(f.path);
  }
  function closure(roots){
    const reached=new Set(roots);
    for(const path of reached)for(const dep of edges.get(path)??[])reached.add(dep);
    return reached;
  }
  const base=closure(shared),groups=new Map();
  for(const entry of entries){
    const f=program.getSourceFile(entry.fileName);
    if(!f)return;
    const effects=[...closure([f.path])].filter(p=>ambient.has(p)&&!base.has(p)).sort();
    const key=JSON.stringify(effects);
    if(!groups.has(key))groups.set(key,[]);
    groups.get(key).push(entry);
  }
  return groups;
}
