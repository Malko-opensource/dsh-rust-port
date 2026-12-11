import ts from 'typescript';
import {createHash} from 'node:crypto';
import {posix,resolve as absolute} from 'node:path';
import {browserCompilerEnvironment} from './browser-compiler-environment.mjs';
import {moduleSpecifier,linkClientSource} from './client-modules.mjs';
import {browserModeTypes} from './browser-libraries.mjs';

const absolutePath=(root,path)=>absolute(root,path).replaceAll('\\','/');
const digest=bytes=>createHash('sha256').update(bytes).digest('hex');

// Infer an original module with the exact public dependencies that the renderer
// already ships. Keep augmenting sources isolated from unrelated roots.
export function inferWithPublishedTypes({root,sources,paths,resolve,anchors,generated,libraries}) {
  const prefix=absolutePath(root,'upstream/.browser-inference')+'/';
  const published=absolutePath(root,'app/src')+'/';
  const result=new Map(),groups=new Map();
  const options={noEmit:false,emitDeclarationOnly:true,declaration:true,removeComments:true,
    exactOptionalPropertyTypes:true,noUncheckedIndexedAccess:true};
  const {host,options:config}=browserCompilerEnvironment(root,generated,new Map(),options);
  for (const path of paths) {
    const raw=sources.get(path);
    if (!raw || !path.endsWith('.ts') || path.endsWith('.d.ts')) continue;
    const tree=ts.createSourceFile(prefix+path,raw.toString(),config.target,true);
    if (!ts.isExternalModule(tree)||tree.parseDiagnostics.length||tree.hasNoDefaultLib||tree.referencedFiles.length||
        tree.typeReferenceDirectives.length||tree.libReferenceDirectives.length||/@ts-(?:ignore|nocheck|expect-error)\b/.test(tree.text)) continue;
    const edges=new Map();
    let valid=true,augmentation=false;
    function inspect(n) {
      if (!valid) return;
      if (ts.isImportEqualsDeclaration(n) || ts.isNamespaceExportDeclaration(n)) {valid=false;return;}
      const augment=ts.isModuleDeclaration(n);
      if (augment && (!ts.isStringLiteral(n.name)||n.parent!==tree||!ts.isModuleBlock(n.body)||
          !n.body.statements.every(ts.isInterfaceDeclaration))) {valid=false;return;}
      const literal=augment?n.name:moduleSpecifier(n);
      if (augment) augmentation=true;
      if (literal) {
        if (!ts.isStringLiteralLike(literal)) {valid=false;return;}
        const specifier=literal.text;
        if (!edges.has(specifier)) {
          const origin=resolve(specifier,path),target=anchors.get(origin);
          if (origin && target && generated.has(target) && /\.ts$/.test(target))
            edges.set(specifier,{specifier,origin,target});
          else if (!origin && !augment && libraries?.pin(specifier,path) && libraries.declared(specifier,config))
            edges.set(specifier,{specifier,external:libraries.pin(specifier,path)});
          else {valid=false;return;}
        }
      }
      ts.forEachChild(n,inspect);
    }
    inspect(tree);
    if (!valid) continue;
    const scope=JSON.stringify([augmentation?path:null,[...new Set([...edges.values()].map(e=>e.target??e.specifier))].sort()]);
    if (!groups.has(scope)) groups.set(scope,new Map());
    groups.get(scope).set(tree.fileName,{tree,path,edges});
  }
  // CompilerHost source files include lib.dom and package declarations.
  // Reuse their parse trees across disjoint roots, keeping module resolution
  // and diagnostics in a separate Program for each augmentation scope.
  const standard=host.getSourceFile.bind(host),parsed=new Map(),mode=absolutePath(root,browserModeTypes);
  for (const nodes of groups.values()) {
    host.getSourceFile=(file,...args)=>{
      if (nodes.has(file)) return nodes.get(file).tree;
      if (!parsed.has(file)) parsed.set(file,standard(file,...args));
      return parsed.get(file);
    };
    host.resolveModuleNames=(names,from)=>names.map(name=>{
      if (!nodes.has(from)) return ts.resolveModuleName(name,from,config,host).resolvedModule;
      const edge=nodes.get(from).edges.get(name);
      if (edge?.target) return {resolvedFileName:absolutePath(root,edge.target),
        extension:edge.target.endsWith('.d.ts')?ts.Extension.Dts:ts.Extension.Ts};
      return edge?.external && libraries.declared(name,config);
    });
    const program=ts.createProgram([mode,...nodes.keys()],config,host);
    const errors=ts.getPreEmitDiagnostics(program).filter(d=>d.category===ts.DiagnosticCategory.Error);
    if (errors.some(d=>!d.file||!nodes.has(d.file.fileName))) continue;
    const invalid=new Set(errors.map(d=>d.file.fileName));
    const files=new Map();
    for (const file of program.getSourceFiles()) {
      if (!file.fileName.startsWith(published)) continue;
      const target='app/src/'+file.fileName.slice(published.length);
      if (!generated.has(target)) throw Error('Missing current public type input '+target);
      files.set(target,digest(generated.get(target)));
    }
    for (const [file,{tree,path,edges}] of nodes) {
      if (invalid.has(file)) continue;
      let declaration;
      const emit=program.emit(tree,(name,output)=>{if(name.endsWith('.d.ts')) declaration=output;},undefined,true);
      if (emit.emitSkipped || emit.diagnostics.length || !declaration) continue;
      // Declaration emit may synthesize import("...") relative to the virtual
      // source file for a named return type. Publish only reproducible paths.
      let portable=true;
      const links=Object.create(null),surface=ts.createSourceFile(file+'.d.ts',declaration,config.target,true);
      function checkSpecifier(node) {
        const literal=moduleSpecifier(node);
        if(literal && ts.isStringLiteralLike(literal) && !edges.has(literal.text)){
          const spec=literal.text;
          const stem=posix.resolve(posix.dirname(file),spec).replace(/(?:\.d)?\.[cm]?[jt]s$/,'');
          const matches=[...edges.values()].filter(e=>e.target && absolutePath(root,e.target).replace(/(?:\.d)?\.[cm]?[jt]s$/,'')===stem);
          if(!spec.startsWith('.')||matches.length!==1)portable=false;
          else links[spec]=matches[0].specifier;
        }
        ts.forEachChild(node,checkSpecifier);
      }
      checkSpecifier(surface);
      if(portable)result.set(path,{declaration:linkClientSource(path,declaration,links),imports:[...edges.values()],files});
    }
  }
  return result;
}

export function publishedTypeBytes(root,inputs,read) {
  const files=new Map();
  for (const [target,hash] of inputs) {
    if (!target.startsWith('app/src/') || posix.normalize(target)!==target || !target.endsWith('.ts')) throw Error('Invalid published type path '+target);
    const bytes=read(absolutePath(root,target));
    if (digest(bytes)!==hash) throw Error('Published type input changed: '+target);
    files.set(target,bytes);
  }
  return files;
}
