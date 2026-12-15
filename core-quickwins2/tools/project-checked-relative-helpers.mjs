import {createHash} from 'node:crypto';
import {posix,join} from 'node:path';
import {readFileSync} from 'node:fs';
import {isDeepStrictEqual} from 'node:util';
import ts from 'typescript';
import {browserRuntimeIdentifierAllowed,clientValueSource,stableBrowserSyntax} from './client-values.mjs';
import {checkPublishedBrowserTargets} from './browser-runtime-links.mjs';
import {linkClientSource,moduleSpecifier} from './client-modules.mjs';
import {projectHelperPackageResolver} from './project-helper-packages.mjs';

const blob=raw=>createHash('sha1').update('blob '+raw.length+'\0').update(raw).digest('hex');
const outputFor=path=>'app/src/client-modules/'+path.replace(/\.ts$/,'.js');
// These package families own ordinary browser presentation and preferences.
// The native, remote-control and executable plugin surfaces have distinct owners.
const presentation=/^packages\/client\/(?:locale|shortcuts|ui-(?:account-notifications|action-cards|attachment|brand-official|chat|context-menu|conversation|creation-recommendations|dockkit|entry-customization|goal|input-trigger|layout|message-feedback|model-selection|plan|primitives|reference|responsive|session|session-panel|session-status|settings|settings-account|settings-general|settings-models|shortcuts|sidebar|sidebar-right|slots|theme|trajectory|user-questions))\/src\/client\//;
const recordedDetails=/^packages\/client\/ui-tool\/src\/client\/tool\/models\/[\w-]+-model\.ts$/;
const reasons=new Set(['type-check','host-expression','missing-dependency','unresolved-value-import','es-module-link']);
const purePackages=new Set(['big.js','clsx','fuzzysort','picomatch/posix']);
export function projectHelperCandidate(path,cause){return (presentation.test(path)||recordedDetails.test(path))&&reasons.has(cause?.reason);}
// Publish the original relative-only cohort first. An added module can bring
// mutually incompatible ambient declarations despite a valid isolated project.
export function projectHelperGroups(rows,firstFailure){
  const earlier=new Set(rows.filter(r=>presentation.test(r.path)&&!r.packages&&!r.external&&
    ['type-check','host-expression','missing-dependency'].includes(firstFailure(r.path)?.reason)).map(r=>r.path));
  const all=new Set(rows.map(r=>r.path));
  let size;
  do{
    size=earlier.size;
    for(const r of rows)if(r.dependencies.some(([dep])=>all.has(dep)&&!earlier.has(dep)))earlier.delete(r.path);
  }while(size!==earlier.size);
  return [rows.filter(r=>earlier.has(r.path)),rows.filter(r=>!earlier.has(r.path))];
}
function originalTarget(spec,path){
  if(!spec.startsWith('.')||!/[.]([jt]s)$/.test(spec))return;
  return posix.join(posix.dirname(path),spec).replace(/\.js$/,'.ts');
}
function reference(from,to) {
  const relative=posix.relative(posix.dirname(from),to);
  return relative.startsWith('.')?relative:'./'+relative;
}

