import ts from 'typescript';
import {createHash} from 'node:crypto';
import {binding,preloadChecker} from './electron-forwarding-shape.mjs';
import {wireModuleId} from './wire-catalog.mjs';

export const nativePathTarget='runtime/src/node_path/generated.rs';
export const profilePathSource='packages/boot/app-boot/src/profile.ts';
const categories=/^packages\/(?:boot\/(?:app-boot|config-editor|plugin-manager)|util\/(?:home-paths|official-bundles|package-manifest)|session\/(?:session-persistence-jsonl|session-persistence-sqlite)|core\/(?:session|workspace)|storage\/[^/]+)\/src\//;
export function nativePathInput(path){return categories.test(path)&&path.endsWith('.ts')&&!path.endsWith('.d.ts');}
const blob=raw=>createHash('sha1').update('blob '+raw.length+'\0').update(raw).digest('hex');
const rustName=s=>s.replace(/[^a-zA-Z0-9_]/g,'_');
const units=s=>Array.from({length:s.length},(_,i)=>s.charCodeAt(i));
const named=n=>n&&ts.isIdentifier(n)?n.text:undefined;
const stringType=t=>!!(t.flags&ts.TypeFlags.StringLike)||t.isUnion()&&t.types.every(stringType);

function sitesOf(file,checker){
  const imports=new Set();
  for(const s of file.statements){
    if(!ts.isImportDeclaration(s)||s.moduleSpecifier.text!=='node:path'||s.attributes||s.importClause?.isTypeOnly)continue;
    const b=s.importClause?.namedBindings;
    if(b&&ts.isNamedImports(b))for(const e of b.elements)if(!e.isTypeOnly&&(e.propertyName??e.name).text==='join')imports.add(e);
  }
  const rows=[];
  function visit(n,owner){
    if(ts.isFunctionLike(n)){
      owner=named(n.name)??(ts.isVariableDeclaration(n.parent)?named(n.parent.name):undefined)??owner;
    }
    if(owner&&ts.isCallExpression(n)&&!n.questionDotToken&&ts.isIdentifier(n.expression)&&imports.has(binding(n.expression,checker))){
      const parts=[],params=[];
      for(const arg of n.arguments){
        if(ts.isStringLiteralLike(arg)){parts.push({text:arg.text});continue;}
        const decl=ts.isIdentifier(arg)&&binding(arg,checker);
        if(decl&&ts.isVariableDeclaration(decl)&&decl.parent.flags&ts.NodeFlags.Const&&decl.parent.parent.parent===file&&
            decl.initializer&&ts.isStringLiteralLike(decl.initializer)&&decl.end<n.getStart()){
          parts.push({text:decl.initializer.text,constant:[decl.name.text,decl.getStart(),decl.end]});continue;
        }
        if(!stringType(checker.getTypeAtLocation(arg))||ts.isSpreadElement(arg))break;
        parts.push({param:params.length});params.push({expression:arg.getText(),range:[arg.getStart(),arg.end]});
      }
      if(parts.length===n.arguments.length){
        const parent=n.parent;
        const slot=ts.isVariableDeclaration(parent)&&ts.isIdentifier(parent.name)?parent.name.text:ts.isReturnStatement(parent)?'returned':'expression';
        const label=rustName(owner)+'_'+rustName(slot);
        rows.push({owner,slot,range:[n.getStart(),n.end],name:label+'_'+n.getStart(),params,parts});
      }
    }
    ts.forEachChild(n,child=>visit(child,owner));
  }
  if(imports.size)visit(file);
  return rows;
}

const mounts=[
  ['resolveProfileDir','returned','profile_directory',['home','name']],
  ['initProfile','manifestPath','profile_manifest',['dir']],
  ['initProfile','patchPath','profile_patch',['dir']],
  ['initProfile','workspacePath','profile_workspace',['dir']],
];

export function nativePathCalls(sources,projects,{requireMounts=true}={}){
  const originals=new Map(projects.map(r=>[r.path,r])),files=new Map(),inputs=[];
  for(const [path,raw] of [...sources].sort(([a],[b])=>a<b?-1:a>b?1:0)){
    if(!nativePathInput(path)||!originals.has(path))continue;
    const bytes=Buffer.from(raw),id=blob(bytes),original=originals.get(path);
    if(original.sourceBlob!==id)throw Error('Original path call bytes differ: '+path);
    const source='upstream/native-path/'+path;
    inputs.push({path,source,gitBlob:id,project:original.project});
    if(!raw.includes('node:path'))continue;
    const file=ts.createSourceFile(path,bytes.toString(),ts.ScriptTarget.Latest,true);
    if(file.parseDiagnostics.length)throw Error('Invalid path call source: '+path);
    files.set(path,file);
  }
  const checker=preloadChecker(files,{strict:true}),rows=[],lines=['// Generated from the pinned node:path calls in profile and storage modules.','#![allow(non_snake_case)]'];
  const dispatch=[];
  for(const [path,file] of files){
    const sites=sitesOf(file,checker);if(!sites.length)continue;
    const module=wireModuleId(path);rows.push({path,module,sites});
    lines.push('pub mod '+module+' {','    use super::super::Flavor;');
    for(const s of sites){
      const args=s.params.map((_,i)=>'p'+i+': &[u16]');
      const parts=s.parts.map(x=>x.param===undefined?'&['+units(x.text).join(', ')+']':'p'+x.param);
      lines.push('    pub fn '+s.name+'('+['flavor: Flavor',...args].join(', ')+') -> Vec<u16> {',
        '        flavor.join(&['+parts.join(', ')+'])','    }');
      const argsCall=s.params.map((_,i)=>'args['+i+']');
      dispatch.push('        ('+JSON.stringify(path+'#'+s.name)+', '+args.length+') => Some('+module+'::'+s.name+'('+['flavor',...argsCall].join(', ')+')),');
    }
    lines.push('}');
  }
  const mounted=[];
  for(const [owner,slot,name,params] of mounts){
    const module=rows.find(r=>r.path===profilePathSource),sites=module?.sites.filter(s=>s.owner===owner&&s.slot===slot)??[];
    if(sites.length!==1||JSON.stringify(sites[0].params.map(p=>p.expression))!==JSON.stringify(params)){
      if(requireMounts)throw Error('Profile path call binding changed: '+owner+' '+slot);continue;
    }
    lines.push('pub use '+module.module+'::'+sites[0].name+' as '+name+';');
    mounted.push({owner,slot,name,site:sites[0].name,path:profilePathSource});
  }
  lines.push('pub fn invoke(key: &str, flavor: super::Flavor, args: &[&[u16]]) -> Option<Vec<u16>> {','    match (key, args.len()) {',
    ...dispatch,'        _ => None,','    }','}');
  return {rows,inputs,mounted,code:lines.join('\n')+'\n',coverage:{candidates:inputs.length,pathImports:files.size,modules:rows.length,expressions:dispatch.length,mounted:mounted.length}};
}
