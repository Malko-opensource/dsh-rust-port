import {createHash} from 'node:crypto';
import {execFileSync} from 'node:child_process';
import {existsSync,readFileSync,writeFileSync,mkdirSync,mkdtempSync,rmSync,renameSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {dirname,join,posix,resolve} from 'node:path';
import {parse as yaml} from 'yaml';
import ts from 'typescript';
import {browserModule} from './browser-declarations.mjs';

export const assemblyPath='packages/api/remotes/src/client/index.ts';
export const assemblyTarget='app/src/gateway/remotes/index.js';
const compilerOwner='packages/typert/generator/src/';
const stages=['analyzer','build-output-guard','emitter','model','renderer','tool-schema'];

// Extract only the source's explicit /remote imports. Order and unwind semantics
// belong to the assembly's apply() body and are carried through as authored.
export function remoteImports(source) {
  const tree=ts.createSourceFile(assemblyPath,source.toString(),ts.ScriptTarget.Latest,true);
  if(tree.parseDiagnostics.length) throw Error('Invalid Remote assembly');
  const names=[];
  for(const statement of tree.statements) {
    if(!ts.isImportDeclaration(statement) || statement.importClause?.isTypeOnly) continue;
    const spec=statement.moduleSpecifier.text;
    if(!statement.importClause?.name || statement.importClause.namedBindings || !/^@deepseek-ai\/[\w-]+\/remote$/.test(spec))
      throw Error('Unreviewed Remote assembly dependency '+spec);
    names.push(spec.slice(0,-'/remote'.length));
  }
  if(!names.length || new Set(names).size!==names.length) throw Error('Invalid Remote package roster');
  return names;
}

// Package exports identify independently installed browser contributions. The
// assembly's own imports alone determine which ones it activates on startup.
export function declaredRemoteOwners(source,manifests) {
  const mounted=remoteImports(source),extra=new Map(),found=new Set();
  for(const [path,bytes] of manifests) {
    if(!/^packages\/[^/]+\/[^/]+\/package\.json$/.test(path))continue;
    const pkg=JSON.parse(bytes),entry=pkg.exports?.['./remote'];
    if(!entry)continue;
    if(entry.types!=='./lib/typert.remote-client.d.ts'||entry.default!=='./lib/typert.remote-client.js'||
       !/^@deepseek-ai\/[\w-]+$/.test(pkg.name)||found.has(pkg.name))throw Error('Unknown Remote export declaration: '+path);
    found.add(pkg.name);
    if(!mounted.includes(pkg.name))extra.set(pkg.name,path);
  }
  if(!mounted.every(n=>found.has(n)))throw Error('Remote assembly owner missing from package manifests');
  return [...mounted,...[...extra.keys()].sort()];
}

export function ownerTarget(name) {
  if(!/^@deepseek-ai\/[\w-]+$/.test(name)) throw Error('Invalid Remote package name');
  return 'app/src/gateway/remotes/owners/'+name.split('/')[1]+'.js';
}

function fingerprint(bytes) {return 'sha512-'+createHash('sha512').update(bytes).digest('base64');}

// Only the published declaration files are required to analyze this Office provider.
// Keep the optional platform engines outside this compiler input.
async function officeTypes(stage,files,lock) {
  const name='@deepseek-ai/libreoffice-kit';
  const owner=JSON.parse(files.get('packages/document/office-kit/package.json'));
  const version=owner.dependencies[name];
  const integrity=lock.packages[name+'@'+version]?.resolution?.integrity;
  if(!/^sha512-[A-Za-z0-9+/=]+$/.test(integrity) || !/^\d+\.\d+\.\d+$/.test(version)) throw Error('Unpinned Office types');
  const cache=join(tmpdir(),'dsh-type-archives');
  mkdirSync(cache,{recursive:true});
  const file=join(cache,createHash('sha256').update(integrity).digest('hex')+'.tgz');
  if(!existsSync(file) || fingerprint(readFileSync(file))!==integrity) {
    const url='https://registry.npmjs.org/'+name+'/-/libreoffice-kit-'+version+'.tgz';
    const response=await fetch(url);
    if(!response.ok) throw Error('Could not read pinned Office types: HTTP '+response.status);
    const bytes=Buffer.from(await response.arrayBuffer());
    if(fingerprint(bytes)!==integrity) throw Error('Office declaration archive integrity mismatch');
    const temporary=mkdtempSync(join(cache,'write-'));
    try { const pending=join(temporary,'package.tgz'); writeFileSync(pending,bytes);renameSync(pending,file); }
    finally {rmSync(temporary,{recursive:true,force:true});}
  }
  const list=execFileSync('tar',['-tzf',file],{encoding:'utf8'}).split(/\r?\n/);
  for(const entry of list.filter(path=>path==='package/package.json' || /\.d\.[mc]?ts$/.test(path))) {
    if(!/^package\/[\w./-]+$/.test(entry)||entry.split('/').includes('..')) throw Error('Unexpected dependency archive path');
    const target=join(stage,'node_modules',name,entry.slice('package/'.length));
    mkdirSync(dirname(target),{recursive:true});
    writeFileSync(target,execFileSync('tar',['-xOzf',file,entry]));
  }
  return {name,version,integrity};
}

export function workspaceInput(row) {
  return row.mode.startsWith('100') && (
    /^(packages|vendor|apps)\/.+\.(?:tsx?|mts|cts|json)$/.test(row.path) ||
    /^tsconfig[^/]*\.json$/.test(row.path) || row.path==='package.json');
}

export async function remoteContributions(root,blobs,lockText) {
  const stage=mkdtempSync(join(root,'.remote-compiler-'));
  try {
    const owners=new Map();
    for(const [row,bytes] of blobs) {
      const file=resolve(stage,row.path);
      mkdirSync(dirname(file),{recursive:true});
      writeFileSync(file,bytes);
      if(row.path.endsWith('/package.json')||row.path===assemblyPath) owners.set(row.path,bytes);
    }
    const names=declaredRemoteOwners(owners.get(assemblyPath),owners);
    const lock=yaml(lockText), office=await officeTypes(stage,owners,lock);
    const direct=JSON.parse(readFileSync(join(stage,'packages/typert/generator/package.json')));
    const pinned=JSON.parse(readFileSync(join(root,'package-lock.json'))).packages;
    for(const key of Object.keys(direct.dependencies)) {
      const copy=pinned['node_modules/'+key];
      if(lock.packages[key+'@'+copy?.version]?.resolution?.integrity!==copy?.integrity || !copy?.integrity)
        throw Error('Remote compiler dependency differs: '+key);
    }
    for(const name of stages) {
      const path=join(stage,compilerOwner,name+'.ts');
      const result=ts.transpileModule(readFileSync(path,'utf8'),{fileName:path,reportDiagnostics:true,
        compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,rewriteRelativeImportExtensions:true}});
      if(result.diagnostics.length) throw Error('Cannot translate pinned compiler '+name);
      writeFileSync(path.replace(/\.ts$/,'.js'),result.outputText);
    }
    const driver=join(stage,'generate.mjs');
    writeFileSync(driver,[
      "import {WorkspaceAnalyzer} from './"+compilerOwner+"analyzer.js';",
      "import {FaceModelEmitter} from './"+compilerOwner+"emitter.js';",
      "import {writeFileSync} from 'node:fs';",
      'const names='+JSON.stringify(names)+';',
      "const model=new WorkspaceAnalyzer({root:process.cwd(),packages:names,faces:['host'],checkDiagnostics:false,rejectBuildOutputs:true}).analyze();",
      "const face=model.faces.find(face=>face.face==='host');",
      'const emitter=new FaceModelEmitter(face);',
      'const owners=names.map(name=>{const pkg=face.packages.find(p=>p.name===name);const artifact=emitter.emit(name).remote;',
      "if(!pkg || !artifact)throw Error('Missing Remote contribution '+name);",
      'return {name,root:pkg.root,js:artifact.js,dts:artifact.dts,methods:pkg.invocations.map(m=>({endpoint:m.namespace+"/"+m.method,service:m.service,implementation:m.implementation??m.method,mode:m.mode??"unary",location:m.location,invocation:m.invocation.kind}))};});',
      "writeFileSync('owners.json',JSON.stringify(owners));",
    ].join('\n'));
    execFileSync(process.execPath,['--max-old-space-size=6144',driver],{cwd:stage,stdio:['ignore','pipe','pipe'],maxBuffer:8*1024*1024});
    const emitted=JSON.parse(readFileSync(join(stage,'owners.json')));
    for(const owner of emitted) {
      const manifest=JSON.parse(owners.get(owner.root+'/package.json'));
      if(manifest.name!==owner.name || !manifest.exports?.['./remote']) throw Error('Missing Remote export: '+owner.name);
    }
    const out=linkRemoteContributions(owners.get(assemblyPath),emitted,pinned,lockText,names);
    return {emitted,out,office};
  } finally { rmSync(stage,{recursive:true,force:true}); }
}