// A second chance for original-project-checked TypeScript when its erased JS
// needs type information that is no longer available to checkJs. Dependencies
// must still have their one original packaged ESM owner. Package runtime
// selection additionally needs its original build. CSS side effects and React
// lifecycle conversion need their own owners.
export async function projectCheckedRelativeHelpers({root,paths,sources,projects,successfulProjects,owners,generated,resolve,packageOwner,libraries,blocked=new Set()}) {
  const rows=new Map(),failures=new Map();
  const success=new Map(successfulProjects.map(r=>[r.path,r.gitBlob]));
  for(const path of new Set(paths)){
    if(owners.has(path)||generated.has(outputFor(path))||blocked.has(path))continue;
    const raw=sources.get(path),project=projects.get(path);
    if(!raw||!project||project.path!==path||project.sourceBlob!==blob(Buffer.from(raw))||
       !project.declaration?.trim()||!project.configBlob||success.get(project.project)!==project.configBlob){
      failures.set(path,'unverified-original-project');continue;
    }
    const source=raw.toString(),file=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true);
    if(!/\.ts$/.test(path)||/\.d\.ts$/.test(path)||!stableBrowserSyntax(file,source)){
      failures.set(path,'unsupported-source');continue;
    }
    const js=clientValueSource(source),code=ts.createSourceFile(path+'.js',js,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
    const target=outputFor(path),links=Object.create(null),dependencies=new Map(),packages=new Map(),external=new Map();let failure;
    function visit(node){
      if(failure)return;
      // An own literal property name is data; its initializer is visited separately.
      // Shorthand, property reads and free identifiers still need the ordinary owner.
      const ownKey=ts.isIdentifier(node)&&ts.isPropertyAssignment(node.parent)&&node.parent.name===node;
      if(!browserRuntimeIdentifierAllowed(node)&&!ownKey||ts.isMetaProperty(node)||
        ts.isCallExpression(node)&&node.expression.kind===ts.SyntaxKind.ImportKeyword){failure='host-or-dynamic-expression';return;}
      const spec=moduleSpecifier(node);
      if(spec){
        if(!ts.isStringLiteralLike(spec)||node.attributes){failure='external-or-dynamic-import';return;}
        const dependency=resolve(spec.text,path),owner=owners.get(dependency);
        if(spec.text.startsWith('.')){
          if(!dependency||dependency!==originalTarget(spec.text,path)){failure='unavailable-runtime-owner';return;}
        }else{
          const proof=owner&&packageOwner?.(spec.text,path,dependency);
          if(proof&&proof.path===dependency){
            packages.set(spec.text,proof);
          }else{
            const pin=!dependency&&purePackages.has(spec.text)&&libraries?.pin(spec.text,path);
            if(!pin){failure='unverified-package-owner';return;}
            external.set(spec.text,pin);return;
          }
        }
        if(owner&&!generated.has(owner)){failure='unavailable-runtime-owner';return;}
        dependencies.set(dependency,owner??outputFor(dependency));
        links[spec.text]=reference(target,dependencies.get(dependency));
      }
      ts.forEachChild(node,visit);
    }
    visit(code);
    if(!code.statements.some(s=>!ts.isExportDeclaration(s)||s.moduleSpecifier||s.exportClause?.elements?.length))failure='erased-runtime';
    if(failure){failures.set(path,failure);continue;}
    rows.set(path,{path,gitBlob:project.sourceBlob,project:project.project,configBlob:project.configBlob,
      target,dependencies,links,...(packages.size&&{packages:[...packages.values()]}),...(external.size&&{external:[...external.values()]}),js:linkClientSource(path,js,links)});
  }
  const prune=()=>{
    let changed;
    do{changed=false;for(const [path,row] of rows){
      if([...row.dependencies.keys()].some(dep=>!owners.has(dep)&&!rows.has(dep))){
        rows.delete(path);failures.set(path,'missing-relative-dependency');changed=true;
      }
    }}while(changed);
  };
  prune();
  const outputs=new Map(generated);
  for(const row of rows.values())outputs.set(row.target,row.js);
  for(const [path,row] of rows){
    try{await checkPublishedBrowserTargets(root,outputs,[row.target]);}
    catch{rows.delete(path);failures.set(path,'packaged-esm-link');}
  }
  prune();
  return {rows:[...rows.values()].map(({dependencies,...row})=>({...row,dependencies:[...dependencies]})),failures};
}

