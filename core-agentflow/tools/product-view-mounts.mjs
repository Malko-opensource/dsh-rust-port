import ts from 'typescript';
import {parse,compile} from 'svelte/compiler';
import {posix} from 'node:path';
import {createHash} from 'node:crypto';

const prefix='app/src/projected-ui/';
const captures=new WeakMap();
export const primaryViewConsumers=['app/src/WorkspaceSessions.svelte','app/src/DockTabStrip.svelte','app/src/SidebarSurface.svelte','app/src/GuideMoreMenu.svelte'];
const blob=b=>createHash('sha1').update('blob '+Buffer.byteLength(b)+'\0').update(b).digest('hex');

function walk(node,visit){
  if(!node||typeof node!=='object')return;
  visit(node);
  for(const [key,child] of Object.entries(node))if(key!=='metadata'&&key!=='loc')walk(child,visit);
}
function sorted(list){return [...new Set(list)].sort();}
function equal(a,b){return JSON.stringify(sorted(a))===JSON.stringify(sorted(b));}
function calls(tree,name,source){
  const uses=[];
  walk(tree.fragment,n=>{
    if(n.type!=='Component'||n.name!==name)return;
    if(n.fragment.nodes.length||n.attributes.some(a=>a.type!=='Attribute'||typeof a.name!=='string'))throw Error('Unproven call to '+name);
    const props=sorted(n.attributes.map(a=>a.name));
    captures.set(props,n.attributes.map(a=>{
      const piece=Array.isArray(a.value)&&a.value.length===1?a.value[0]:a.value;
      return [a.name,piece?.type==='ExpressionTag'?source.slice(piece.expression.start,piece.expression.end):undefined];
    }));
    uses.push(props);
  });
  return uses;
}

