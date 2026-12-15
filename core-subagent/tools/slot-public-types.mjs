import ts from 'typescript';
import {posix} from 'node:path';
import {clientDeclaration} from './client-values.mjs';
import {linkClientSource} from './client-modules.mjs';
import {slotCorePath} from './root-slots.mjs';

export const slotRendererPath=posix.join(posix.dirname(slotCorePath),'renderer.ts');
export const slotTypePath=path=>'app/src/client-modules/'+path.replace(/\.ts$/,'.d.ts');
const format=(tree,n)=>n.getText(tree);
const componentProps=(tree,fn)=>fn.parameters.length===1 && ts.isIdentifier(fn.parameters[0].name) &&
  fn.parameters[0].type && format(tree,fn.parameters[0].type);
const check=(ok,reason)=>{if(!ok)throw Error('Unsupported slot declaration: '+reason);};

// The dispatcher returns a request to ForwardSlot or FactoryOutlet. The mounted component
// and its ordinary owner props remain distinct from these request values and from snippets.
export function slotDeclaration(path,source,links) {
  const decl=clientDeclaration(path,source);
  check(decl && [slotCorePath,slotRendererPath].includes(path),path);
  const tree=ts.createSourceFile(path+'.d.ts',decl,ts.ScriptTarget.Latest,true),edits=[],seen=new Set();
  const change=(node,text)=>edits.push([node.getStart(tree),node.end,text]);
  const components='import("svelte").Component';
  const snippet='import("svelte").Snippet';
  const content='NativeSlotContent';
  check(!new RegExp('\\b'+content+'\\b').test(decl),'slot content type name');
  for(const stmt of tree.statements) {
    if(ts.isImportDeclaration(stmt)&&stmt.moduleSpecifier.text==='react'){
      const names=stmt.importClause?.namedBindings?.elements;
      check(stmt.importClause.isTypeOnly && names && names.every(e=>!e.propertyName&&['ReactNode','FunctionComponent'].includes(e.name.text)),'React type imports');
      change(stmt,''); continue;
    }
    const owner=stmt.name?.text;
    function visit(n){
      if(ts.isFunctionTypeNode(n)&&ts.isTypeAliasDeclaration(stmt)&&n===stmt.type&&['SessionProviderComponent','SlotComponent'].includes(owner)){
        const props=componentProps(tree,n);
        const result=format(tree,n.type);
        check(props&&(owner==='SessionProviderComponent'?result==='ReactNode':result==='ReturnType<FunctionComponent>'),owner);
        change(n,owner==='SessionProviderComponent'?components+'<'+props+'>':
          '(internals: Parameters<'+components+'>[0], props: '+props+') => ReturnType<'+components+'>');
        seen.add(owner);return;
      }
      if(ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName)&&n.typeName.text==='ReactNode'){
        const parent=n.parent;
        let replacement;
        if(ts.isPropertySignature(parent)&&parent.type===n){
          const key=parent.name.getText(tree);
          check(['fallback','children'].includes(key),owner+'.'+key);
          // Children passed by the elected HOC layer are an actual Svelte snippet.
          replacement=key==='children'&&owner==='HocShare'?snippet:content;
        }else if((ts.isCallSignatureDeclaration(parent)||ts.isFunctionTypeNode(parent))&&parent.type===n){
          const params=parent.parameters.map(p=>p.name.getText(tree)).join(',');
          if(['PropsRenderSlots','RenderSlotFn'].includes(owner)&&params==='key,owner,opts')
            replacement='{ slotKey: typeof key; ownerProps: typeof owner; opts: typeof opts; declaredInline: boolean; moduleName: string }';
          else if(owner==='RenderFactorySlot'&&params==='name,props,options')
            replacement='{ name: typeof name; inputProps: typeof props; slots: NonNullable<typeof options>["slots"]; fallback: NonNullable<typeof options>["fallback"]; caller: object }';
          else if(owner==='SessionAreaProps'&&params==='')replacement=content;
        }else if(ts.isMethodSignature(parent)&&parent.type===n){
          const method=parent.name.getText(tree);
          if(owner==='SlotScopeAdapter'&&method==='renderArea')replacement=content;
          if(owner==='SlotRenderer'&&method==='renderRoot')replacement='{ component: '+components+'<never>; props: object }';
        }
        check(replacement,owner+' -> '+parent.getText(tree).slice(0,100));
        seen.add(owner);change(n,replacement);return;
      }
      ts.forEachChild(n,visit);
    }
    visit(stmt);
  }
  const required=path===slotCorePath?['SlotComponent','SessionProviderComponent','RenderSlotFn','RenderFactorySlot','PropsRenderSlots','HocShare']:['SlotScopeAdapter','SlotRenderer'];
  check(required.every(name=>seen.has(name)),path+' missing slot render contract');
  let output=decl;
  for(const [from,to,text] of edits.reverse())output=output.slice(0,from)+text+output.slice(to);
  check(!/\b(?:ReactNode|FunctionComponent)\b|from ['"]react['"]/.test(output),'unconverted presentation type');
  const contentType='type '+content+' = '+snippet+' | string | number | bigint | boolean | null | undefined | Iterable<'+content+'> | PromiseLike<'+content+'>;';
  return contentType+'\n'+linkClientSource(path,output,links,{augmentations:true}).trimStart();
}

export function slotPublicTypes(sources,resolve,owners){
  const paths=[slotCorePath,slotRendererPath],targets=new Map([...owners,...paths.map(p=>[p,slotTypePath(p)])]);
  return paths.map(path=>{
    const source=sources.get(path).toString(),declaration=clientDeclaration(path,source);
    check(declaration,path);
    const tree=ts.createSourceFile(path+'.d.ts',declaration,ts.ScriptTarget.Latest,true);
    const links=Object.create(null),dependencies=[];
    for(const s of tree.statements)if(s.moduleSpecifier&&s.moduleSpecifier.text!=='react'){
      const spec=s.moduleSpecifier.text,origin=resolve(spec,path),to=targets.get(origin);
      check(to,path+' -> '+spec);
      const rel=posix.relative(posix.dirname(slotTypePath(path)),to.replace(/\.d\.ts$/,'.js'));
      links[spec]=rel.startsWith('.')?rel:'./'+rel;
      dependencies.push({specifier:spec,origin,target:to});
    }
    return {path,target:slotTypePath(path),dependencies,links,declaration:slotDeclaration(path,source,links)};
  });
}
