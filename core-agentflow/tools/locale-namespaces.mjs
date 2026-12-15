import ts from 'typescript';
import {clientDeclaration} from './client-values.mjs';
import {posix} from 'node:path';

const slots='@deepseek-ai/dsh-client-ui-slots/client';
const primitives='@deepseek-ai/dsh-client-ui-primitives/client';
export const slotOwner='packages/client/ui-slots/src/client/index.ts';
export const localeOwner='packages/client/locale/src/client/index.ts';
const labelsOwner='packages/client/ui-primitives/src/client/settings-form/SettingsForm.tsx';
const settingsOwner='packages/client/locale/src/locale-settings.ts';
const formOwner='packages/client/ui-settings/src/client/config-form-types.ts';
const runtimeTarget='app/src/product-locale.d.ts';
const primitiveIndex='packages/client/ui-primitives/src/client/index.ts';
export const localeBaseTypeTarget='app/src/ported/packages/client/ui-slots/src/client/locale-types.d.ts';
const baseTarget=localeBaseTypeTarget;
const labelsTarget='app/src/ported/packages/client/ui-primitives/src/client/settings-form/labels.d.ts';
const contracts=['LocaleNamespaceMap','Translate','CommonKeyOf','LocaleKeysOf','TranslateNS','LocaleDictOf','PropsLocale'];

function relative(from,to) {
  const path=posix.relative(posix.dirname(from),to.replace(/\.d\.ts$/,'.js'));
  return path.startsWith('.')?path:'./'+path;
}
function tree(path,bytes) {
  return ts.createSourceFile(path,bytes.toString(),ts.ScriptTarget.Latest,true,
    path.endsWith('.tsx')?ts.ScriptKind.TSX:ts.ScriptKind.TS);
}
function publicTypes(file,names) {
  return names.map(name=>{
    const d=file.statements.find(n=>n.name?.text===name && (ts.isInterfaceDeclaration(n)||ts.isTypeAliasDeclaration(n)) &&
      n.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword));
    if(!d) throw Error('Missing public locale type '+file.fileName+' '+name);
    return d.getText(file);
  }).join('\n')+'\n';
}
// Emit only the public methods implemented by the browser adapter. The context
// and preference form expose the capabilities this implementation consumes.
function runtimeDeclaration(read,requires) {
  const original=read(localeOwner), settings=read(settingsOwner), form=read(formOwner);
  const ownerSidecar='app/src/ported/'+localeOwner.replace(/\.ts$/,'.locale.d.ts');
  const bootstrap='app/src/ported/packages/client/locale/src/client/bootstrap.ts';
  const textType=publicTypes(read('packages/util/package-manifest/src/types.ts'),['LocalizedText']).replace(/^export /,'');
  requires.add(bootstrap);
  const runtime=original.statements.find(n=>ts.isClassDeclaration(n) && n.name?.text==='LocaleRuntime');
  const ids=settings.statements.filter(ts.isVariableStatement).flatMap(n=>[...n.declarationList.declarations]).find(n=>n.name.getText(settings)==='LOCALE_IDS')?.initializer;
  const list=ids && ts.isAsExpression(ids) && ids.type.getText(settings)==='const' && ids.expression;
  if(!runtime || !list || !ts.isArrayLiteralExpression(list) || !list.elements.every(ts.isStringLiteral)) throw Error('Unsupported locale class or built-in locale list');
  const methods=[];
  for(const member of runtime.members) {
    if(member.modifiers?.some(m=>m.kind===ts.SyntaxKind.PrivateKeyword || m.kind===ts.SyntaxKind.ProtectedKeyword)) continue;
    if(ts.isConstructorDeclaration(member)) {
      const params=member.parameters.map(p=>p.getText(original).replace(/^private readonly /,''));
      methods.push('  constructor('+params.join(', ')+');');
    } else if(ts.isMethodDeclaration(member)) {
      if(member.body && runtime.members.some(n=>ts.isMethodDeclaration(n) && n.name.getText(original)===member.name.getText(original) && !n.body)) continue;
      const signature=original.text.slice(member.getStart(original),member.body?.getStart(original)??member.end).trim().replace(/;$/,'');
      methods.push('  '+signature+';');
    } else throw Error('Unreviewed public locale class member');
  }
  function formMember(owner,name) {
    const iface=form.statements.find(n=>ts.isInterfaceDeclaration(n) && n.name.text===owner);
    const member=iface?.members.find(n=>n.name?.getText(form)===name);
    if(!member) throw Error('Missing locale host member '+name);
    return member.getText(form).replace(/;$/,'')+';';
  }
  const slotRef=JSON.stringify(relative(runtimeTarget,baseTarget));
  const constant=name=>{
    const d=original.statements.filter(ts.isVariableStatement).flatMap(n=>[...n.declarationList.declarations]).find(n=>n.name.getText(original)===name);
    if(!d || !ts.isStringLiteral(d.initializer)) throw Error('Missing locale constant '+name);
    return 'export declare const '+name+': '+(d.type?.getText(original)??JSON.stringify(d.initializer.text))+';';
  };
  return [
    'import type {} from '+JSON.stringify(relative(runtimeTarget,ownerSidecar))+';',
    'import type { LocaleBootstrap } from '+JSON.stringify(relative(runtimeTarget,bootstrap))+';',
    textType,
    'import type { LocaleDictOf, LocaleNamespaceMap, Translate, TranslateNS } from '+slotRef+';',
    'export type { Translate, TranslateNS } from '+slotRef+';',
    'declare const LOCALE_IDS: readonly ['+list.elements.map(n=>JSON.stringify(n.text)).join(', ')+'];',
    publicTypes(settings,['BuiltInLocaleId','LocaleId','LocaleSettings']),
    publicTypes(original,['LocaleDict','LanguageRegistration','LocaleDefinition','LocaleSnapshot']),
    'interface ConfigFormSnapshot<T> { '+formMember('ConfigFormSnapshot','value')+' }',
    'interface ConfigForm<T> { '+['getSnapshot','subscribe','set'].map(n=>formMember('ConfigForm',n)).join(' ')+' }',
    "interface ClientContext { effect(install: () => () => void, label: string): unknown; emit(event: 'locale/change', snapshot: LocaleSnapshot): unknown; }",
    "interface DesktopLocaleContext extends ClientContext { provide(name: 'locale', locale: LocaleRuntime): unknown; }",
    ...['FALLBACK_LOCALE','COMMON_NS','SETTINGS_NS'].map(constant),
    'export declare class LocaleRuntime {',...methods,'}',
    'export declare function installProductLocale(ctx: DesktopLocaleContext, bootstrap?: LocaleBootstrap): LocaleRuntime;',''
  ].join('\n');
}
function augmentation(file) {
  const blocks=file.statements.filter(n=>ts.isModuleDeclaration(n) && n.name.text===slots &&
    n.modifiers?.some(m=>m.kind===ts.SyntaxKind.DeclareKeyword) && ts.isModuleBlock(n.body));
  return blocks.flatMap(n=>n.body.statements.filter(m=>ts.isInterfaceDeclaration(m) && m.name.text==='LocaleNamespaceMap'));
}
function imported(file) {
  const names=new Map();
  for(const d of file.statements.filter(ts.isImportDeclaration)) {
    const list=d.importClause?.namedBindings;
    if(list && ts.isNamedImports(list)) for(const item of list.elements)
      names.set(item.name.text,{spec:d.moduleSpecifier.text,name:(item.propertyName??item.name).text});
  }
  return names;
}

