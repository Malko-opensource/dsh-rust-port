import ts from 'typescript';
import {posix} from 'node:path';
import {createHash} from 'node:crypto';

// The pinned shared workspace recipe selects Host ESM entries from the emitted
// lib/types/{index,startup}.js. Its decorator plugin only transforms TypeScript,
// so it cannot replace the precompiled JavaScript entry. Refuse changed recipes.
const recipe=new Map([
  ['tsdown.config.ts','f6f1b9e411adeb3513b115ede1b99c9c1f826541'],
  ['scripts/workspace-package-globs.ts','dc1d597bff9da3240d2cf09602867f29ed539dba'],
  ['packages/typert/generator/src/tsdown-plugin.ts','325b7e41b5908474d1768347a515ee0583645e99'],
]);
const pkgDir=/^(?:packages\/[^/]+\/[^/]+|vendor\/[^/]+|vendor\/im\/[^/]+)$/;
const hash=raw=>{const bytes=Buffer.from(raw);return createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');};
export function isLinkedBuildInput(path){
  return recipe.has(path)||path==='tsconfig.base.json'||pkgDir.test(posix.dirname(path))&&
    /^(?:tsconfig(?:\.(?:host|base))?\.json|package\.json|tsdown\.config\.ts)$/.test(posix.basename(path));
}
function readConfig(path,bytes){
  if(!bytes)return;
  const parsed=ts.parseConfigFileTextToJson(path,bytes.toString());if(!parsed.error)return parsed.config;
}
// Package-local recipes are independent proofs. Only a literal config with no
// transforms, aliases, output renaming or asset overrides can supply an entry.
function explicitEntries(path,raw){
  const f=ts.createSourceFile(path,raw.toString(),ts.ScriptTarget.Latest,true);
  if(f.parseDiagnostics.length||f.statements.length!==2)return;
  const [imp,out]=f.statements,b=imp.importClause?.namedBindings;
  if(!ts.isImportDeclaration(imp)||imp.moduleSpecifier.text!=='tsdown'||!b||!ts.isNamedImports(b)||b.elements.length!==1||
    b.elements[0].propertyName||b.elements[0].name.text!=='defineConfig'||b.elements[0].isTypeOnly||imp.importClause.isTypeOnly||
    !ts.isExportAssignment(out)||out.isExportEquals||!ts.isCallExpression(out.expression)||
    !ts.isIdentifier(out.expression.expression)||out.expression.expression.text!=='defineConfig'||out.expression.arguments.length!==1)return;
  const arg=out.expression.arguments[0],configs=ts.isArrayLiteralExpression(arg)?arg.elements:[arg],entries=new Set();
  const literals=(n)=>ts.isStringLiteralLike(n)?n.text:n.kind===ts.SyntaxKind.FalseKeyword?false:undefined;
  for(const c of configs){
    if(!ts.isObjectLiteralExpression(c))return;
    const o=new Map();
    for(const p of c.properties){
      if(!ts.isPropertyAssignment(p)||!ts.isIdentifier(p.name)||o.has(p.name.text))return;
      o.set(p.name.text,p.initializer);
    }
    if([...o.keys()].some(k=>!['entry','outDir','format','platform','target','fixedExtension','dts','clean'].includes(k)))return;
    const prop=k=>o.has(k)?literals(o.get(k)):undefined;
    const fmt=o.get('format'),input=o.get('entry');
    if(prop('outDir')!=='lib'||prop('platform')!=='node'||prop('fixedExtension')!==false||
      prop('target')!=='es2024'||prop('dts')!==false||prop('clean')!==false||!fmt||!ts.isArrayLiteralExpression(fmt)||
      fmt.elements.length!==1||literals(fmt.elements[0])!=='esm'||!input||!ts.isArrayLiteralExpression(input))return;
    for(const e of input.elements){
      const v=literals(e);
      if(typeof v!=='string'||!/^lib\/types\/[\w-]+\.js$/.test(v)||entries.has(v))return;
      entries.add(v);
    }
  }
  return entries;
}

// TypeScript paths often point at a source directory. Refuse a competing file
// extension or nested package manifest that could take resolution precedence.
export function exactTsAlias(aliases,dest,tracked) {
  if(aliases?.length!==1||typeof aliases[0]!=='string')return false;
  const base=posix.normalize(aliases[0]);if(base===dest)return true;
  if(base+'.ts'===dest)return !tracked.has(base);
  if(posix.join(base,'index.ts')!==dest)return false;
  return !['.ts','.tsx','.d.ts','.js','.jsx','.json','/package.json'].some(ext=>tracked.has(base+ext));
}

export function linkedBuildResolver({buildInputs=new Map(),tracked=new Map(),paths={},sources}){
  const cache=new Map(), evidence=new Map();
  function checked(path){
    const raw=buildInputs.get(path),blob=tracked.get(path)?.blob;
    if(raw&&blob&&hash(raw)!==blob)throw Error('Stale native package build input: '+path);
    return raw;
  }
  function inspect(dir){
    if(!pkgDir.test(dir))return;
    const configPath=dir+'/tsconfig.json', pkgPath=dir+'/package.json';
    const cfg=readConfig(configPath,checked(configPath)),base=readConfig('tsconfig.base.json',checked('tsconfig.base.json'));
    const pkg=readConfig(pkgPath,checked(pkgPath));
    if(!cfg||!pkg||pkg.type!=='module'||pkg.tsdown||!base||
      posix.join(dir,cfg.extends??'')!=='tsconfig.base.json'||
      cfg.compilerOptions?.rootDir!=='src'||cfg.compilerOptions?.outDir!=='lib/types'||
      cfg.include?.length!==1||cfg.include[0]!=='src'||cfg.exclude||cfg.files||
      Object.keys(cfg.compilerOptions).some(k=>!['rootDir','outDir','tsBuildInfoFile'].includes(k))||
      base.compilerOptions?.module?.toLowerCase()!=='esnext'||base.compilerOptions?.declaration!==true||
      base.compilerOptions.noEmit||base.compilerOptions.emitDeclarationOnly)return;
    const local=dir+'/tsdown.config.ts', proof=[configPath,pkgPath,'tsconfig.base.json'];
    if(['mts','cts','js','mjs','cjs'].some(ext=>tracked.has(dir+'/tsdown.config.'+ext)))return;
    let entries;
    if(tracked.has(local)||buildInputs.has(local)){
      const raw=checked(local);if(!raw)return;
      entries=explicitEntries(local,raw);if(!entries)return;
      proof.push(local);
    }else{
      for(const [path,digest]of recipe){
        const raw=checked(path);if(!raw||hash(raw)!==digest)return;
        proof.push(path);
      }
      entries=new Set(['lib/types/index.js','lib/types/startup.js']);
    }
    return {entries,proof,pkg,aliases:base.compilerOptions.paths};
  }
  function resolve(pkg,spec,types,runtime,key){
    const dir=pkg.root;if(!cache.has(dir))cache.set(dir,inspect(dir));
    const result=cache.get(dir), file=typeof runtime==='string'&&/^\.\/lib\/([\w-]+\.js)$/.exec(runtime)?.[1];
    if(!result||!file||!result.entries.has('lib/types/'+file)||types!=='./lib/types/'+file.slice(0,-3)+'.d.ts')return;
    const entry=result.pkg.exports?.[key];
    if(!entry||typeof entry!=='object'||Array.isArray(entry)||entry.types!==types||entry.default!==runtime||
      Object.entries(entry).some(([k,v])=>k!=='types'&&v!==runtime))return;
    const path=dir+'/src/'+file.slice(0,-3)+'.ts';
    if(!sources.has(path)||!exactTsAlias(paths[spec],path,tracked)||!exactTsAlias(result.aliases?.[spec],path,tracked))return;
    evidence.set(spec,{specifier:spec,path,inputs:result.proof});return path;
  }
  return {resolve,evidence};
}
