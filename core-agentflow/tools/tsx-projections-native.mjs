import ts from 'typescript';

let standard;
const blocked=new Set(['eval','Function','globalThis','window','self','frames','top','parent']);

// Only deferred function bodies may retain native operations. None of these
// capabilities are render expressions or evaluated while initialising a module.
export function nativeBinding(name,space){
  if(blocked.has(name))return false;
  if(!standard){
    const path='/standard-browser-bindings.ts',options={types:[],lib:['lib.es2022.d.ts','lib.dom.d.ts']};
    const host=ts.createCompilerHost(options),get=host.getSourceFile.bind(host);
    host.getSourceFile=(p,...args)=>p===path?ts.createSourceFile(p,'export {};',ts.ScriptTarget.Latest,true):get(p,...args);
    const program=ts.createProgram([path],options,host),checker=program.getTypeChecker(),source=program.getSourceFile(path);
    standard=new Map(checker.getSymbolsInScope(source,ts.SymbolFlags.Value|ts.SymbolFlags.Type)
      .filter(s=>s.declarations?.length&&s.declarations.every(d=>program.isSourceFileDefaultLibrary(d.getSourceFile())))
      .map(s=>[s.name,s.flags]));
  }
  return !!(standard.get(name)&space);
}