// The checker emits declarations for the real dictionary sources. Both code and
// module augmentations resolve against the exact same relocated module IDs.
function emitDictionaries(sourceFiles,generated,output,requires) {
  const root='/locale-port/';
  const options={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,
    lib:['lib.es2024.d.ts','lib.dom.d.ts','lib.dom.iterable.d.ts','lib.esnext.disposable.d.ts'],types:[],
    strict:true,noUncheckedIndexedAccess:true,exactOptionalPropertyTypes:true,declaration:true,emitDeclarationOnly:true,
    allowImportingTsExtensions:true,skipLibCheck:false,removeComments:true};
  const host=ts.createCompilerHost(options),getFile=host.getSourceFile.bind(host);
  const has=p=>sourceFiles.has(p)||generated.has(p)||output.has(p);
  host.getSourceFile=(p,...args)=>{
    if(!p.startsWith(root)) return getFile(p,...args);
    const key=p.slice(root.length),data=sourceFiles.get(key)??generated.get(key)??output.get(key);
    if(data===undefined) return;
    if(!sourceFiles.has(key)&&!generated.has(key)) requires.add(key);
    return tree(p,data);
  };
  host.resolveModuleNames=(names,importer)=>names.map(spec=>{
    if(!spec.startsWith('.')||!importer.startsWith(root)) return;
    const path=posix.join(posix.dirname(importer.slice(root.length)),spec);
    const choices=path.endsWith('.js')?[path.slice(0,-3)+'.ts',path.slice(0,-3)+'.d.ts']:[path];
    const target=choices.find(has);
    if(target) return {resolvedFileName:root+target,extension:target.endsWith('.d.ts')?ts.Extension.Dts:ts.Extension.Ts};
  });
  const program=ts.createProgram([...sourceFiles.keys(),...generated.keys()].map(p=>root+p),options,host);
  const diagnostics=ts.getPreEmitDiagnostics(program).filter(d=>d.category===ts.DiagnosticCategory.Error);
  if(diagnostics.length) throw Error(ts.formatDiagnostics(diagnostics,{getCanonicalFileName:x=>x,getCurrentDirectory:()=>root,getNewLine:()=>'\n'}));
  for(const p of sourceFiles.keys()){
    let text;
    const result=program.emit(program.getSourceFile(root+p),(file,bytes)=>{if(file.endsWith('.d.ts')) text=bytes;},undefined,true);
    if(!text || result.emitSkipped) throw Error('Cannot emit dictionary declarations '+p);
    generated.set(p.replace(/\.ts$/,'.d.ts'),text);
  }
}

