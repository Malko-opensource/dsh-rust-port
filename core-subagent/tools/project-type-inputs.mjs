import ts from 'typescript';
import {installedNamedTypeScopes} from './named-type-scope.mjs';
import {browserCompilerEnvironment} from './browser-compiler-environment.mjs';
import {createHash} from 'node:crypto';
import {gzipSync,gunzipSync} from 'node:zlib';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {gatewayResolver,gatewayTypeConfig} from './gateway-declarations.mjs';
import {namedTypeRoutes} from './named-type-routes.mjs';
import {referenceBytes} from './reference-values.mjs';

const target='upstream/project-declarations/type-inputs.json.gz';
const hash=bytes=>createHash('sha256').update(bytes).digest('hex');
const blob=bytes=>createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');

export function projectTypeInputs(sources,originalProjects,anchors){
  const paths=[...sources.keys()].sort();
  const scopeSources=[];
  const data={paths,anchors:[...anchors.keys()].sort(),projects:[...originalProjects].map(([path,r])=>{
    const {sourceDeclaration,renderReturns,...row}=r;
    const raw=sources.get(path)?.toString();
    if(raw?.includes('import')){
      const specs=emptyScopeImports(path,raw);
      if(specs.length)scopeSources.push([path,raw]);
    }
    return {...row,path,declaration:sourceDeclaration??r.declaration};
  }).sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0),
    scopeSources,
    declarations:paths.filter(path=>path.endsWith('.d.ts')).map(path=>[path,sources.get(path).toString()])};
  const bytes=gzipSync(JSON.stringify(data));
  return {data,bytes,reference:{target,hash:hash(bytes)}};
}

function emptyScopeImports(path,raw){
  const tree=ts.createSourceFile(path,raw,ts.ScriptTarget.Latest,true);
  return tree.statements.filter(s=>ts.isImportDeclaration(s)&&!s.attributes&&s.importClause?.isTypeOnly&&
    !s.importClause.name&&s.importClause.namedBindings&&ts.isNamedImports(s.importClause.namedBindings)&&
    !s.importClause.namedBindings.elements.length&&ts.isStringLiteral(s.moduleSpecifier)).map(s=>s.moduleSpecifier.text);
}

export function projectTypeRoutes(root,data,config){
  const env=browserCompilerEnvironment(root,new Map(),new Map());
  const matchExternal=installedNamedTypeScopes(ts,root,env.host,env.options);
  const sources=new Map(data.paths.map(path=>[path,true]));
  for(const [path,decl] of data.declarations)sources.set(path,decl);
  const projects=new Map(data.projects.map(r=>[r.path,r]));
  for(const [path,raw] of data.scopeSources??[]){
    const r=projects.get(path);
    if(!r||r.emptyScopeImports||blob(Buffer.from(raw))!==r.sourceBlob)throw Error('Original ambient import source differs: '+path);
    projects.set(path,{...r,emptyScopeImports:emptyScopeImports(path,raw)});
  }
  return namedTypeRoutes({sources,matchExternal,originalProjects:projects,
    resolve:gatewayResolver(sources,config.paths,config.exports),anchors:new Set(data.anchors)});
}

export function referenceProjectRoutes(root,manifest,embedded){
  const ref=manifest.originalProjectBuild.typeInputs;
  if(!ref||ref.target!==target)throw Error('Missing original compiler type graph');
  const bytes=readFileSync(join(root,target));
  if(hash(bytes)!==ref.hash)throw Error('Original compiler type graph changed');
  const data=JSON.parse(gunzipSync(bytes)),inventory=new Map(JSON.parse(readFileSync(join(root,'inventory/all-files.json'))).files.map(r=>[r.path,r.blob]));
  if(new Set(data.paths).size!==data.paths.length||new Set(data.projects.map(r=>r.path)).size!==data.projects.length)throw Error('Duplicate original project input');
  for(const row of data.projects){
    if(inventory.get(row.path)!==row.sourceBlob||inventory.get(row.project)!==row.configBlob)throw Error('Original project ownership changed: '+row.path);
  }
  const virtual=new Map(manifest.remoteGraph.owners.map(r=>[r.root+'/src/__generated_remote_client__.d.ts',r.typeHash]));
  for(const [path,decl]of data.declarations){
    const raw=Buffer.from(decl);
    if(inventory.get(path)!==blob(raw)&&virtual.get(path)!==hash(raw))throw Error('Unverified original declaration: '+path);
  }
  const cfg=gatewayTypeConfig(referenceBytes(manifest.gatewayTypeGraph.tsconfig),manifest.remoteGraph.owners,
    [...embedded].filter(([p])=>p.endsWith('/package.json')).map(([p,r])=>[p,r.data]));
  return {rewrite:projectTypeRoutes(root,data,cfg),projects:new Map(data.projects.map(r=>[r.path,r]))};
}