function localChecker(tree){
  const options={noResolve:true,noLib:true,types:[],allowJs:true,jsx:ts.JsxEmit.Preserve};
  const host=ts.createCompilerHost(options);
  host.getSourceFile=name=>name===tree.fileName?tree:undefined;
  return ts.createProgram([tree.fileName],options,host).getTypeChecker();
}
function compiledCalls(consumer,bytes){
  const js=compile(bytes.toString(),{filename:consumer,generate:'client'}).js.code;
  const tree=ts.createSourceFile('/mounted-consumer.js',js,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  const checker=localChecker(tree),symbols=new Map(),counts=new Map();
  for(const st of tree.statements){
    if(!ts.isImportDeclaration(st)||!st.moduleSpecifier.text.endsWith('/mounted.js'))continue;
    const list=st.importClause?.namedBindings;
    if(!list||!ts.isNamedImports(list))continue;
    for(const binding of list.elements)symbols.set(checker.getSymbolAtLocation(binding.name),binding.name.text);
  }
  function scan(node){
    if(ts.isCallExpression(node)&&ts.isIdentifier(node.expression)){
      const local=symbols.get(checker.getSymbolAtLocation(node.expression));
      if(local)counts.set(local,(counts.get(local)??0)+1);
    }
    ts.forEachChild(node,scan);
  }
  scan(tree);
  return counts;
}

// Only explicit named imports used as actual component tags can request code.
// The dedicated internal facade also allows an originally private JSX child to
// stay private in the corresponding product module's public API.
export function requestedViewMounts(consumers){
  const requests=new Map();
  for(const [consumer,bytes] of consumers){
    if(!consumer.endsWith('.svelte')||!bytes.toString().includes('/mounted.js'))continue;
    const tree=parse(bytes.toString(),{modern:true}),compiled=compiledCalls(consumer,bytes);
    for(const st of tree.instance?.content.body??[]){
      const spec=st.source?.value;
      if(st.type!=='ImportDeclaration'||!spec?.startsWith('.')||!spec.endsWith('/mounted.js'))continue;
      const facade=posix.join(posix.dirname(consumer),spec);
      if(!facade.startsWith(prefix))continue;
      const path=facade.slice(prefix.length,-'/mounted.js'.length)+'.tsx';
      if(!requests.has(path))requests.set(path,[]);
      for(const binding of st.specifiers){
        if(binding.type!=='ImportSpecifier'||!binding.imported.name)throw Error('Expected an explicit named view at '+consumer);
        const name=binding.imported.name,instances=calls(tree,binding.local.name,bytes.toString());
        if(!instances.length||compiled.get(binding.local.name)!==instances.length)throw Error('Unbound projected view '+name+' at '+consumer);
        requests.get(path).push({name,consumer,local:binding.local.name,instances});
      }
    }
  }
  return requests;
}

// Resolve JSX tags to the original declaration through the local checker. A
// same-spelling nested binding or JSX attribute string does not prove a call.
function originalCalls(path,bytes){
  const tree=ts.createSourceFile(path,bytes.toString(),ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  const checker=localChecker(tree),results=new Map();
  for(const st of tree.statements){
    const defs=ts.isFunctionDeclaration(st)?[st]:ts.isVariableStatement(st)?st.declarationList.declarations:[];
    for(const d of defs)if(d.name&&ts.isIdentifier(d.name))results.set(checker.getSymbolAtLocation(d.name),{name:d.name.text,calls:[]});
  }
  function scan(n){
    if((ts.isJsxSelfClosingElement(n)||ts.isJsxOpeningElement(n))&&ts.isIdentifier(n.tagName)){
      const entry=results.get(checker.getSymbolAtLocation(n.tagName));
      if(entry&&n.attributes.properties.every(p=>ts.isJsxAttribute(p)&&ts.isIdentifier(p.name)))
        entry.calls.push(sorted(n.attributes.properties.map(p=>p.name.text)));
    }
    ts.forEachChild(n,scan);
  }
  scan(tree);
  return new Map([...results.values()].map(r=>[r.name,r.calls]));
}

function partArguments(part,props,bytes){
  const passed=captures.get(props);
  if(!passed||passed.length!==part.inputs.length)return false;
  return part.inputs.every(({prop,expression,start,end},i)=>
    passed[i][0]===prop&&passed[i][1]===expression&&bytes.toString().slice(start,end)===expression);
}

export function validPartSites(part,sites,bytes){
  return sites?.length&&sites.every(site=>site.instances.length&&site.instances.every(props=>partArguments(part,props,bytes)));
}

export function materializeViewMounts(requests,graph,{sources,records,output}){
  const mounted=[];
  for(const [path,uses] of requests){
    const result=graph.get(path),bytes=sources.get(path),record=records.get(path);
    if(!result||!bytes||!record||blob(bytes)!==record.blob)throw Error('Unverified mounted view owner '+path);
    const dir=prefix+path.slice(0,-4)+'/',facade=dir+'mounted.js',sourceCalls=originalCalls(path,bytes);
    const components=[],files=new Map();
    for(const name of sorted(uses.map(u=>u.name))){
      const part=result.renderParts?.find(p=>p.name===name),view=part??result.components.find(c=>c.name===name);
      const contract=part?{props:part.inputs.map(i=>i.prop)}:result.contracts.get(name);
      if(!view||!contract||view.target!==dir+name+'.svelte')throw Error('Missing original component '+path+'#'+name);
      const sites=uses.filter(u=>u.name===name);
      for(const site of sites)for(const props of site.instances)
        if(!equal(props,contract.props)||(part?!partArguments(part,props,bytes):!sourceCalls.get(name)?.some(call=>equal(call,props))))
          throw Error('Unverified component signature '+path+'#'+name+' in '+site.consumer);
      // First-pass views adopted here are closed leaves. Any external component
      // dependency must already have a materialized production implementation.
      for(const link of view.links)if(!output.has(link))throw Error('Missing mounted child '+link);
      const code=result.output.get(view.target);
      compile(code,{filename:view.target,generate:'client'});compile(code,{filename:view.target,generate:'server'});
      files.set(view.target,code);
      const script=parse(code,{modern:true}).instance?.content.body??[];
      for(const st of script){
        const spec=st.source?.value;
        if(st.type!=='ImportDeclaration'||!spec?.startsWith('.'))continue;
        const dep=posix.join(dir,spec);
        if(dep===dir+'values.js'&&result.output.has(dep))files.set(dep,result.output.get(dep));
        else if(!output.has(dep))throw Error('Missing mounted view dependency '+dep);
      }
      components.push({name,target:view.target,props:contract.props,sites,...(part&&{renderPart:part})});
    }
    files.set(facade,components.map(c=>'export {default as '+c.name+'} from "./'+c.name+'.svelte";').join('\n')+'\n');
    for(const [target,content] of files){
      if(output.has(target)&&output.get(target).toString()!==content.toString())throw Error('Conflicting mounted view '+target);
      output.set(target,content);
    }
    mounted.push({path,gitBlob:record.blob,facade,components,targets:[...files.keys()]});
  }
  return mounted;
}
