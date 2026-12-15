import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import test from 'node:test';
import {gunzipSync} from 'node:zlib';
import ts from 'typescript';
import {qualifiedTypeNamespaces} from './client-qualified-namespaces.mjs';

const parse=(p,s)=>ts.createSourceFile(p,s,ts.ScriptTarget.ES2022,true);
const blob=b=>createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');
const root=resolve('.'),path='example.ts';
function build(source,extra={}) {
  const files=new Map([[join(root,path),source],...Object.entries(extra).map(([p,s])=>[join(root,p),s])]);
  const options={module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,target:ts.ScriptTarget.ES2022,
    strict:true,types:[],declaration:true,emitDeclarationOnly:true,skipLibCheck:true};
  const host=ts.createCompilerHost(options),fallback=host.getSourceFile.bind(host),exists=host.fileExists.bind(host);
  host.fileExists=p=>files.has(p)||exists(p);
  host.getSourceFile=(p,...args)=>files.has(p)?parse(p,files.get(p)):fallback(p,...args);
  const program=ts.createProgram([...files.keys()],options,host),diagnostics=ts.getPreEmitDiagnostics(program);
  assert.equal(diagnostics.length,0,diagnostics.map(d=>ts.flattenDiagnosticMessageText(d.messageText,'\n')).join('\n'));
  let declaration;
  program.emit(undefined,(p,s)=>{if(p.endsWith('example.d.ts'))declaration=s;});
  const raw=Buffer.from(source),project={path,sourceBlob:blob(raw),declaration},tree=parse('public.d.ts',declaration);
  return {project,tree,program,raw,ok:()=>[...qualifiedTypeNamespaces(path,raw,tree,project)].map(n=>n.name.text)};
}

test('an erased exported namespace retains its qualified type and the same named and default class',()=>{
  const f=build(`
    export namespace Builder {export interface Config {id: string} export type Mode = "a" | "b"}
    export class Builder {private key=0; constructor(readonly config:Builder.Config) {}}
    export default Builder;
  `,{'consumer.ts':`import Build,{Builder} from "./example.js";
    const c:Builder.Config={id:"x"}; const v:Build=new Builder(c);
    const w:Builder=new Build(v.config); export const read:Build.Mode="a";`});
  assert.deepEqual(f.ok(),['Builder']);
  const checker=f.program.getTypeChecker(),owner=checker.getSymbolAtLocation(f.program.getSourceFile(join(root,path)));
  const exports=new Map(checker.getExportsOfModule(owner).map(v=>[v.name,v]));
  assert.equal(checker.getAliasedSymbol(exports.get('default')),exports.get('Builder'));
  assert.equal(exports.get('Builder').exports.get('Config').declarations.length,1);
});

test('pure named namespaces work without a value, while value namespaces and global augmentation remain distinct',()=>{
  const f=build(`export namespace Types {export interface Flags{ready:boolean}}
    export namespace Runtime {export const counter=3;export interface Options{}}
    declare global {interface QualifiedNamespaceFixture{active:boolean}}`);
  assert.deepEqual(f.ok(),['Types']);
  const different=parse('public.d.ts',f.project.declaration.replace('ready: boolean','ready: number'));
  assert.equal(qualifiedTypeNamespaces(path,f.raw,different,f.project).size,0);
  assert.equal(qualifiedTypeNamespaces(path,Buffer.from(f.raw+' '),f.tree,f.project).size,0);
  assert.equal(qualifiedTypeNamespaces(path,f.raw,f.tree,undefined).size,0);
});

test('namespace-local hidden declarations or class ownership changes cannot be advertised as public bindings',()=>{
  const f=build(`export namespace Api {
    interface Private {n:number}
    export interface Config {value:Private}
  }
  export class Api {}`);
  assert.deepEqual(f.ok(),[]);
  const b=build('export namespace Api {export type Value=string} export class Api {}');
  const wrong=parse('public.d.ts',b.project.declaration.replace(/export declare class Api\s*\{\s*\}/,'export declare function Api(): void;'));
  assert.equal(qualifiedTypeNamespaces(path,b.raw,wrong,b.project).size,0);
});

test('pinned Loader has two erased interfaces, a common exported constructor and a browser-only value surface',()=>{
  const p='vendor/loader/src/index.ts',m=JSON.parse(readFileSync(join(root,'upstream/translated.json')));
  const config=m.originalProjectBuild.typeInputs,encoded=readFileSync(join(root,config.target));
  assert.equal(createHash('sha256').update(encoded).digest('hex'),config.hash);
  const projects=JSON.parse(gunzipSync(encoded)).projects;
  const proof=projects.find(r=>r.path===p),raw=readFileSync(join(root,'upstream/adapters',p));
  assert.ok(proof);
  const tree=parse('original.d.ts',proof.declaration), ns=[...qualifiedTypeNamespaces(p,raw,tree,proof)];
  assert.deepEqual(ns.map(n=>n.name.text),['Loader']);
  assert.deepEqual(ns[0].body.statements.map(s=>[s.name.text,s.members[0].name.text,!!s.members[0].questionToken,s.members[0].type.getText(tree)]),
    [['Config','baseUrl',true,'string'],['Intercept','await',true,'boolean']]);
  const cls=tree.statements.find(ts.isClassDeclaration);
  assert.equal(cls.name.text,'Loader');
  assert.equal(cls.members.find(ts.isConstructorDeclaration).parameters[1].type.getText(tree),'Loader.Config');
  assert.equal(cls.members.find(m=>m.name?.getText(tree)==='[Service.metadata]').type.getText(tree),'Loader.Intercept');
  const browser=parse('browser.js',readFileSync(join(root,'app/src/ported/vendor/loader/src/index.js'),'utf8'));
  assert.ok(browser.statements.some(s=>ts.isClassDeclaration(s)&&s.name.text==='Loader'&&s.modifiers.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)));
  assert.ok(browser.statements.some(s=>ts.isExportAssignment(s)&&s.expression.getText(browser)==='Loader'));
  assert.ok(!browser.statements.some(s=>s.moduleSpecifier?.text?.endsWith('/internal.js')));
  assert.ok(tree.statements.some(s=>ts.isExportDeclaration(s)&&s.moduleSpecifier?.text==='./internal.ts'));
  const internal=projects.find(r=>r.path==='vendor/loader/src/internal.ts');
  assert.match(internal.declaration,/from ['"]node:module['"]/);
  assert.match(internal.declaration,/namespace ModuleLoader\s*\{[\s\S]*function fromInternal\(/);
});