export const localePackageImports=['@deepseek-ai/dsh-commands/builtin','@deepseek-ai/dsh-agent-preset-registry/display','@deepseek-ai/dsh-agent-preset-registry/types'];

export function localeNamespaces(sources,output,implementations,packageSources={}) {
  const generated=new Map(), inputs=new Set(), requires=new Set(), modules=[], owners=[], pending=[];
  const read=path=>{inputs.add(path);return tree(path,sources.get(path));};
  const slotFile=read(slotOwner);
  generated.set(baseTarget,publicTypes(slotFile,contracts));
  const primitiveFile=read(primitiveIndex);
  if(!primitiveFile.statements.some(n=>ts.isExportDeclaration(n) && n.moduleSpecifier?.text==='./settings-form/SettingsForm.tsx' &&
    n.exportClause && ts.isNamedExports(n.exportClause) && n.exportClause.elements.some(e=>!e.propertyName && e.name.text==='SettingsFormLabels')))
    throw Error('Missing public settings form labels');
  generated.set(labelsTarget,publicTypes(read(labelsOwner),['SettingsFormLabels']));
  const runtime=new Map(implementations.map(r=>[r.path,r.target]));
  const sourceFiles=new Map();
  const projected=new Map();
  function packageType(spec) {
    const path=packageSources[spec];
    if(!path) return;
    if(projected.has(path)) return projected.get(path);
    const base='app/src/client-modules/'+path.replace(/\.ts$/,'');
    const existing=[base+'.d.ts','app/src/ported/'+path,'app/src/client-types/'+path.replace(/\.ts$/,'.d.ts')].find(p=>output.has(p));
    if(existing) { requires.add(existing);return existing; }
    const file=read(path);
    let target;
    if(spec===localePackageImports[0]) {
      // Only the spelling table participates in the dictionary. Keep the
      // command dispatcher's other exports out of this partial declaration.
      const names=['BUILTINS','BuiltinCommandName','builtinCommandTokens'];
      const rows=names.map(name=>file.statements.find(n=>(ts.isVariableStatement(n)?n.declarationList.declarations[0]?.name:n.name)?.getText(file)===name));
      if(!rows.every(Boolean)) throw Error('Missing built-in command vocabulary');
      target=base+'.dictionary-keys.d.ts';
      sourceFiles.set(target.replace(/\.d\.ts$/,'.ts'),rows.map(n=>n.getText(file)).join('\n'));
    } else if(spec===localePackageImports[2]) {
      target=base+'.display-types.d.ts';
      generated.set(target,publicTypes(file,['BuiltInPresetCopyKey','PresetDisplaySource','PresetDisplayText']));
    } else if(spec===localePackageImports[1]) {
      const types=packageType(localePackageImports[2]);
      const declaration=clientDeclaration(path,file.text);
      if(!types || !declaration || !declaration.includes("from './types.ts'")) throw Error('Missing preset display types');
      target=base+'.d.ts';
      generated.set(target,declaration.replace("from './types.ts'",'from '+JSON.stringify(relative(target,types))));
    } else throw Error('Unsupported package type '+spec);
    projected.set(path,target);
    return target;
  }
  function typedDependency(spec,path) {
    if(spec===slots) return baseTarget;
    if(spec===primitives) return labelsTarget;
    if(!spec.startsWith('.')) return packageType(spec);
    const original=posix.join(posix.dirname(path),spec);
    const typed=runtime.get(original);
    if(typed) return typed;
    for(const target of ['app/src/ported/'+original,'app/src/client-modules/'+original.replace(/\.ts$/,'.d.ts'),
        'app/src/client-types/'+original.replace(/\.ts$/,'.d.ts')]) {
      if(output.has(target)){ requires.add(target);return target; }
    }
  }

  for(const {path,target} of implementations){
    const file=read(path),edits=[];
    function visit(n) {
      let spec;
      if(ts.isImportDeclaration(n)||ts.isExportDeclaration(n)) spec=n.moduleSpecifier;
      if(ts.isImportTypeNode(n)) spec=n.argument.literal;
      if(ts.isModuleDeclaration(n)) {
        if(n.name.text!==slots || !ts.isModuleBlock(n.body) || !n.body.statements.every(x=>ts.isInterfaceDeclaration(x) && x.name.text==='LocaleNamespaceMap'))
          throw Error('Unsupported dictionary augmentation '+path);
        spec=n.name;
      }
      if(spec) {
        const dest=typedDependency(spec.text,path);
        if(!dest) throw Error('Unresolved dictionary dependency '+path+' '+spec.text);
        edits.push([spec.getStart(file),spec.end,JSON.stringify(relative(target,dest))]);
      }
      ts.forEachChild(n,visit);
    }
    visit(file);
    let text=file.text;
    for(const [start,end,replace] of edits.reverse()) text=text.slice(0,start)+replace+text.slice(end);
    sourceFiles.set(target.replace(/\.js$/,'.ts'),text);
    modules.push({path,target,declaration:target.replace(/\.js$/,'.d.ts')});
  }

  // A plugin entry may publish a namespace whose keys belong to another
  // module. Project only the merge; its other services still need their ports.
  for(const [path,bytes] of sources) {
    if(!bytes.includes('interface LocaleNamespaceMap') || path===slotOwner) continue;
    const file=tree(path,bytes), interfaces=augmentation(file);
    if(!interfaces.length) continue;
    inputs.add(path);
    const complete=runtime.get(path);
    const target=complete?complete.replace(/\.js$/,'.d.ts'):'app/src/ported/'+path.replace(/\.tsx?$/,'.locale.d.ts');
    const bindings=imported(file),members=[],names=[];
    function typeRef(spec,name,query=false) {
      const dest=typedDependency(spec,path);
      if(!dest) return;
      return (query?'typeof ':'')+'import('+JSON.stringify(relative(target,dest))+').'+name;
    }
    function keyType(n,seen=new Set()) {
      if(ts.isLiteralTypeNode(n) && ts.isStringLiteral(n.literal)) return JSON.stringify(n.literal.text);
      if(ts.isUnionTypeNode(n)) {
        const parts=n.types.map(t=>keyType(t,seen));
        if(parts.every(Boolean)) return parts.join(' | ');
      }
      if(ts.isImportTypeNode(n) && ts.isLiteralTypeNode(n.argument) && n.qualifier && ts.isIdentifier(n.qualifier)) return typeRef(n.argument.literal.text,n.qualifier.text);
      if(ts.isTypeOperatorNode(n) && n.operator===ts.SyntaxKind.KeyOfKeyword && ts.isTypeQueryNode(n.type)){
        const binding=bindings.get(n.type.exprName.getText(file));
        const mapped=binding && typeRef(binding.spec,binding.name,true);
        if(mapped) return 'keyof '+mapped;
      }
      if(ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName)&&!n.typeArguments){
        const name=n.typeName.text, binding=bindings.get(name);
        if(binding) return typeRef(binding.spec,binding.name);
        const alias=file.statements.find(d=>ts.isTypeAliasDeclaration(d)&&d.name.text===name);
        if(alias&&!seen.has(name)) return keyType(alias.type,new Set([...seen,name]));
      }
    }
    for(const iface of interfaces) for(const member of iface.members){
      if(!ts.isPropertySignature(member)||member.questionToken||!member.type) throw Error('Unreviewed namespace member '+path);
      let name=member.name.text;
      if(ts.isComputedPropertyName(member.name)){
        const id=member.name.expression.getText(file);
        const value=file.statements.filter(ts.isVariableStatement).flatMap(d=>[...d.declarationList.declarations]).find(d=>d.name.getText(file)===id)?.initializer;
        if(value && ts.isStringLiteral(value)) name=value.text;
      }
      if(!name) throw Error('Unknown namespace name '+path);
      names.push(name);
      if(!complete) {
        const type=keyType(member.type);
        if(type) members.push('    '+JSON.stringify(name)+': '+type+';');
      }
    }
    if(!complete && members.length!==names.length) {pending.push({path,names});continue;}
    if(!complete) {
      const ref=JSON.stringify(relative(target,baseTarget));
      generated.set(target,'import type {} from '+ref+';\ndeclare module '+ref+' {\n  interface LocaleNamespaceMap {\n'+members.join('\n')+'\n  }\n}\n');
    }
    owners.push({path,target,names});
  }
  generated.set(runtimeTarget,runtimeDeclaration(read,requires));
  owners.sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);
  pending.sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);
  emitDictionaries(sourceFiles,generated,output,requires);
  return {generated,inputs:[...inputs],requires:[...requires],modules,owners,pending,baseTarget,labelsTarget,runtimeTarget,projected:[...projected].map(([path,target])=>({path,target}))};
}
