import ts from 'typescript';
import {posix} from 'node:path';
import {fileURLToPath} from 'node:url';

const root = fileURLToPath(new URL('../',import.meta.url)).replaceAll('\\','/');
const prefix = root+'upstream/.declaration-input/';
const destination = 'app/src/gateway/declarations/';
const alias = new Map(Object.entries({
  cordis:'vendor/cordis/src/index.ts', cosmokit:'vendor/cosmokit/src/index.ts', schemastery:'vendor/schemastery/src/index.ts',
  'dsh-brand':'packages/util/brand/src/index.ts', 'dsh-error':'packages/util/error/src/index.ts',
  'dsh-deque':'packages/util/deque/src/index.ts','dsh-timeout':'packages/util/timeout/src/index.ts',
  'dsh-client-config/types':'packages/client/config/src/types.ts','dsh-client-store':'packages/client/store/src/index.ts',
  'dsh-client-connection/client':'packages/client/connection/src/client/index.ts','dsh-typert-protocol':'packages/typert/protocol/src/index.ts',
  'dsh-util-crypto':'packages/util/crypto/src/index.ts','dsh-util-values':'packages/util/values/src/index.ts',
  'dsh-package-manifest':'packages/util/package-manifest/src/index.ts','dsh-llm':'packages/llm/llm/src/index.ts',
  'dsh-llm/types':'packages/llm/llm/src/types.ts','dsh-session/types':'packages/core/session/src/types.ts',
  'dsh-attachment':'packages/attachment/attachment/src/index.ts',
}).map(([id,path])=>['@deepseek-ai/'+id,path]));
const external = new Set(['zod','@standard-schema/spec','immer','zustand/middleware','zustand/vanilla','node:buffer','node:module']);

const declaration = path => path.replace(/(?:\.d)?\.tsx?$/,'.d.ts');
const moduleFile = path => declaration(path).replace(/\.d\.ts$/,'.js');

export const generatedTypePath = owner=>owner.root+'/src/__generated_remote_client__.d.ts';

export function gatewayTypeConfig(tsconfig,owners,manifests) {
  const parsed=ts.parseConfigFileTextToJson('tsconfig.base.json',tsconfig.toString());
  if(parsed.error || !parsed.config.compilerOptions?.paths) throw Error('Invalid Gateway workspace paths');
  const paths=parsed.config.compilerOptions.paths, exports=Object.create(null), provenance=new Map();
  for(const [path,bytes] of manifests) {
    const pkg=JSON.parse(bytes);
    if(!pkg.name?.startsWith('@deepseek-ai/')) continue;
    for(const [key,entry] of Object.entries(pkg.exports??{})) {
      const target=typeof entry==='string' ? entry : entry?.types;
      if(!target?.startsWith('./lib/types/') || !target.endsWith('.d.ts') || key.includes('*')) continue;
      const name=key==='.' ? pkg.name : pkg.name+key.slice(1);
      if(Object.hasOwn(paths,name)) continue;
      exports[name]=posix.join(posix.dirname(path),'src',target.slice('./lib/types/'.length,-5)+'.ts');
      provenance.set(name,path);
    }
  }
  for(const owner of owners) exports[owner.name+'/remote']=generatedTypePath(owner);
  return {paths,exports,provenance};
}

// Use the pinned workspace paths first. A generated subpath or an export
// missing from tsconfig can be supplied from its owning package manifest.
export function gatewayResolver(sources, paths = {}, exports = {}, used = new Set()) {
  const patterns = Object.keys(paths).filter(key=>key.includes('*')).map(key=>{
    const [prefix,suffix]=key.split('*');
    return {key,prefix,suffix};
  }).sort((a,b)=>b.prefix.length-a.prefix.length);
  const file = stem=>{
    if(!stem) return;
    const base=posix.normalize(stem);
    if(base.startsWith('../') || base.startsWith('/')) throw Error('Invalid Gateway source path '+stem);
    return [base,base+'.ts',base+'.tsx',base+'/index.ts',base+'/index.tsx'].find(path=>sources.get(path));
  };
  return (name,from)=>{
    if(name.startsWith('.')) return file(posix.join(posix.dirname(from),name));
    if(Object.hasOwn(exports,name)) { const path=file(exports[name]); if(path) {used.add(name);return path;} }
    if(alias.has(name)) return file(alias.get(name));
    if(Object.hasOwn(paths,name)) {
      for(const target of paths[name]) {const path=file(target); if(path) return path;}
    } else {
      const match=patterns.find(p=>name.startsWith(p.prefix) && name.endsWith(p.suffix));
      if(match) for(const target of paths[match.key]) {
        const part=name.slice(match.prefix.length,name.length-match.suffix.length);
        const path=file(target.replace('*',part)); if(path) return path;
      }
    }
  };
}
const relative = (from,to) => {
  const value = posix.relative(posix.dirname(from),to);
  return value.startsWith('.') ? value : './'+value;
};

function specifier(node) {
  if (ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) return node.moduleSpecifier;
  if (ts.isImportTypeNode(node)) return node.argument.literal;
  if (ts.isModuleDeclaration(node) && ts.isStringLiteral(node.name)) return node.name;
}

