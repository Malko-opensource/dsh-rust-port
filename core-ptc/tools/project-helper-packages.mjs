import {createHash} from 'node:crypto';
import {posix} from 'node:path';
import ts from 'typescript';
import {exactTsAlias,linkedBuildResolver} from './linked-scalar-build.mjs';
import {clientBuildPreset,ordinaryBundleEntries} from './discover-package-clients.mjs';

const blob=raw=>createHash('sha1').update('blob '+raw.length+'\0').update(raw).digest('hex');
const presetBlob='f1d3a8f198ad6366c547b6dcf152d35a78649e09';

function clientEntry(config,raw){
  if(ordinaryBundleEntries(config,raw))return './lib/client.js';
  // The same preset can emit a Node ESM and a browser registration bundle.
  // Prove the exact two-argument recipe after removing its sole boolean flag.
  const tree=ts.createSourceFile(config,raw.toString(),ts.ScriptTarget.Latest,true);
  const call=tree.statements.find(ts.isExportAssignment)?.expression;
  if(tree.parseDiagnostics.length||!call||!ts.isCallExpression(call)||call.arguments.length!==3)return;
  const [,,opt]=call.arguments;
  if(!ts.isObjectLiteralExpression(opt)||opt.properties.length!==1)return;
  const [flag]=opt.properties;
  if(!ts.isPropertyAssignment(flag)||!ts.isIdentifier(flag.name)||flag.name.text!=='dualClient'||flag.initializer.kind!==ts.SyntaxKind.TrueKeyword)return;
  const normalized=tree.text.slice(0,call.arguments[1].end)+tree.text.slice(call.arguments.end);
  if(ordinaryBundleEntries(config,normalized))return './lib/client.browser.js';
}

// A workspace compiler alias alone need not select the shipped browser entry.
// Cross-check the importer's workspace dependency, the package export, the
// original build recipe, and the exact TS path before looking up its ESM owner.
export function projectHelperPackageResolver({tracked,inputs,sources}){
  const raw=path=>{
    const bytes=inputs.get(path);
    if(bytes&&tracked.get(path)?.blob!==blob(Buffer.from(bytes)))throw Error('Unpinned browser package input: '+path);
    return bytes;
  };
  const cfg=raw('tsconfig.base.json');
  const base=cfg&&ts.parseConfigFileTextToJson('tsconfig.base.json',cfg.toString()).config?.compilerOptions;
  const paths=base?.module?.toLowerCase()==='esnext'&&base.declaration&&!base.noEmit&&!base.emitDeclarationOnly?base.paths:undefined;
  const cache=new Map(),pkg=path=>{
    if(!cache.has(path)){const bytes=raw(path);cache.set(path,bytes&&JSON.parse(bytes));}
    return cache.get(path);
  };
  const built=linkedBuildResolver({tracked,buildInputs:inputs,paths,sources});
  return (specifier,from,chosen)=>{
    if(!paths||!chosen||!sources.has(chosen)||!/^@[\w.-]+\/[\w.-]+(?:\/[\w.-]+)*$/.test(specifier)||
      !exactTsAlias(paths[specifier],chosen,tracked))return;
    const manifest=path=>{
      for(let dir=posix.dirname(path);dir!=='.';dir=posix.dirname(dir))
        if(tracked.has(dir+'/package.json'))return dir+'/package.json';
    };
    const fromManifest=manifest(from),toManifest=manifest(chosen);
    if(!fromManifest||!toManifest)return;
    const fromPkg=pkg(fromManifest),toPkg=pkg(toManifest);
    if(!fromPkg||!toPkg||toPkg.type!=='module')return;
    const name=specifier.split('/').slice(0,2).join('/');
    if(toPkg.name!==name||!['dependencies','peerDependencies','devDependencies','optionalDependencies']
      .some(k=>/^workspace:[*~^]$/.test(fromPkg[k]?.[name])))return;
    const key=specifier===name?'.':'.'+specifier.slice(name.length),exp=toPkg.exports?.[key],dir=posix.dirname(toManifest);
    if(!exp||!exp.types||typeof exp.default!=='string')return;
    const used=new Set([fromManifest,toManifest,'tsconfig.base.json']);
    if(key==='./client'){
      const local=dir+'/tsdown.config.ts',config=raw(local),preset=raw(clientBuildPreset);
      if(!preset||blob(Buffer.from(preset))!==presetBlob||!config||chosen!==dir+'/src/client/index.ts'||
          exp.types!=='./lib/types/client/index.d.ts')return;
      const output=clientEntry(local,config);
      if(!output||exp.default!==output||Object.entries(exp).some(([k,v])=>
        !['types','default','browser','import','node'].includes(k)||['browser','import'].includes(k)&&v!==output||
        k==='node'&&(output!=='./lib/client.browser.js'||v!=='./lib/client.node.js')))return;
      used.add(local);used.add(clientBuildPreset);
    }else if(exp.default.startsWith('./lib/types/')&&exp.types===exp.default.replace(/\.js$/,'.d.ts')&&exp.default.endsWith('.js')&&
      chosen===posix.join(dir,'src',exp.default.slice('./lib/types/'.length,-3)+'.ts')&&Object.entries(exp).every(([k,v])=>k==='types'||v===exp.default)){
      // Direct compiler output is selectable only when its .js and .d.ts were
      // actually emitted from this source by the original package tsconfig.
      const config=dir+'/tsconfig.json',bytes=raw(config),parsed=bytes&&ts.parseConfigFileTextToJson(config,bytes.toString());
      const c=parsed?.config;
      if(!c||parsed.error||posix.join(dir,c.extends??'')!=='tsconfig.base.json'||c.compilerOptions?.rootDir!=='src'||
        c.compilerOptions.outDir!=='lib/types'||c.files||c.exclude||c.include?.length!==1||c.include[0]!=='src'||
        Object.keys(c.compilerOptions).some(k=>!['rootDir','outDir','tsBuildInfoFile'].includes(k)))return;
      used.add(config);
    }else{
      if(built.resolve({root:dir},specifier,exp.types,exp.default,key)!==chosen)return;
      for(const path of built.evidence.get(specifier).inputs)used.add(path);
    }
    return {specifier,path:chosen,inputs:[...used].sort()};
  };
}
