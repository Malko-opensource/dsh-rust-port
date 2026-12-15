import {emittedDeclarationText,originalExternalTypeScopes} from './named-type-scope.mjs';
import {createRequire} from 'node:module';
import {createHash} from 'node:crypto';
import {existsSync,readFileSync,realpathSync,rmSync,writeFileSync} from 'node:fs';
import {dirname,join,relative,resolve,sep} from 'node:path';

const [stage,settings,output,version]=process.argv.slice(2);
// pnpm resolves package links to real paths. Project references must use the
// same spelling to preserve nominal types and module augmentation identity.
const workspace=realpathSync(stage);
const ts=createRequire(join(workspace,'package.json'))('typescript');
if(ts.version!==version)throw Error('Original project compiler version differs');
const gitBlob=data=>createHash('sha1').update('blob '+data.length+'\0').update(data).digest('hex');
const sourcePath=file=>relative(workspace,file).split(sep).join('/');
const byPath=new Map(),conflicts=new Set(),projects=new Map(),failed=new Map(),repairs=new Map(),buildInfo=new Map();
const diagnostics=[];

const roots=JSON.parse(readFileSync(settings)).map(p=>resolve(workspace,p));

// A package may depend on another workspace's published declaration subpath
// without a tsconfig reference. Select only the config whose real output for
// a tracked source matches that exact export; ordinary external packages and
// generated assets have no implicit substitute.
function missingProvider(diagnostic){
  if(diagnostic.code!==2307||!diagnostic.file)return;
  const name=/Cannot find module '([^']+)'/.exec(ts.flattenDiagnosticMessageText(diagnostic.messageText,' '))?.[1];
  if(!name||!/^@[\w.-]+\/[\w.-]+(?:\/[\w./-]+)?$/.test(name)||name.split('/').includes('..'))return;
  const pkg=name.split('/').slice(0,2).join('/'),sub=name===pkg?'.':'.'+name.slice(pkg.length);
  for(let dir=dirname(diagnostic.file.fileName);;dir=dirname(dir)){
    const file=join(dir,'node_modules',pkg,'package.json');
    if(existsSync(file)){
      const manifest=realpathSync(file),base=dirname(manifest);
      if(!/^(?:apps|packages|vendor)\//.test(sourcePath(manifest)))return;
      const data=JSON.parse(readFileSync(manifest)),target=data.exports?.[sub]?.types;
      if(data.name!==pkg||typeof target!=='string'||!target.startsWith('./')||target.includes('..')||!target.endsWith('.d.ts'))return;
      const dest=resolve(base,target),matches=[];
      if(existsSync(dest))return;
      for(const cfg of ['tsconfig.client.json','tsconfig.json']){
        const config=join(base,cfg);if(!existsSync(config))continue;
        const parsed=ts.getParsedCommandLineOfConfigFile(config,{}, {...ts.sys,onUnRecoverableConfigFileDiagnostic:()=>{}});
        if(!parsed||parsed.errors.length||parsed.options.noEmit||!parsed.options.declaration&&!parsed.options.composite)continue;
        if(parsed.fileNames.some(f=>!f.endsWith('.d.ts')&&ts.getOutputFileNames(parsed,f,!ts.sys.useCaseSensitiveFileNames).includes(dest)))matches.push(config);
      }
      if(matches.length===1)return {module:name,provider:sourcePath(matches[0]),output:sourcePath(dest)};
      return;
    }
    if(dir===workspace||dir===dirname(dir))return;
  }
}

function build(references,force) {
  const host=ts.createSolutionBuilderHost(ts.sys,undefined,d=>diagnostics.push(d),()=>{});
  const builder=ts.createSolutionBuilder(host,references,{emitDeclarationOnly:true,stopBuildOnErrors:true,force});
  let project;
  while((project=builder.getNextInvalidatedProject())){
    const config=sourcePath(project.project),projectFiles=[];
    const program=project.kind===ts.InvalidatedProjectKind.Build?project.getProgram():undefined;
    const external=program&&originalExternalTypeScopes(ts,program,workspace);
    diagnostics.length=0;
    const result=project.done(undefined,(name,data,bom,onError,originals)=>{
      host.writeFile(name,data,bom);
      if(name.endsWith('.tsbuildinfo'))buildInfo.set(config,name);
      if(!/\.d\.ts$/.test(name)||originals?.length!==1)return;
      const path=sourcePath(originals[0].fileName);
      if(path.endsWith('.d.ts')||!/^(?:packages|apps|vendor)\/.+\.tsx?$/.test(path)||path.includes('/node_modules/'))return;
      const declaration=emittedDeclarationText(data);
      const source=program?.getSourceFile(originals[0].fileName);
      projectFiles.push([path,declaration,source&&external?external(source,declaration,name):{},sourcePath(name)]);
    });
    if(result!==ts.ExitStatus.Success){
      const errors=diagnostics.filter(d=>d.category===ts.DiagnosticCategory.Error);
      failed.set(config,{project:config,diagnostics:[...new Set(errors.map(d=>d.code))].sort((a,b)=>a-b)});
      for(const d of errors){
        const repair=missingProvider(d);
        if(repair)repairs.set(config+'\0'+repair.module,{consumer:config,...repair});
      }
      continue;
    }
    failed.delete(config);
    const git=gitBlob(readFileSync(project.project));projects.set(config,{path:config,gitBlob:git});
    for(const [path,declaration,externalScopes,emittedPath] of projectFiles){
      if(conflicts.has(path))continue;
      if(byPath.has(path)){
        const prior=byPath.get(path);
        if(prior.declaration!==declaration){byPath.delete(path);conflicts.add(path);}
        else {
          if(!prior.emittedPaths.includes(emittedPath))prior.emittedPaths.push(emittedPath);
          for(const key of Object.keys(prior.externalScopes)){
            if(JSON.stringify(prior.externalScopes[key])!==JSON.stringify(externalScopes[key]))delete prior.externalScopes[key];
          }
        }
      }else byPath.set(path,{path,project:config,configBlob:git,externalScopes,emittedPaths:[emittedPath],sourceBlob:gitBlob(readFileSync(join(workspace,path))),declaration});
    }
  }
}
build(roots,true);
const attempted=new Set();
while(true){
  const next=[...repairs].filter(([key])=>!attempted.has(key));
  if(!next.length)break;
  const providers=new Set();
  for(const [key,row] of next){attempted.add(key);providers.add(join(workspace,row.provider));}
  build([...providers],false);
  const ready=next.map(([,r])=>r).filter(r=>projects.has(r.provider)&&existsSync(join(workspace,r.output)));
  for(const {consumer} of ready){
    const mark=buildInfo.get(consumer);
    if(mark && !sourcePath(mark).startsWith('..'))rmSync(mark,{force:true});
  }
  if(ready.length)build(roots,false);
}
const sort=(a,b)=>a.path<b.path?-1:a.path>b.path?1:0;
writeFileSync(output,JSON.stringify({projects:[...projects.values()].sort(sort),failed:[...failed.values()],providers:[...repairs.values()],
  declarations:[...byPath.values()].sort(sort),conflicts:[...conflicts].sort()}));