// Replay the original module resolution and the packaged linker. Feed it only
// published files, excluding every new helper so stale JS cannot prove an edge.
export async function verifyProjectCheckedHelpers(root,manifest,projects,owners,readSource,tracked,libraries){
  const evidence=manifest.projectCheckedHelpers;
  const values=manifest.browserValues.filter(r=>r.runtimeLinks?.projectChecked);
  const byPath=new Map(evidence.map(r=>[r.path,r]));
  if(evidence.length!==byPath.size||values.length!==evidence.length||values.some(v=>!byPath.has(v.path)))
    throw Error('Project-checked implementation inventory differs');
  const inputRows=manifest.projectCheckedPackageInputs??[];
  const usedInputs=new Set(evidence.flatMap(row=>(row.packages??[]).flatMap(p=>p.inputs)));
  if(!isDeepStrictEqual([...usedInputs].sort(),inputRows.map(r=>r.path))||
    inputRows.some(r=>r.source!=='upstream/project-helper-packages/'+r.path))
    throw Error('Project-checked browser package evidence differs');
  const productFiles=new Map(tracked.map(r=>[r.path,r]));
  const packageInputs=new Map(inputRows.map(r=>[r.path,readSource(r)]));
  const packageOwner=projectHelperPackageResolver({tracked:productFiles,inputs:packageInputs,sources:productFiles});
  const sources=new Map(values.map(v=>[v.path,readSource(v)]));
  const priorOwners=new Map(owners),newTargets=new Set(values.map(v=>v.target));
  const available=new Set([...priorOwners.values(),...manifest.browserSourceInputs.map(r=>r.path),
    ...manifest.adapted.flatMap(r=>r.targets),...tracked.flatMap(r=>[...(r.targets??[]),...(r.browserTargets??[])])]);
  for(const entry of values)priorOwners.delete(entry.path);
  const generated=new Map();
  const requested=new Set(evidence.flatMap(row=>row.dependencies.map(([,target])=>target)));
  for(const target of requested){
    if(!available.has(target)||newTargets.has(target)||!target.startsWith('app/src/')||
       !/\.[cm]?[jt]s$/.test(target)||target.endsWith('.d.ts'))continue;
    const raw=readFileSync(join(root,target));
    generated.set(target,raw);
    const file=ts.createSourceFile(target,raw.toString(),ts.ScriptTarget.Latest,true);
    function imported(node){
      const literal=moduleSpecifier(node);
      if(literal&&ts.isStringLiteralLike(literal)&&literal.text.startsWith('.'))
        requested.add(posix.join(posix.dirname(target),literal.text));
      ts.forEachChild(node,imported);
    }
    imported(file);
  }
  const result=await projectCheckedRelativeHelpers({root,paths:sources.keys(),sources,projects,
    successfulProjects:manifest.originalProjectBuild.projects,owners:priorOwners,generated,libraries,packageOwner,
    resolve:(specifier,path)=>originalTarget(specifier,path)??byPath.get(path)?.packages?.find(p=>p.specifier===specifier)?.path,
    blocked:new Set(manifest.adapted.map(r=>r.path))});
  if(result.rows.length!==values.length)throw Error('Unresolved project-checked helpers: '+JSON.stringify([...result.failures]));
  const products=new Map(tracked.map(r=>[r.path,r]));
  let whole=0;
  for(const row of result.rows){
    const proof=byPath.get(row.path),value=values.find(v=>v.path===row.path),product=products.get(row.path);
    const {js,links,...expected}=row,{firstFailure,...published}=proof;
    if(!projectHelperCandidate(row.path,firstFailure)||!isDeepStrictEqual(expected,published)||!product?.targets?.includes(row.target)||
       product.blob!==row.gitBlob||value.gitBlob!==row.gitBlob||value.target!==row.target||
       JSON.stringify(links)!==JSON.stringify(value.links)||js!==readFileSync(join(root,row.target),'utf8')||
       !isDeepStrictEqual(value.runtimeLinks,{runtime:true,bindings:[],external:row.external??[],dependencies:row.dependencies.map(([p])=>p),projectChecked:true}))
      throw Error('Project-checked module evidence differs: '+row.path);
    if(value.whole){
      if(!value.linkedSurface||!product.targets.includes(value.declarationTarget)||product.status!=='client-typed-emitted')
        throw Error('Missing checked public declaration: '+row.path);
      whole++;
    }else if(product.status!=='client-values-emitted')throw Error('Incomplete public declaration marked complete: '+row.path);
  }
  return {implementations:values.length,whole,partial:values.length-whole};
}
