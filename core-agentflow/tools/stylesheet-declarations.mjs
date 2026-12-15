import ts from 'typescript';
import {createHash} from 'node:crypto';
import {posix} from 'node:path';

const virtualRoot='/pinned';
const blob=bytes=>createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');
const classTypes=new Map([['Record<string,string>','classes'],['Readonly<Record<string,string>>','readonly-classes']]);
const configName=/^tsconfig(?:\.[^/]+)?\.json$/;
export const styleConfigInput=path=>configName.test(posix.basename(path))&&
  (!path.includes('/')||/^(?:apps\/[^/]+|packages\/[^/]+\/[^/]+)\/tsconfig[^/]*\.json$/.test(path));

function wildcardTypes(path,bytes){
  const file=ts.createSourceFile(path,bytes.toString(),ts.ScriptTarget.Latest,true);
  if(!file.isDeclarationFile||file.parseDiagnostics.length||ts.isExternalModule(file)||file.referencedFiles.length||
      file.typeReferenceDirectives.length||file.libReferenceDirectives.length||file.hasNoDefaultLib)return;
  const rules=[];
  for(const s of file.statements){
    if(!ts.isModuleDeclaration(s)||!ts.isStringLiteral(s.name)||s.modifiers?.length!==1||s.modifiers[0].kind!==ts.SyntaxKind.DeclareKeyword)return;
    const pattern=s.name.text;
    if(rules.some(r=>r.pattern===pattern))return;
    if(pattern==='*.css'&&!s.body){rules.push({pattern,shape:'ambient'});continue;}
    if(!['*.module.css','*.css?inline'].includes(pattern)||!s.body||!ts.isModuleBlock(s.body)||s.body.statements.length!==2)return;
    const [statement,exp]=s.body.statements;
    if(!ts.isVariableStatement(statement)||statement.modifiers?.length||!(statement.declarationList.flags&ts.NodeFlags.Const)||
        statement.declarationList.declarations.length!==1||!ts.isExportAssignment(exp)||exp.isExportEquals||!ts.isIdentifier(exp.expression))return;
    const decl=statement.declarationList.declarations[0];
    if(!ts.isIdentifier(decl.name)||decl.name.text!==exp.expression.text||decl.initializer||!decl.type)return;
    const printed=ts.createPrinter({removeComments:true}).printNode(ts.EmitHint.Unspecified,decl.type,file).replace(/\s/g,'');
    const shape=pattern==='*.css?inline'&&printed==='string'?'text':pattern==='*.module.css'&&
      classTypes.get(printed);
    if(!shape)return;
    rules.push({pattern,shape});
  }
  if(rules.length)return rules;
}

export function stylesheetTypeInputs(path){
  return /^(?:apps\/[^/]+|packages\/[^/]+\/[^/]+)\/src\/.*\.d\.ts$/.test(path);
}

function projectHost(tracked,configs,used){
  // Use the same config parser on every host with Git's case-sensitive names.
  const entries=new Map();
  function directory(path){
    if(!entries.has(path))entries.set(path,{files:[],directories:new Set()});
    return entries.get(path);
  }
  for(const path of tracked.keys()){
    const absolute=posix.join(virtualRoot,path),dir=posix.dirname(absolute);
    directory(dir).files.push(posix.basename(path));
    for(let d=dir;d!==virtualRoot;d=posix.dirname(d))directory(posix.dirname(d)).directories.add(posix.basename(d));
  }
  return {
    useCaseSensitiveFileNames:true,getCurrentDirectory:()=>virtualRoot,
    fileExists:p=>tracked.has(posix.relative(virtualRoot,p)),
    readFile:p=>{
      const path=posix.relative(virtualRoot,p),source=configs.get(path);
      if(source){used.add(path);return source.toString();}
    },
    readDirectory:(root,extensions,excludes,includes,depth)=>ts.matchFiles(root,extensions,excludes,includes,true,virtualRoot,depth,p=>{
      const d=entries.get(p);
      return {files:d?.files??[],directories:[...(d?.directories??[])]};
    },p=>p),
    onUnRecoverableConfigFileDiagnostic:()=>{},
  };
}
function cssImports(path,bytes){
  if(!bytes?.includes('.css'))return [];
  const file=ts.createSourceFile(path,bytes.toString(),ts.ScriptTarget.Latest,true);
  if(file.parseDiagnostics.length)return [];
  return file.statements.filter(s=>ts.isImportDeclaration(s)&&ts.isStringLiteral(s.moduleSpecifier)&&
    !s.importClause?.isTypeOnly&&!s.attributes&&/^\.\.?\/.+\.css(?:\?inline)?$/.test(s.moduleSpecifier.text)).map(s=>{
    const spec=s.moduleSpecifier.text,inline=spec.endsWith('?inline');
    return {asset:posix.join(posix.dirname(path),inline?spec.slice(0,-7):spec),inline};
  });
}
export function cssClassDeclaration(shape){
  if(!['classes','readonly-classes'].includes(shape))throw Error('Missing CSS class record');
  const record='Record<string, string>';
  return 'declare const classes: '+(shape==='readonly-classes'?'Readonly<'+record+'>':record)+';\nexport default classes;\n';
}

