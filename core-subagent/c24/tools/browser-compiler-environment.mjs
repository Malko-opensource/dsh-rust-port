import ts from 'typescript';
import {posix,resolve as absolute} from 'node:path';

const absolutePath=(root,path)=>absolute(root,path).replaceAll('\\','/');

// A publication pass checks many declaration root sets against the same
// packages and compiler libraries. The virtual overlay still belongs to each
// individual program, so entries from a previous set cannot satisfy imports.
export function browserCompilerSnapshot() {
  const system={};
  for (const key of ['fileExists','readFile','directoryExists','realpath','getDirectories']) {
    const known=new Map();
    system[key]=path=>{
      if(!known.has(path))known.set(path,ts.sys[key](path));
      return known.get(path);
    };
  }
  return system;
}


// Resolve the declarations at the exact paths the application will use.
// Old generated files on disk cannot satisfy an edge in the current build.
export function browserCompilerEnvironment(root,generated,nodes,extraOptions={},system=ts.sys) {
  const options={strict:true,skipLibCheck:false,noEmit:true,types:[],allowImportingTsExtensions:true,
    lib:['lib.esnext.d.ts','lib.dom.d.ts','lib.dom.iterable.d.ts'],target:ts.ScriptTarget.ES2024,
    module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,...extraOptions};
  const host=ts.createCompilerHost(options);
  const files=new Map(), directories=new Set();
  const add=(path,bytes)=>{
    const full=absolutePath(root,path);
    files.set(full,bytes);
    let dir=posix.dirname(full);
    while (!directories.has(dir)) {
      directories.add(dir);
      if (dir===posix.dirname(dir)) break;
      dir=posix.dirname(dir);
    }
  };
  for (const [path,bytes] of generated) if (/\.[cm]?[jt]sx?$/.test(path)) add(path,bytes);
  for (const row of nodes.values()) add(row.target,row.declaration);
  const reserved=['app/src/client-modules/','app/src/client-types/','app/src/client-type-fragments/','app/src/projected-ui/','app/src/gateway/declarations/','app/src/ported/']
    .map(dir=>absolutePath(root,dir)+'/');
  const stale=file=>reserved.some(prefix=>file.startsWith(prefix));
  host.fileExists=file=>files.has(file) || !stale(file) && system.fileExists(file);
  host.readFile=file=>files.has(file) ? files.get(file).toString() : stale(file) ? undefined : system.readFile(file);
  host.directoryExists=dir=>directories.has(dir) || system.directoryExists(dir);
  if (system!==ts.sys) {
    host.realpath=system.realpath;
    host.getDirectories=system.getDirectories;
    // TypeScript's default library files have stable names and contents in
    // every root set of this program, independent of package redirects.
    const libraryDir=absolutePath(root,host.getDefaultLibLocation());
    const librarySources=new Map(), getSourceFile=host.getSourceFile;
    host.getSourceFile=(file,version,onError,forceNew)=>{
      if(posix.dirname(file)!==libraryDir||!/^lib\..+\.d\.ts$/u.test(posix.basename(file))) {
        return getSourceFile(file,version,onError,forceNew);
      }
      const key=JSON.stringify([file,typeof version==='number'?version:[version.languageVersion,version.impliedNodeFormat]]);
      if(forceNew||!librarySources.has(key))librarySources.set(key,getSourceFile(file,version,onError,forceNew));
      return librarySources.get(key);
    };
  }
  return {host,options};
}