// Replay the reviewed import relocation without running the generated sources.
export function linkRemoteContributions(source, owners, pinned, lockText, declared=remoteImports(source)) {
  const names=remoteImports(source);
  if(declared.length!==owners.length || new Set(declared).size!==declared.length || !names.every((name,i)=>declared[i]===name) || owners.some((owner,index)=>owner.name!==declared[index]))
    throw Error('Remote artifacts differ from assembly imports');
  const out=new Map(), specs={};
  for(const owner of owners) {
    const target=ownerTarget(owner.name);
    if(names.includes(owner.name))specs[owner.name+'/remote']='./owners/'+posix.basename(target);
    const tree=ts.createSourceFile(target,owner.js,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
    const edges=tree.statements.filter(node=>node.moduleSpecifier).map(node=>node.moduleSpecifier.text);
    const reviewed={zod:'zod','@deepseek-ai/dsh-typert-protocol/remote-info':'../../protocol/remote-info.js'};
    if(edges.some(edge=>!Object.hasOwn(reviewed,edge))) throw Error('Unexpected generated dependency in '+owner.name);
    out.set(target,browserModule(tree,{target,imports:Object.fromEntries(edges.map(edge=>[edge,reviewed[edge]]))},pinned,lockText));
  }
  const tree=ts.createSourceFile(assemblyPath,source.toString(),ts.ScriptTarget.Latest,true);
  out.set(assemblyTarget,browserModule(tree,{target:assemblyTarget,imports:specs}));
  return out;
}
