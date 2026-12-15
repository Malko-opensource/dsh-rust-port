import ts from 'typescript';
import {execFileSync} from 'node:child_process';
import {createHash,randomUUID} from 'node:crypto';
import {existsSync,mkdirSync,mkdtempSync,readFileSync,renameSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {dirname,join,posix,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {parse as yaml} from 'yaml';

const worker=fileURLToPath(new URL('./original-projects-worker.mjs',import.meta.url));
const digest=text=>createHash('sha256').update(text).digest('hex');
const gitBlob=bytes=>createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');
const bytes=path=>readFileSync(path);
const json=path=>JSON.parse(bytes(path));

// Each reference is a separate compiler project. Flattening the root would
// merge host and browser module augmentations into a different program.
export function sourceProjects(source,side) {
  if(!['client','host'].includes(side))throw Error('Unknown source compiler solution');
  const parsed=ts.parseConfigFileTextToJson('tsconfig.'+side+'.json',source.toString());
  if(parsed.error||!Array.isArray(parsed.config.references))throw Error('Invalid source project references');
  return [...new Set(parsed.config.references.map(({path})=>{
    if(!/^\.\/(?:packages|apps|vendor|native)\/[\w./-]+$/.test(path)||path.split('/').includes('..'))
      throw Error('Invalid referenced project '+path);
    return path.slice(2);
  }))];
}

export const browserProjects=source=>sourceProjects(source,'client');

export function originalProjectDeclarations({root,repo,revision,remotes,side='client'}) {
  if(!/^[0-9a-f]{40}$/.test(revision))throw Error('Invalid source project revision');
  if(!['client','host'].includes(side))throw Error('Unknown source compiler solution');
  const readOriginal=path=>execFileSync('git',['-C',repo,'show',revision+':'+path],{maxBuffer:24*1024*1024});
  const sourceLock=readOriginal('pnpm-lock.yaml'),lock=yaml(sourceLock.toString());
  const manager=JSON.parse(readOriginal('package.json')).packageManager;
  const version=lock.importers['.'].devDependencies.typescript.version;
  if(!/^pnpm@\d+\.\d+\.\d+$/.test(manager)||!/^\d+\.\d+\.\d+$/.test(version)||version!==ts.version)
    throw Error('Unsupported source project compiler or package manager');
  const inputs={revision,manager,typescript:version,lock:digest(sourceLock),
    references:gitBlob(readOriginal('tsconfig.'+side+'.json')),
    remotes:remotes.map(o=>[o.name,digest(o.dts)]).sort(([a],[b])=>a<b?-1:a>b?1:0)};
  const cache=join(root,'node_modules','.cache','original-projects');
  const key=digest(JSON.stringify([inputs,digest(bytes(worker)),digest(bytes(fileURLToPath(new URL('./named-type-scope.mjs',import.meta.url)))),digest(bytes(fileURLToPath(import.meta.url))),process.platform,process.arch]));
  const entry=join(cache,key+'.json');
  if(existsSync(entry)){
    const saved=json(entry);
    if(saved.key===key && digest(JSON.stringify(saved.result))===saved.payload)return {inputs,...saved.result};
  }
  const stage=mkdtempSync(join(tmpdir(),'dsh-projects-'));
  try{
    const archive=join(stage,'source.tar'),work=join(stage,'source');mkdirSync(work);
    execFileSync('git',['-C',repo,'archive','--format=tar','--output',archive,revision]);
    execFileSync('tar',['-xf',archive,'-C',work]);rmSync(archive);
    const roots=sourceProjects(bytes(join(work,'tsconfig.'+side+'.json')),side);
    const packages=new Set(roots.map(project=>{
      const directory=project.endsWith('.json')?posix.dirname(project):project;
      const name=json(join(work,directory,'package.json')).name;
      if(!/^@[\w-]+\/[\w-]+$/.test(name))throw Error('Unexpected browser package '+directory);
      return name;
    }));
    const args=['exec','--yes','--package='+manager,'--','pnpm',...[...packages].flatMap(n=>['--filter',n+'...']),
      'install','--frozen-lockfile','--ignore-scripts','--reporter=append-only'];
    const npmCli=process.env.npm_execpath;
    const runWithNode=npmCli && /npm-cli\.js$/i.test(npmCli);
    // npm supplies npm_execpath for normal invocation, including Windows.
    execFileSync(runWithNode?process.execPath:'npm',runWithNode?[npmCli,...args]:args,
      {cwd:work,env:{...process.env,CI:'true'},maxBuffer:24*1024*1024,timeout:15*60*1000});
    for(const owner of remotes){
      const pkg=json(join(work,owner.root,'package.json')),target=pkg.exports?.['./remote']?.types;
      if(pkg.name!==owner.name||target!=='./lib/typert.remote-client.d.ts')throw Error('Unexpected source project overlay '+owner.name);
      const path=join(work,owner.root,target);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,owner.dts);
    }
    const output=join(stage,'declarations.json'),config=join(stage,'projects.json');
    writeFileSync(config,JSON.stringify(roots));
    execFileSync(process.execPath,['--max-old-space-size=8192',worker,work,config,output,version],
      {cwd:work,maxBuffer:24*1024*1024,timeout:20*60*1000});
    const result=json(output);
    if(!result.declarations.length)throw Error('No source project emitted declarations');
    mkdirSync(cache,{recursive:true});const pending=join(cache,key+'-'+randomUUID()+'.tmp');
    try{writeFileSync(pending,JSON.stringify({key,payload:digest(JSON.stringify(result)),result}));renameSync(pending,entry);}
    finally{rmSync(pending,{force:true});}
    return {inputs,...result};
  }finally{rmSync(stage,{recursive:true,force:true});}
}

export function originalProjectProof(root,row,inputs) {
  const proof=row.originalProjectDeclaration;
  if(!proof)return;
  const path=row.path,artifact='upstream/project-declarations/'+path+'.d.ts';
  if(proof.artifact!==artifact || !/^(?:packages|apps|vendor)\//.test(path)||posix.normalize(path)!==path||
      proof.sourceBlob!==row.gitBlob || !/^[0-9a-f]{40}$/.test(proof.configBlob??'')||
      !inputs.projects.some(p=>p.path===proof.project && p.gitBlob===proof.configBlob))throw Error('Invalid source project ownership: '+path);
  const data=bytes(join(root,artifact));
  if(digest(data)!==proof.declarationHash)throw Error('Original project declaration differs: '+path);
  return data.toString();
}