// Keep package ambient modules in separate TS programs. Concrete declarations
// next to the actual ported stylesheets compose across packages without merging
// the original mutable and readonly wildcard declarations.
export function stylesheetDeclarations({sources,configs,styles,tracked}){
  const owners=[],files=new Map(),used=new Set(),parsed=new Map(),imports=new Map();
  const host=projectHost(tracked,configs,used),declared=new Map();
  const packages=new Map();
  for(const [path,bytes] of sources){
    if(!stylesheetTypeInputs(path))continue;
    const root=path.slice(0,path.indexOf('/src/'));
    if(!packages.has(root))packages.set(root,[]);
    packages.get(root).push({path,bytes});
  }
  for(const [root,declarations] of packages){
    if(!declarations.some(d=>d.bytes.includes('.css')))continue;
    for(const config of [root+'/tsconfig.client.json',root+'/tsconfig.json']){
      if(!configs.has(config))continue;
      const project=ts.getParsedCommandLineOfConfigFile(virtualRoot+'/'+config,{},host);
      if(!project||project.errors.some(d=>d.category===ts.DiagnosticCategory.Error))continue;
      const paths=new Set(project.fileNames.map(p=>posix.relative(virtualRoot,p)));
      const candidates=declarations.filter(d=>paths.has(d.path)&&d.bytes.includes('.css'));
      if(candidates.length!==1)continue;
      const {path,bytes}=candidates[0],rules=wildcardTypes(path,bytes);
      if(!rules||declared.has(path))continue;
      const styleRule=rules.find(r=>r.pattern==='*.module.css');
      const assets=new Map(), consumers=new Set();
      for(const other of paths){
        if(!other.startsWith(root+'/src/')||!sources.has(other)||other.endsWith('.d.ts'))continue;
        if(!imports.has(other))imports.set(other,cssImports(other,sources.get(other)));
        for(const {asset,inline} of imports.get(other)){
          if(!asset.startsWith(root+'/src/')||!styles.has(asset))continue;
          const rule=inline?rules.find(r=>r.pattern==='*.css?inline'):
            asset.endsWith('.module.css')&&styleRule||rules.find(r=>r.pattern==='*.css');
          if(!rule)continue;
          consumers.add(other);
          assets.set(asset+'#'+rule.shape,{path:asset,shape:rule.shape,target:styles.get(asset)});
        }
      }
      if(!assets.size)continue;
      const target='app/style-types/'+path;
      const row={path,gitBlob:tracked.get(path).blob,source:target,target,config,rules,
        consumers:[...consumers].sort(),assets:[...assets.values()].sort((a,b)=>a.path.localeCompare(b.path,'en')||a.shape.localeCompare(b.shape,'en'))};
      if(blob(bytes)!==row.gitBlob)throw Error('Stylesheet declaration blob differs: '+path);
      files.set(target,bytes);
      for(const asset of row.assets){
        if(asset.shape!=='classes'&&asset.shape!=='readonly-classes')continue;
        asset.declaration=asset.target+'.d.ts';
        const code=cssClassDeclaration(asset.shape);
        if(files.has(asset.declaration)&&files.get(asset.declaration)!==code)throw Error('Overlapping CSS declarations: '+asset.path);
        files.set(asset.declaration,code);
      }
      declared.set(path,row);owners.push(row);parsed.set(config,project.options.noUncheckedIndexedAccess===true);
    }
  }
  owners.sort((a,b)=>a.path.localeCompare(b.path,'en'));
  return {owners,files,unchecked:Object.fromEntries(parsed),configs:[...used].sort()};
}

export function stylesheetTypesByAsset(owners){
  return new Map(owners.flatMap(o=>o.assets.filter(a=>a.declaration).map(a=>[a.path,a.shape])));
}

export function stylesheetCandidates(sources){
  return new Map([...sources].filter(([path,raw])=>/\/src\/.+\.tsx?$/.test(path)&&raw.includes('.css')));
}
