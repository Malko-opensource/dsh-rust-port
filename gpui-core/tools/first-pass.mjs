import ts from 'typescript';
import {createHash,randomUUID} from 'node:crypto';
import {existsSync,mkdirSync,mkdtempSync,readFileSync,renameSync,rmSync,writeFileSync} from 'node:fs';
import {dirname,join} from 'node:path';
import {builtinModules} from 'node:module';
import {clientValueSource,stableBrowserSyntax,browserRuntimeIdentifierAllowed} from './client-values.mjs';
import {scalarFunctions} from './scalar-functions.mjs';
import {nativePropertyReaders} from './native-property-readers.mjs';
import {primitiveTemplateSites} from './primitive-templates.mjs';
import {declarationReference} from './reference-declaration-values.mjs';
import {partialScalarDeclarations} from './language.mjs';
import {tsxProjections} from './tsx-projections.mjs';

const builtins=new Set(builtinModules);
const digest=bytes=>createHash('sha256').update(bytes).digest('hex');
const targetCode=path=>/\.(rs|svelte)$/.test(path);
const uiFrameworks=/^(?:node:|electron(?:\/|$)|react(?:-dom)?(?:\/|$))/;

// At this stage module specifiers still identify their original owners. Runtime
// resolution and linking are handled by the normal full-product pass.
function browserBody(path,text){
  const source=ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true);
  if(!stableBrowserSyntax(source,text))return;
  const code=clientValueSource(text),file=ts.createSourceFile('body.js',code,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  const imports=new Set();
  function rejected(n){
    if(!browserRuntimeIdentifierAllowed(n)||n.kind===ts.SyntaxKind.ImportKeyword)return true;
    if(ts.isImportDeclaration(n)||ts.isExportDeclaration(n)&&n.moduleSpecifier){
      const specifier=n.moduleSpecifier.text;
      if(uiFrameworks.test(specifier)||builtins.has(specifier))return true;
      imports.add(specifier);
    }
    return ts.forEachChild(n,rejected);
  }
  if(file.parseDiagnostics.length||rejected(file)||!file.statements.some(s=>!ts.isImportDeclaration(s)&&
      !(ts.isExportDeclaration(s)&&!s.moduleSpecifier&&s.exportClause?.elements?.length===0)))return;
  return {code,imports:[...imports]};
}

export function firstPassModule(row,raw,initial,additional=new Map(),view){
  const text=raw.toString('utf8'),files=new Map(),base='runtime/'+row.path+'/';
  const diagnostics=[],categories=new Set(),fragments=[];
  let imports;
  const add=(target,code,kind)=>{files.set(target,code);categories.add(kind);};
  for(const [target,{kind,code}] of additional)add(target,code,kind);
  for(const target of new Set([...(row.targets??[]),row.contractTarget].filter(Boolean))){
    if(target!=='runtime/src/host_faces.rs'&&targetCode(target)&&initial.has(target))add(target,initial.get(target),target.endsWith('.rs')?'rust':'svelte');
  }
  if(row.track==='ui'&&row.path.endsWith('.tsx')){
    if(view){
      for(const [target,code] of view.files){
        if(files.has(target)&&!Buffer.from(files.get(target)).equals(Buffer.from(code)))throw Error('Conflicting source view '+target);
        files.set(target,code);
      }
      for(const kind of view.categories)categories.add(kind);
      diagnostics.push(...view.diagnostics);
    }else if(!files.size){
      const result=tsxProjections(row.path,raw);
      if(result.components.length){
        for(const [target,code] of result.output)add(target,code,'svelte');
      }
      diagnostics.push(...result.diagnostics);
    }
  }else if(row.track==='ui'){
    const result=browserBody(row.path,text);
    if(result){
      add('app/src/ported/'+row.path.replace(/\.ts$/,'.js'),result.code,'browser-js');
      imports=result.imports;
    }
  }else{
    const initialNativeArtifacts=files.size;
    const readers=nativePropertyReaders(row.path,text);
    if(readers){
      add(readers.target,readers.rust,'rust');
      fragments.push({kind:'source-property-reads',target:readers.target,sites:readers.readers});
    }
    const functions=scalarFunctions(row.path,text);
    if(!initialNativeArtifacts && !functions?.whole && row.path.endsWith('.ts') && !row.path.endsWith('.d.ts')){
      const templates=primitiveTemplateSites(row.path,raw,{ownedFunctions:functions?.functions.map(f=>f.name)});
      if(templates){
        const target=base+'primitive_templates.rs';
        add(target,templates.code,'rust');
        fragments.push({kind:'primitive-template-expressions',target,sites:templates.sites});
      }
    }
    if(functions)add(base+'functions.rs',functions.code,'rust');
    const constants=partialScalarDeclarations(row.path,text,{exclude:functions?.exportedConstants.map(c=>c.name)});
    if(constants)add(base+'constants.rs',constants.code,'rust');
    if(row.path.includes('/src/')){
      const local=partialScalarDeclarations(row.path,text,{localOnly:true});
      if(local){
        const target=base+'local_constants.rs';
        add(target,local.code,'rust');
        const expected=declarationReference(row.path,text,local.bindings.map(b=>b.name),{localOnly:true});
        fragments.push({kind:'local-primitive-constants',target,bindings:local.bindings,expected});
      }
    }
  }
  if(!files.size&&!diagnostics.length)diagnostics.push(row.diagnostic??(row.targets?.includes('runtime/src/host_faces.rs')?'Module registration only':'No source-local rule emitted code'));
  return {files,categories:[...categories],imports,diagnostics,fragments};
}