// Let TypeScript retain exactly the private declarations needed to name each public
// signature. Ship only the declaration graph reached from the checked browser modules.
export function gatewayDeclarations(sources, entries, config = {}) {
  const used=new Set();
  const local=gatewayResolver(sources,config.paths,config.exports,used);
  const options = {target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,
    strict:true,skipLibCheck:true,allowImportingTsExtensions:true,emitDeclarationOnly:true,declaration:true,types:[],
    lib:['lib.esnext.d.ts','lib.dom.d.ts','lib.dom.iterable.d.ts'],rootDir:prefix,verbatimModuleSyntax:true};
  const host = ts.createCompilerHost(options);
  const normal = host.getSourceFile.bind(host);
  const visited = new Set();
  host.getSourceFile = (file,...args) => {
    if (!file.startsWith(prefix)) return normal(file,...args);
    const path = file.slice(prefix.length);
    const bytes = sources.get(path);
    if (!bytes) throw Error('Missing Gateway declaration input '+path);
    visited.add(path);
    return ts.createSourceFile(file,bytes.toString(),ts.ScriptTarget.ES2022,true);
  };
  host.resolveModuleNames = (names,file) => names.map(name => {
    if (!file.startsWith(prefix)) return ts.resolveModuleName(name,file,options,ts.sys).resolvedModule;
    const path=local(name,file.slice(prefix.length));
    if (path && sources.get(path)) return {resolvedFileName:prefix+path,extension:path.endsWith('.d.ts') ? ts.Extension.Dts : path.endsWith('.tsx') ? ts.Extension.Tsx : ts.Extension.Ts};
    const marketImplementation = name==='semver' && file.slice(prefix.length)==='packages/util/plugin-market-index/src/index.ts';
    if (!external.has(name) && !marketImplementation) throw Error('Unreviewed Gateway declaration dependency '+name+' in '+file.slice(prefix.length));
    return ts.resolveModuleName(name,root+'package.json',options,ts.sys).resolvedModule;
  });
  const program=ts.createProgram([...entries.keys()].map(path=>prefix+path),options,host);
  const output=new Map(),pending=new Set(entries.keys());
  for (const path of pending) {
    const source = program.getSourceFile(prefix+path);
    if (!source) throw Error('Gateway compiler did not load '+path);
    let text;
    const result=source.isDeclarationFile ? {emitSkipped:false,diagnostics:[]} : program.emit(source,(filename,code)=>{
      if(filename.replaceAll('\\','/') === prefix+declaration(path)) text=code;
    },undefined,true);
    if(source.isDeclarationFile) text=source.text.replace(/^\/\/# sourceMappingURL=.*\r?$/gm,'').trimEnd()+'\n';
    if(!text || result.emitSkipped || result.diagnostics.length) throw Error('Gateway declaration '+path+': '+
      result.diagnostics.map(d=>ts.flattenDiagnosticMessageText(d.messageText,'\n')).join('\n'));
    const target=destination+declaration(path);
    const tree=ts.createSourceFile(target,text,ts.ScriptTarget.Latest,true);
    const edits=[];
    function visit(n) {
      const literal=specifier(n);
      if(literal && ts.isStringLiteral(literal)) {
        const dep=local(literal.text,path);
        if(dep && sources.get(dep)) {
          pending.add(dep);
          edits.push([literal.getStart(tree),literal.end,relative(target,destination+moduleFile(dep))]);
        } else if(!external.has(literal.text)) throw Error('Unmapped emitted Gateway type '+literal.text+' in '+path);
      }
      ts.forEachChild(n,visit);
    }
    visit(tree);
    for (const [start,end,spec] of edits.reverse()) text=text.slice(0,start)+JSON.stringify(spec)+text.slice(end);
    output.set(target,text);
    if(entries.has(path)) {
      const bridge=declaration(entries.get(path).replace(/\.js$/,'.ts'));
      const link=JSON.stringify(relative(bridge,target.replace(/\.d\.ts$/,'.js')));
      const exports=program.getTypeChecker().getExportsOfModule(source.symbol);
      output.set(bridge,'export * from '+link+';\n'+(exports.some(symbol=>symbol.name==='default')?'export { default } from '+link+';\n':''));
    }
  }
  return {output,inputs:[...visited].sort(),used,surfaces:new Map([...pending].map(path=>[path,destination+declaration(path)]))};
}


export function checkGatewayDeclarations(entries) {
  const files = [...entries.values()].map(target => root+target.replace(/\.js$/,'.d.ts'));
  const options = {
    strict:true, noEmit:true, skipLibCheck:false, target:ts.ScriptTarget.ES2022, module:ts.ModuleKind.ESNext,
    moduleResolution:ts.ModuleResolutionKind.Bundler, types:['node'],
    lib:['lib.esnext.d.ts','lib.dom.d.ts','lib.dom.iterable.d.ts'],
  };
  const diagnostics = [files,[root+'tools/type-test/remote-client.ts']].flatMap(roots=>
    ts.getPreEmitDiagnostics(ts.createProgram(roots,options)));
  if (diagnostics.length) throw Error(ts.formatDiagnostics(diagnostics,{
    getCanonicalFileName:name=>name,getCurrentDirectory:()=>root,getNewLine:()=>'\n',
  }));
  return files.length;
}
