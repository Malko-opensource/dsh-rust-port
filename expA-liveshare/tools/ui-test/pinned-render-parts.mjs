import {readFileSync} from 'node:fs';
import {dirname,resolve,posix} from 'node:path';
import {parse} from 'svelte/compiler';
import ts from 'typescript';

// Compile the actual original JSX node in its own CSS scope. The React oracle
// keeps the original lexical inputs; only the Svelte side uses the captured ABI.
export function pinnedRenderParts(root,manifest){
  const modules=[],cases=[];
  const icons=new Map(manifest.iconModules.flatMap(r=>r.components.map(c=>[c.target,{source:r.source,name:c.name}])));
  const mounted=manifest.mountedViews.flatMap(r=>r.components.filter(c=>c.renderPart).map(c=>({
    path:r.path,source:'upstream/adapters/'+r.path,part:c.renderPart})));
  const staticParts=manifest.uiProjections.flatMap(r=>(r.renderParts??[]).filter(p=>!p.inputs.length).map(part=>({
    path:r.path,source:r.source,part})));
  for(const row of [...mounted,...staticParts]){
    const {part}=row,bytes=readFileSync(resolve(root,row.source),'utf8');
    const tree=ts.createSourceFile(row.path,bytes,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
    let node;
    function scan(n){
      if(ts.isJsxElement(n)&&n.getStart(tree)===part.start&&n.end===part.end)node=n;
      else ts.forEachChild(n,scan);
    }
    scan(tree);
    if(!node)throw Error('Unsupported original JSX comparison at '+row.path);
    const id=cases.length,css=[];
    const component=parse(readFileSync(resolve(root,part.target),'utf8'),{modern:true});
    const globalNames=new Set();
    for(const st of component.instance?.content.body??[]){
      if(st.type!=='ImportDeclaration'||!st.source.value.startsWith('.'))continue;
      const target=posix.join(posix.dirname(part.target),st.source.value);
      const {local,spec}=st.specifiers.length===1?{local:st.specifiers[0].local.name,spec:st.specifiers[0].type}:{};
      if(!local||spec!=='ImportDefaultSpecifier'||globalNames.has(local))throw Error('Unsupported original JSX binding: '+target);
      globalNames.add(local);
      const alias='part'+id+'_'+local;
      if(target.endsWith('.css')){
        const original=tree.statements.find(s=>ts.isImportDeclaration(s)&&s.importClause?.name?.text===local&&
          'app/src/ported/'+posix.join(posix.dirname(row.path),s.moduleSpecifier.text)===target);
        if(!original)throw Error('Unverified CSS source: '+target);
        modules.push('import '+alias+' from '+JSON.stringify(resolve(root,target).replaceAll('\\','/'))+';');
      }else{
        const icon=icons.get(target);
        if(!icon||!part.links.includes(target))throw Error('Unverified original JSX child: '+target);
        modules.push('import { '+icon.name+' as '+alias+' } from '+JSON.stringify(resolve(root,icon.source).replaceAll('\\','/'))+';');
      }
      css.push('const '+local+'='+alias+';');
    }
    modules.push('import Converted'+id+' from '+JSON.stringify(resolve(root,part.target).replaceAll('\\','/'))+';');
    cases.push('{name:'+JSON.stringify(part.name)+',Converted:Converted'+id+
      ',Original:({label,title,role,t})=>{'+css.join('')+'return ('+node.getText(tree)+');},'+
      'inputs:({label,title,role,t})=>({'+part.inputs.map(i=>i.prop+':('+i.expression+')').join(',')+'})}');
  }
  if(!cases.length)throw Error('Missing mounted original JSX comparisons');
  return ts.transpileModule([...modules,'export const cases=['+cases.join(',')+'];'].join('\n'),{fileName:'parts.tsx',compilerOptions:{
    target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,jsx:ts.JsxEmit.ReactJSX
  }}).outputText;
}