export function writeFirstPass({root,revision,records,sources,initial,additional=new Map(),support=new Map(),views=new Map(),stylesheetOwners=[]}){
  const base=join(root,'first-pass');
  mkdirSync(base,{recursive:true});
  const temp=mkdtempSync(join(base,'.batch-'));
  const rows=[],hashes=new Map(),counts={rust:0,svelte:0,'browser-js':0};
  try{
    function writeArtifact(path,code){
      const hash=digest(code);
      if(hashes.has(path)){
        if(hashes.get(path)!==hash)throw Error('Conflicting first-pass output '+path);
        return;
      }
      hashes.set(path,hash);
      const dest=join(temp,path);
      mkdirSync(dirname(dest),{recursive:true});
      writeFileSync(dest,code);
    }
    for(const [target,code] of support)writeArtifact(target,code);
    for(const row of records){
      if(!sources.has(row.path)||!['ui','runtime','shell'].includes(row.track)||
          !/\.tsx?$/.test(row.path)||row.path.endsWith('.d.ts'))continue;
      const result=firstPassModule(row,sources.get(row.path),initial,additional.get(row.path),views.get(row.path));
      for(const kind of result.categories)counts[kind]++;
      for(const [path,code] of result.files)writeArtifact(path,code);
      rows.push({path:row.path,gitBlob:row.blob,track:row.track,kinds:result.categories,
        outputs:[...result.files.keys()],imports:result.imports,diagnostics:result.diagnostics,
        ...(views.get(row.path)?.renderParts?.length?{renderParts:views.get(row.path).renderParts}:{}),...(result.fragments.length?{fragments:result.fragments}:{})});
    }
    const manifest=JSON.stringify({revision,stage:'first-pass',stylesheetOwners,support:[...support.keys()],files:rows,sha256:Object.fromEntries(hashes)},null,2)+'\n';
    const id=digest(manifest),snapshot=join(base,id);
    writeFileSync(join(temp,'sources.json'),manifest);
    try{renameSync(temp,snapshot);}catch(error){
      if(!['EEXIST','ENOTEMPTY','EPERM'].includes(error.code)||!existsSync(snapshot)||readFileSync(join(snapshot,'sources.json'),'utf8')!==manifest)throw error;
      // Another identical run may have published first. Repair any externally edited output.
      for(const [path,hash] of hashes){
        const dest=join(snapshot,path);
        if(!existsSync(dest)||digest(readFileSync(dest))!==hash){
          mkdirSync(dirname(dest),{recursive:true});
          renameSync(join(temp,path),dest);
        }
      }
    }
    const emitted=rows.filter(r=>r.outputs.length).length;
    const summary={revision,tracked:records.length,typescriptInputs:rows.length,emitted,withoutOutput:rows.length-emitted,byKind:counts,
      artifacts:hashes.size,manifest:id+'/sources.json'};
    const pointer=join(base,'.index-'+randomUUID());
    try{writeFileSync(pointer,JSON.stringify(summary,null,2)+'\n');renameSync(pointer,join(base,'index.json'));}
    finally{rmSync(pointer,{force:true});}
    return summary;
  }finally{rmSync(temp,{recursive:true,force:true});}
}
