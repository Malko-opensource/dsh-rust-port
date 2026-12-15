import assert from 'node:assert/strict';
import test from 'node:test';
import {createHash} from 'node:crypto';
import {execFileSync} from 'node:child_process';
import {mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import ts from 'typescript';
import {browserProjects,originalProjectProof} from './original-projects.mjs';
import {publishedClientSurfaceLinks} from './client-surface-links.mjs';
import {root} from './convert.mjs';

test('project reference compilation emits successful source files and retains the failed project',()=>{
  const dir=mkdtempSync(join(tmpdir(),'original-project-rule-'));
  try{
    mkdirSync(join(dir,'node_modules'));symlinkSync(resolve(root,'node_modules/typescript'),join(dir,'node_modules/typescript'),process.platform==='win32'?'junction':'dir');
    for(const [name,source] of [['ui','export const initial=()=>({count:0});'],['invalid','export const n:number="wrong";']]){
      const path=join(dir,'packages',name);mkdirSync(path,{recursive:true});
      writeFileSync(join(path,'tsconfig.json'),JSON.stringify({compilerOptions:{types:[],composite:true,strict:true,declaration:true,outDir:'lib'},files:['input.ts']}));
      writeFileSync(join(path,'input.ts'),source);
    }
    const references={references:[{path:'./packages/ui'},{path:'./packages/invalid'}]};
    writeFileSync(join(dir,'projects.json'),JSON.stringify(browserProjects(JSON.stringify(references))));
    assert.throws(()=>browserProjects('{"references":[{"path":"./packages/../escape"}]}'));
    execFileSync(process.execPath,[fileURLToPath(new URL('./original-projects-worker.mjs',import.meta.url)),dir,
      join(dir,'projects.json'),join(dir,'output.json'),ts.version],{cwd:dir});
    const result=JSON.parse(readFileSync(join(dir,'output.json')));
    assert.deepEqual(result.projects.map(r=>r.path),['packages/ui/tsconfig.json']);
    assert.deepEqual(result.failed.map(r=>r.project),['packages/invalid/tsconfig.json']);
    assert.ok(result.failed[0].diagnostics.includes(2322));
    assert.deepEqual(result.declarations.map(r=>r.path),['packages/ui/input.ts']);
    const row=result.declarations[0];assert.match(row.declaration,/count: number/);
    assert.deepEqual(row.emittedPaths,['packages/ui/lib/input.d.ts']);
    const path=row.path,artifact='upstream/project-declarations/'+path+'.d.ts';
    mkdirSync(join(dir,'upstream/project-declarations/packages/ui'),{recursive:true});writeFileSync(join(dir,artifact),row.declaration);
    const proof={artifact,sourceBlob:row.sourceBlob,configBlob:row.configBlob,project:row.project,declarationHash:createHash('sha256').update(row.declaration).digest('hex')};
    assert.equal(originalProjectProof(dir,{path,gitBlob:row.sourceBlob,originalProjectDeclaration:proof},result),row.declaration);
    writeFileSync(join(dir,artifact),'export declare const n:any;');
    assert.throws(()=>originalProjectProof(dir,{path,gitBlob:row.sourceBlob,originalProjectDeclaration:proof},result));
  }finally{rmSync(dir,{recursive:true,force:true});}
});

test('an inferred signature can use checked original project output while missing type owners stay pending',()=>{
  const path='client/main.ts',source='import {pick} from "private-impl";export const result=pick();';
  const config={root,sources:new Map([[path,source]]),values:[{path,target:'app/src/client-modules/main.js'}],
    anchors:new Map(),generated:new Map(),resolve:()=>undefined};
  const project={declaration:'export declare const result: { readonly ready: boolean };'};
  const rows=publishedClientSurfaceLinks({...config,originalProjects:new Map([[path,project]])});
  assert.equal(rows.length,1);assert.equal(rows[0].originalProject,project);assert.ok(rows[0].implementation);
  const missing=publishedClientSurfaceLinks({...config,originalProjects:new Map([[path,{declaration:'export declare const result: import("unknown").Result;'}]])});
  assert.deepEqual(missing,[]);
});

test('a missing workspace subpath is built from the producer project that publishes that declaration',()=>{
  const dir=mkdtempSync(join(tmpdir(),'project-provider-'));
  try {
    const link=(from,to)=>symlinkSync(from,to,process.platform==='win32'?'junction':'dir');
    const producer=join(dir,'packages/provider'),consumer=join(dir,'packages/view');
    mkdirSync(producer,{recursive:true});mkdirSync(consumer,{recursive:true});
    mkdirSync(join(dir,'node_modules/@demo'),{recursive:true});
    link(producer,join(dir,'node_modules/@demo/provider'));
    link(resolve(root,'node_modules/typescript'),join(dir,'node_modules/typescript'));
    const config={compilerOptions:{types:[],strict:true,composite:true,declaration:true,outDir:'lib',target:'es2024',module:'esnext',moduleResolution:'bundler'},files:['input.ts']};
    for(const pkg of [producer,consumer])writeFileSync(join(pkg,'tsconfig.json'),JSON.stringify(config));
    writeFileSync(join(producer,'package.json'),JSON.stringify({name:'@demo/provider',exports:{'./data':{types:'./lib/input.d.ts',default:'./lib/input.js'}}}));
    writeFileSync(join(producer,'input.ts'),'export declare function read(): {ready:boolean};');
    writeFileSync(join(consumer,'input.ts'),'import {read} from "@demo/provider/data"; export const value=read();');
    writeFileSync(join(dir,'projects.json'),'["packages/view"]');
    execFileSync(process.execPath,[fileURLToPath(new URL('./original-projects-worker.mjs',import.meta.url)),dir,
      join(dir,'projects.json'),join(dir,'output.json'),ts.version],{cwd:dir});
    const result=JSON.parse(readFileSync(join(dir,'output.json')));
    assert.deepEqual(result.failed,[],JSON.stringify({providers:result.providers,projects:result.projects}));
    assert.deepEqual(result.providers,[{consumer:'packages/view/tsconfig.json',module:'@demo/provider/data',provider:'packages/provider/tsconfig.json',output:'packages/provider/lib/input.d.ts'}]);
    assert.match(result.declarations.find(r=>r.path==='packages/view/input.ts').declaration,/ready: boolean/);
  } finally {rmSync(dir,{recursive:true,force:true});}
});
