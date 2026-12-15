import ts from 'typescript';
import {posix} from 'node:path';
import {createHash} from 'node:crypto';

const prefix='/rendered-types/';
const sha=s=>createHash('sha256').update(s).digest('hex');
export const unsupportedRender=Symbol('outside the structured text subset');
export function need(v){if(!v)throw unsupportedRender;return v;}
export const simple=n=>n&&ts.isIdentifier(n)&&/^[a-zA-Z_][\w]*$/.test(n.text);
const scalar=t=>t.flags&ts.TypeFlags.StringLike?'string':t.flags&ts.TypeFlags.NumberLike?'number':undefined;

// Resolve the exact virtual .d.ts files emitted by the upstream Host solution.
// Bare names follow that importing file's per-package compiled declaration edge.
export function renderedSignatures(host,paths,publicTypes){
  const origins=new Map(),source=new Map(),owners=new Map(publicTypes.map(r=>[r.path,r]));
  for(const r of host)for(const p of r.emittedPaths??[]){
    if(!origins.has(p))origins.set(p,r);else if(origins.get(p)?.path!==r.path)origins.set(p,null);
    if(r.emittedPaths.length===1)source.set(r.path,p);
  }
  const options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,strict:true,skipLibCheck:true,types:[]};
  const loader=ts.createCompilerHost(options),lib=loader.getSourceFile.bind(loader);
  loader.getSourceFile=(name,...args)=>{
    if(!name.startsWith(prefix))return lib(name,...args);
    const r=origins.get(name.slice(prefix.length));return r&&ts.createSourceFile(name,r.declaration,ts.ScriptTarget.ES2024,true);
  };
  loader.resolveModuleNames=(names,parent)=>names.map(spec=>{
    if(!parent.startsWith(prefix))return;
    const p=parent.slice(prefix.length),scope=origins.get(p)?.externalScopes?.[spec];
    let dest;
    if(spec.startsWith('.'))dest=posix.join(posix.dirname(p),spec.replace(/\.(?:js|ts)$/,'.d.ts'));
    else if(scope?.internal&&origins.get(scope.internal)&&sha(origins.get(scope.internal).declaration)===scope.declarationHash)dest=scope.internal;
    if(dest&&origins.get(dest))return {resolvedFileName:prefix+dest,extension:ts.Extension.Dts};
  });
  const roots=[...paths].map(p=>source.get(p)).filter(Boolean);
  const program=ts.createProgram(roots.map(p=>prefix+p),options,loader),checker=program.getTypeChecker();
  function origin(n){
    const sym=need(checker.getSymbolAtLocation(n));const actual=sym.flags&ts.SymbolFlags.Alias?checker.getAliasedSymbol(sym):sym;
    need(actual.declarations?.length===1);
    const d=actual.declarations[0],r=need(origins.get(d.getSourceFile().fileName.slice(prefix.length)));
    return {path:r.path,name:actual.name,blob:r.sourceBlob};
  }
  function ref(t){need(t&&ts.isTypeReferenceNode(t)&&simple(t.typeName)&&!t.typeArguments);return origin(t.typeName);}
  return (path,fn)=>{
    const file=need(program.getSourceFile(prefix+source.get(path))),f=file.statements.filter(s=>ts.isFunctionDeclaration(s)&&s.name?.text===fn.name.text);
    need(f.length===1&&file.statements.every(s=>ts.isImportDeclaration(s)||s===f[0]));
    const d=f[0];need(d.parameters.length===fn.parameters.length&&d.type&&ts.isArrayTypeNode(d.type));
    const result=ref(d.type.elementType), t=checker.getTypeAtLocation(d.type.elementType),variants=[];
    for(const v of t.isUnion()?t.types:[t]){
      if(!(v.flags&ts.TypeFlags.Object))continue;
      const props=checker.getPropertiesOfType(v),fields=[];
      if(!props.length||props.some(p=>p.flags&ts.SymbolFlags.Optional||!p.valueDeclaration||!ts.isPropertySignature(p.valueDeclaration)))continue;
      for(const p of props){
        const type=checker.getTypeOfSymbolAtLocation(p,p.valueDeclaration);
        if(type.flags&ts.TypeFlags.StringLiteral)fields.push({key:p.name,literal:type.value});
        else if(type.flags&ts.TypeFlags.String)fields.push({key:p.name});
      }
      if(fields.length===props.length)variants.push(fields);
    }
    need(variants.length);
    const params=d.parameters.map((p,i)=>{
      const a=fn.parameters[i];need(simple(p.name)&&p.name.text===a.name.text&&!!p.questionToken===!!a.questionToken&&
        p.type?.getText(file)===a.type?.getText(fn.getSourceFile()));
      const type=p.type.kind===ts.SyntaxKind.StringKeyword?'string':p.type.kind===ts.SyntaxKind.NumberKeyword?'number':undefined;
      if(type){need(!p.questionToken||type==='string');return {name:p.name.text,type:p.questionToken?'optional-string':type};}
      const o=ref(p.type),owner=need(owners.get(o.path));need(owner.gitBlob===o.blob&&!p.questionToken);
      const record=need(owner.types.find(t=>t.name===o.name&&t.publicDeclaration&&t.shape==='record'));
      need(record.rust==='crate::public_types::'+owner.module+'::T_'+record.name);
      const recordType=checker.getTypeAtLocation(p.type),fields=[];
      for(const field of record.fields){
        if(field.optional||!/^f_[a-zA-Z0-9_]+$/.test(field.id))continue;
        const member=checker.getPropertyOfType(recordType,field.name);
        if(!member?.valueDeclaration||member.flags&ts.SymbolFlags.Optional||!ts.isPropertySignature(member.valueDeclaration))continue;
        const domain=scalar(checker.getTypeOfSymbolAtLocation(member,member.valueDeclaration));
        if(domain==='string'&&field.rust==='crate::wire::WireText'||domain==='number'&&field.rust==='f64')fields.push({name:field.name,id:field.id,domain});
      }
      return {name:p.name.text,type:'render-record',owner:o,rust:record.rust,fields};
    });
    return {result,variants,params,fn:fn.name.text,returnType:d.type.getText(file)};
  };
}
