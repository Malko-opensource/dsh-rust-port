import {createHash} from 'node:crypto';
import {realpathSync,readFileSync} from 'node:fs';
import {join,relative,resolve,sep} from 'node:path';

const hash=text=>createHash('sha256').update(text).digest('hex');
const portable=file=>file.split(sep).join('/');
// Source maps describe the emit location but do not change a declaration.
export const emittedDeclarationText=text=>text.replace(/\r\n/g,'\n').replace(/^\/\/# sourceMappingURL=[^\n]+\n?$/m,'');
function ambient(ts,file){
  return !ts.isExternalModule(file)||file.statements.some(s=>ts.isNamespaceExportDeclaration(s)||
    ts.isModuleDeclaration(s)&&(ts.isStringLiteral(s.name)||Boolean(s.flags&ts.NodeFlags.GlobalAugmentation)));
}

// Original and installed pnpm/npm topologies may differ. For ambient identities
// compare the package, version, declaration subpath and the exact source bytes.
function packageId(file,workspace){
  const name=portable(realpathSync(file)),root=portable(workspace);
  if(!name.startsWith(root+'/'))return;
  const index=name.lastIndexOf('/node_modules/');
  if(index===-1)return;
  const path=name.slice(index+14).split('/');
  const count=path[0].startsWith('@')?2:1;
  const owner=path.slice(0,count).join('/'),base=name.slice(0,index+14)+owner;
  let pkg;
  try{pkg=JSON.parse(readFileSync(join(base,'package.json'),'utf8'));}catch(e){if(e.code==='ENOENT')return;throw e;}
  // Different peer installations can declare nominally distinct symbols even
  // with the same package version and declaration text.
  if(pkg.name!==owner||!pkg.version||Object.keys(pkg.peerDependencies??{}).length)return;
  return [pkg.name,pkg.version,path.slice(count).join('/')];
}

function importedFile(program,file,literal){
  const r=program.getResolvedModuleFromModuleSpecifier(literal,file)?.resolvedModule;
  return r&&program.getSourceFile(r.resolvedFileName);
}
function imports(file){
  // SourceFile.imports includes compiler-created JSX and helper imports.
  return file.imports??[];
}
// All edges here are actual reads of the compiler's loaded SourceFiles. An edge
// outside the package universe or an unavailable type reference remains opaque.
function environment(ts,program,workspace){
  workspace=realpathSync(workspace);
  const nodes=new Map(),shapes=new Map(),names=new Map();
  function identity(file){
    if(!names.has(file)){
      const pkg=packageId(file.fileName,workspace);
      names.set(file,pkg&&[...pkg,hash(file.text)]);
    }
    return names.get(file);
  }
  function node(file){
    if(nodes.has(file))return nodes.get(file);
    const id=identity(file),deps=new Set();
    let valid=!!id&&file.isDeclarationFile&&!file.hasNoDefaultLib&&!file.libReferenceDirectives.length;
    for(const literal of imports(file)){
      const dep=importedFile(program,file,literal);
      if(dep)deps.add(dep);
      else if(literal.pos<0||!ts.isImportDeclaration(literal.parent)||literal.parent.importClause)valid=false;
    }
    for(const ref of file.referencedFiles){
      const target=program.getSourceFile(ts.resolveTripleslashReference(ref.fileName,file.fileName));
      if(target)deps.add(target);else valid=false;
    }
    for(const ref of file.typeReferenceDirectives){
      const resolution=program.getResolvedTypeReferenceDirectiveFromTypeReferenceDirective(ref,file)?.resolvedTypeReferenceDirective;
      const target=resolution&&program.getSourceFile(resolution.resolvedFileName);
      if(target)deps.add(target);else valid=false;
    }
    for(const literal of file.moduleAugmentations??[]){
      if(!ts.isStringLiteralLike(literal))continue;
      const target=importedFile(program,file,literal);
      if(target)deps.add(target);else valid=false;
    }
    const value={id,deps,valid,ambient:ambient(ts,file)};nodes.set(file,value);return value;
  }
  function shape(file){
    if(!shapes.has(file)){
      const pending=new Set([file]),effects=new Set(),graph=[],identities=new Set();
      let valid=true;
      for(const f of pending){
        const value=node(f);
        const key=JSON.stringify(value.id);
        if(!value.valid||identities.has(key)){valid=false;break;}
        identities.add(key);
        const deps=[];
        for(const child of value.deps){
          const id=identity(child);
          if(!id){valid=false;break;}
          deps.push(JSON.stringify(id));pending.add(child);
        }
        if(!valid)break;
        graph.push([key,deps.sort()]);
        if(value.ambient)effects.add(key);
      }
      // A matching root file alone cannot prove dependencies (incl. private
      // symbols of another package) resolve to the same installed versions.
      const digest=valid&&hash(JSON.stringify(graph.sort((a,b)=>a[0]<b[0]?-1:a[0]>b[0]?1:0)));
      shapes.set(file,valid?{target:identity(file),graph:digest,effects:[...effects].sort()}:undefined);
    }
    return shapes.get(file);
  }
  return shape;
}

export function originalExternalTypeScopes(ts,program,workspace){
  workspace=realpathSync(workspace);
  const shape=environment(ts,program,workspace);
  const options=program.getCompilerOptions();
  const cache=ts.createModuleResolutionCache(workspace,n=>ts.sys.useCaseSensitiveFileNames?n:n.toLowerCase(),options);
  function loadedExternal(spec,containing){
    const r=ts.resolveModuleName(spec,containing,options,ts.sys,cache,undefined,ts.ModuleKind.ESNext).resolvedModule;
    const file=r?.isExternalLibraryImport&&program.getSourceFile(r.resolvedFileName);
    return file?.isDeclarationFile&&portable(realpathSync(file.fileName)).includes('/node_modules/')?file:undefined;
  }
  return (source,declaration,emittedPath)=>{
    const emitted=ts.createSourceFile('public.d.ts',declaration,ts.ScriptTarget.Latest,true),wanted=new Set(),rows=new Map(),inferred=new Set(),ambiguous=new Set();
    function visit(n){
      const lit=ts.isImportTypeNode(n)?n.argument?.literal:n.moduleSpecifier;
      if(lit&&ts.isStringLiteralLike(lit))wanted.add(lit.text);
      if(ts.isImportTypeNode(n)&&lit&&ts.isStringLiteralLike(lit)&&!n.attributes)inferred.add(lit.text);
      if(lit&&ts.isStringLiteralLike(lit)&&n.attributes)ambiguous.add(lit.text);
      ts.forEachChild(n,visit);
    }
    visit(emitted);
    for(const literal of imports(source)){
      const st=literal.parent;
      const emptyType=st&&ts.isImportDeclaration(st)&&st.importClause?.isTypeOnly&&!st.importClause.name&&
        st.importClause.namedBindings&&ts.isNamedImports(st.importClause.namedBindings)&&!st.importClause.namedBindings.elements.length;
      if(!wanted.has(literal.text)&&!emptyType)continue;
      const file=importedFile(program,source,literal);
      let entry;
      if(file){
        const external=portable(resolve(file.fileName)).includes('/node_modules/');
        if(external)entry=shape(file);
        else{
          const source=program.getRedirectFromOutput?.(file.path)?.source??file.fileName;
          const path=portable(relative(workspace,source));
          if(/^(packages|apps|vendor)\//.test(path)&&!path.split('/').includes('..')){
            entry={internal:path};
            if(file.isDeclarationFile&&path.endsWith('.d.ts'))entry.declarationHash=hash(emittedDeclarationText(file.text));
          }
        }
      }
      // An unresolved CSS/asset side-effect import adds no file to this
      // declaration program. An unresolved named/namespace import is opaque.
      if(!file&&literal.pos>=0&&ts.isImportDeclaration(literal.parent)&&!literal.parent.importClause)
        entry={target:null,effects:[]};
      if(rows.has(literal.text)&&JSON.stringify(rows.get(literal.text))!==JSON.stringify(entry))entry=undefined;
      rows.set(literal.text,entry);
    }
    // JSX and inferred return types can introduce import("pkg").T solely in
    // the declaration emit. Accept the compiler-loaded external file only if
    // both the original source and its actual output directory resolve to it.
    if(emittedPath&&options.moduleResolution===ts.ModuleResolutionKind.Bundler&&options.module===ts.ModuleKind.ESNext){
      for(const spec of inferred){
        if(rows.has(spec)||ambiguous.has(spec)||!/^(@[\w.-]+\/)?[\w.-]+(?:\/[\w.-]+)*$/.test(spec)||spec.startsWith('.'))continue;
        const file=loadedExternal(spec,source.fileName);
        if(file&&file===loadedExternal(spec,emittedPath))rows.set(spec,shape(file));
      }
    }
    return Object.fromEntries([...rows].filter(([,v])=>v).sort(([a],[b])=>a<b?-1:a>b?1:0));
  };
}

// A triple-slash type reference can load ambient declarations without adding a
// runtime dependency or exposing imported React values. Emit one only when
// the *actual* installed directive entry and its full resolved graph match.
export function installedNamedTypeScopes(ts,root,host,options){
  const cache=new Map(),resolutions=new Map();
  return (specifier,proof,owner)=>{
    if(!proof?.target||!proof.effects?.length||!/^(@[\w.-]+\/)?[\w.-]+$/.test(specifier))return;
    const parent=resolve(root,owner),lookup=JSON.stringify([parent,specifier]);
    if(!resolutions.has(lookup))resolutions.set(lookup,ts.resolveTypeReferenceDirective(specifier,parent,options,host).resolvedTypeReferenceDirective);
    const resolution=resolutions.get(lookup);
    if(!resolution)return;
    const path=resolution.resolvedFileName,key=JSON.stringify([path,proof.graph]);
    if(!cache.has(key)){
      const program=ts.createProgram([path],options,host),source=program.getSourceFile(path);
      const shape=source&&environment(ts,program,root)(source);
      cache.set(key,!!shape&&shape.graph===proof.graph&&JSON.stringify(shape.target)===JSON.stringify(proof.target)&&
        JSON.stringify(shape.effects)===JSON.stringify(proof.effects));
    }
    return cache.get(key)?specifier:undefined;
  };
}


export function installedDeclarationModule(ts,root,host,options,dependencies){
  const cache=new Map(),moduleCache=ts.createModuleResolutionCache(root,f=>ts.sys.useCaseSensitiveFileNames?f:f.toLowerCase(),options);
  return (specifier,proof,owner)=>{
    if(!proof?.graph||!proof.target||dependencies[proof.target[0]]!==proof.target[1])return;
    // Resolve from the consumer's actual output. @types/x may own the
    // declaration of "x"; a development-only renderer cannot be a provider.
    const parent=resolve(root,owner),mod=ts.resolveModuleName(specifier,parent,options,host,moduleCache,undefined,ts.ModuleKind.ESNext).resolvedModule;
    if(!mod?.isExternalLibraryImport||!/[.]d[.][cm]?ts$/.test(mod.resolvedFileName))return;
    const key=mod.resolvedFileName;
    if(!cache.has(key)){
      const program=ts.createProgram([key],options,host),file=program.getSourceFile(key);
      cache.set(key,file&&environment(ts,program,root)(file));
    }
    const value=cache.get(key);
    if(value?.graph===proof.graph&&JSON.stringify(value.target)===JSON.stringify(proof.target)&&
        JSON.stringify(value.effects)===JSON.stringify(proof.effects))return {specifier,graph:value.graph,target:value.target};
  };
}
