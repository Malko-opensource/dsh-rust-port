import ts from 'typescript';
import {popupBody,popupTree,namedFunction,raw,requirePopup,containsJsx,unwrap} from './popup-hooks.mjs';
import {popupMarkup} from './popup-markup.mjs';
import {controlledSlotMenu} from './controlled-slot-menu.mjs';
import {slotCall} from './settings-root.mjs';

const client=name=>'packages/client/'+name+'/src/client/';
const primitives=client('ui-primitives'),sidebar=client('ui-sidebar'),layout=client('ui-layout');
const dest='app/src/shell-views/';
const sourcesByView=new Map([
  [client('ui-directory-picker-native')+'flow.ts',['NativeDirectoryFlow']],
  [primitives+'FishLogo.tsx',['FishLogo']],
  [sidebar+'PanelIcon.tsx',['PanelIcon','PanelTrailing']],
  [sidebar+'HeaderLeadingControls.tsx',['HeaderLeadingControls']],
  [sidebar+'SidebarRoot.tsx',['PanelRow','PanelMoreMenu','SidebarRoot']],
  [layout+'DocumentTitle.tsx',['DocumentTitle']],
  [layout+'AppFrame.tsx',['CenterColumn','MainPanel','RightbarColumn','DragHandle','AppFrame']],
]);
export const shellViewPaths=[...sourcesByView.keys()];

const viewNames=new Set([...sourcesByView.values()].flat());
const selectors=['useRemoteAccess','usePanelInfo','useShortcuts','usePanels','useEntryPins','useEntryActions','useStore','useSessions','useFoldedLandscape'];
const symbols=n=>ts.isVariableStatement(n)?n.declarationList.declarations[0].name.getText():n.name?.text;
function demand(node,description){requirePopup(node,description);return node;}

function bindingEnv(node,env) {
  return raw(node).replace(/process\.env\.(DSH_CLIENT_\w+)/g,(_all,key)=>{
    if(!Object.hasOwn(env,key))throw Error('Unbound client build field '+key);
    return JSON.stringify(env[key])??'undefined';
  });
}
function importsFor(tag){
  if(viewNames.has(tag))return 'import '+tag+' from "./'+tag+'.svelte";';
  if(tag==='FactoryOutlet'||tag==='ForwardSlot')return 'import '+tag+' from "../'+tag+'.svelte";';
  if(tag.startsWith('Icon'))return 'import {'+tag+'} from "../ported/'+primitives+'icons/index.ts";';
  demand(['Menu','Tooltip','Toast','ShortcutKeys'].includes(tag),'shell component '+tag);
  return 'import '+tag+' from "../primitives/'+tag+'.svelte";';
}

function compileView(tree,path,fn,env) {
  const name=fn.name.text,helpers=[],bindings={},snippets=new Set(),slotMemos=new Set(),templates=[];
  const args=raw(fn.parameters[0].name);
  const scriptImports=new Set();
  const from=(names,path)=>scriptImports.add('import '+names+' from '+JSON.stringify(path)+';');
  const addSourceHelper=id=>helpers.push(raw(namedFunction(tree,id)));
  const scriptConstants=(ids)=>helpers.push(...ids.map(id=>raw(demand(tree.statements.find(n=>symbols(n)===id),id))));
  const last=fn.body.statements.at(-1);
  demand(ts.isReturnStatement(last),'shell return '+name);
  const original=[...fn.body.statements].slice(0,-1);
  const body=[];
  function expression(n,render){
    if(ts.isIdentifier(n)&&slotMemos.has(n.text))return '<ForwardSlot request={'+n.text+'}/>';
    if(ts.isPropertyAccessExpression(n)&&raw(n)==='props.children')return '{@render props.children?.()}';
    if(!ts.isCallExpression(n))return;
    const callee=unwrap(n.expression);
    if(!ts.isArrowFunction(callee)||!containsJsx(callee))return;
    demand(callee.parameters.length===0&&ts.isBlock(callee.body)&&callee.body.statements.length===2,'shell local JSX closure');
    const [def,ret]=callee.body.statements;
    demand(ts.isVariableStatement(def)&&symbols(def)==='identity'&&ts.isReturnStatement(ret),'brand identity');
    snippets.add('identity');
    const result='{#snippet identity()}'+render(def.declarationList.declarations[0].initializer)+'{/snippet}'+render(ret.expression);
    return result;
  }
  const convert=popupMarkup(name,{renderSlot:slotCall,renderFactorySlot:slotCall},{
    snippets,callbackRefs:new Set(['scrollHandoff.bindViewportRef']),expression,sourceKeys:true,
  });
  if(name==='NativeDirectoryFlow'){from('{untrack}','svelte');from('{popupRef}','../primitives/popup-dom.svelte.js');}
  if(name==='FishLogo'){
    scriptConstants(['FISH_LOGO_VIEWBOX','FISH_LOGO_PATH']);
  }
  if(name==='SidebarRoot'||name==='PanelRow'){
    from('clsx','clsx');addSourceHelper('officialEntry');
    from('{focusWithoutRing}','../ported/'+primitives+'focus.ts');
  }
  if(name==='SidebarRoot'){
    from('{untrack}','svelte');
    from('{attachModal,isBehindModal}','../primitives/modal-layer.ts');
    from('{popupRef,popupDomRef}','../primitives/popup-dom.svelte.js');
    from('{controlRef,nativeControlProps}','../primitives/control-dom.js');
    from('{isDarwinDesktop}','../ported/'+primitives+'darwin-desktop.ts');
    from('{writeClipboard}','../ported/'+primitives+'clipboard.ts');
    from('{FIXED_PANEL_ID}','../ported/'+sidebar+'panel-pins.ts');
    from('{createScrollHandoff}','../client-modules/'+sidebar+'scroll-handoff.js');
    helpers.push(bindingEnv(namedFunction(tree,'localBuildVersion'),env));
    scriptConstants(['COLLAPSE_SETTLE_MS']);
    bindings['[scrollHandoff]']=init=>{
      demand(raw(init)==='useState(createScrollHandoff)','scroll ownership');
      return 'const scrollHandoff=createScrollHandoff();';
    };
    bindings.column=init=>{demand(raw(init)==='useRef(null)','sidebar ref');return 'const column=popupDomRef();';};
  }
  if(name==='AppFrame'){
    from('{untrack}','svelte');from('{popupRef,popupDomRef}','../primitives/popup-dom.svelte.js');
    const cols=tree.statements.find(n=>ts.isImportDeclaration(n)&&n.moduleSpecifier.text==='./columns.ts');
    from(raw(cols.importClause.namedBindings),'../ported/'+layout+'columns.ts');
    bindings.frameRef=init=>{demand(raw(init)==='useRef(null)','frame ref');return 'const frameRef=popupDomRef();';};
    bindings.productTitle=init=>'let productTitle=$derived('+bindingEnv(init,env)+');';
    const transition=demand(original.find(n=>ts.isIfStatement(n)&&raw(n.expression).includes('sidebarTransition.drawer')),'sidebar transition');
    bindings['[sidebarTransition, setSidebarTransition]']=init=>{
      demand(raw(init.arguments[0]).includes('collapsed: sidebarCollapsed'),'initial drawer state');
      return 'let previousTransition;\nlet sidebarTransition=$derived.by(()=>{let sidebarTransition=previousTransition??('+raw(init.arguments[0])+');\n'
        +'const setSidebarTransition=next=>{sidebarTransition=next;};\n'+raw(transition)+'\nreturn previousTransition=sidebarTransition;});\n'
        +'$effect.pre(()=>{void sidebarTransition;});';
    };
  }
  if(name==='CenterColumn'||name==='RightbarColumn'||name==='AppFrame')addSourceHelper('inertProps');
  if(['AppFrame','CenterColumn','RightbarColumn','DragHandle'].includes(name))from('{nativeControlProps}','../primitives/control-dom.js');
  if(name==='DragHandle'){from('{untrack}','svelte');from('{popupRef}','../primitives/popup-dom.svelte.js');}
  if(name==='DocumentTitle')from('{untrack}','svelte');
  for(const statement of original){
    const id=symbols(statement);
    if(name==='AppFrame'&&ts.isIfStatement(statement)&&raw(statement.expression).includes('sidebarTransition.drawer'))continue;
    if(name==='SidebarRoot'&&ts.isIfStatement(statement)){
      const stmt=statement.thenStatement;
      demand(ts.isExpressionStatement(stmt)&&ts.isBinaryExpression(stmt.expression)&&raw(statement.expression)==='drawer || !collapsed','sidebar width / rail memory');
      const target=raw(stmt.expression.left);
      demand(['lastWideWidth.current','animateRail.current'].includes(target),'sidebar ref '+target);
      // Remember the last expanded geometry even if the next render skips the wide branch.
      body.push(statement);
      continue;
    }
    if(name==='SidebarRoot'&&ts.isExpressionStatement(statement)&&statement.expression.expression?.text==='useModalLayer'){
      const args=statement.expression.arguments.map(raw);
      demand(args.join(',')==='column,drawer && !collapsed,toggleSidebar','drawer modal');
      body.push(statement);continue;
    }
    if(id==='toggle'){
      snippets.add(id);
      templates.push('{#snippet toggle()}'+convert.render(statement.declarationList.declarations[0].initializer)+'{/snippet}');
      continue;
    }
    if(name==='AppFrame'&&['sidebar','overlays','leading','main'].includes(id)){
      const memo=statement.declarationList.declarations[0].initializer;
      demand(memo.expression.text==='useMemo'&&ts.isArrowFunction(memo.arguments[0]),'frame '+id);
      const node=unwrap(memo.arguments[0].body);
      if(containsJsx(node)){
        snippets.add(id);templates.push('{#snippet '+id+'()}'+convert.render(node)+'{/snippet}');continue;
      }
      demand(ts.isCallExpression(node)&&raw(node.expression)==='renderSlot','frame slot');
      slotMemos.add(id);convert.imports.add('ForwardSlot');
    }
    body.push(statement);
  }
  const special=body.filter(s=>name==='SidebarRoot'&&(ts.isIfStatement(s)||ts.isExpressionStatement(s)&&s.expression.expression?.text==='useModalLayer'));
  // Keep the conditional ref writes and the modal effect in original declaration order.
  for(const stmt of special){
    if(ts.isIfStatement(stmt)){
      const ref=raw(stmt.thenStatement.expression.left.expression);
      bindings[ref]=init=>{
        demand(init.expression.text==='useRef','sidebar memory');
        return 'const '+ref+'=popupRef('+raw(init.arguments[0])+');\n$effect.pre(()=>{'+raw(stmt)+'});';
      };
    } else {
      const id='sidebarFocus';
      bindings[id]=init=>{
        demand(raw(init)==='useRef(null)','focus memory');
        return 'const sidebarFocus=popupRef(null);\n$effect(()=>{const node=column.current; if(node && drawer && !collapsed) return attachModal(node,()=>toggleSidebar());});';
      };
    }
  }
  const script=popupBody({...fn,body:{statements:body.filter(s=>!special.includes(s))}},{
    selectors,bindings,callbackDeps:['actions','endDrag'],effectRefs:{frameRef:['const el = frameRef.current']},
  });
  let portalSetup='';
  if(name==='SidebarRoot'){
    from('{provideSidebarPortal}','../sidebar-portal.js');
    const root=unwrap(last.expression).openingElement;
    const handler=key=>raw(demand(root.attributes.properties.find(p=>p.name.text===key),key).initializer.expression);
    demand(handler('onPointerMove')==='trackPointer'&&handler('onPointerEnter')==='trackPointer','sidebar portal pointer target');
    portalSetup='provideSidebarPortal(column,trackPointer,eventTarget=>('+handler('onFocusCapture')+')({target:eventTarget}),'+handler('onPointerLeave')+');';
  }
  const markup=convert.render(last.expression);
  if(original.some(n=>ts.isVariableStatement(n)&&containsJsx(n)&&!snippets.has(symbols(n))))throw Error('Unmapped shell JSX '+name);
  const stylesheet=tree.statements.find(n=>ts.isImportDeclaration(n)&&n.moduleSpecifier.text.endsWith('.css'));
  if(stylesheet)from('css','../ported/'+path.slice(0,path.lastIndexOf('/')+1)+stylesheet.moduleSpecifier.text.slice(2));
  for(const tag of convert.imports)scriptImports.add(importsFor(tag));
  if(convert.helpers.has('primaryClick'))from('{primaryClick}','../primitives/control-dom.js');
  const letProps='let '+args+'=$props();';
  return (helpers.length?'<script module>\n'+helpers.join('\n')+'\n</script>\n':'')
    +'<script>\n'+[...scriptImports,letProps,script,portalSetup].join('\n')+'\n</script>\n'
    +templates.join('\n')+'\n'+markup+'\n';
}

export function shellViews(sources,env) {
  const output=new Map();
  for(const [path,names] of sourcesByView){
    const tree=popupTree(path,sources.get(path));
    const isPublic=n=>n.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword);
    const publicNames=[];
    for(const name of names){
      const fn=namedFunction(tree,name);
      const target=dest+name+'.svelte';
      const code=name==='PanelMoreMenu'?controlledSlotMenu(tree,{path,target,name,components:[{
        from:'@deepseek-ai/dsh-client-ui-primitives/client',export:'IconAppsAddOutlineRegular',named:true,
        target:'app/src/ported/'+primitives+'icons/index.ts',
      }]}):compileView(tree,path,fn,env);
      output.set(target,code);
      if(isPublic(fn))publicNames.push(name);
    }
    let index=publicNames.map(name=>'export {default as '+name+'} from "./'+name+'.svelte";').join('\n')+'\n';
    if(path.endsWith('/FishLogo.tsx')){
      const values=tree.statements.filter(n=>ts.isVariableStatement(n)&&isPublic(n));
      index+='export {'+values.map(symbols).join(', ')+'} from "./FishLogo.svelte";\n';
    }
    const entry=path.split('/').at(-1).replace(/\.tsx?$/,'.js');
    output.set(dest+entry,index);
    if(path.endsWith('ui-directory-picker-native/src/client/flow.ts')){
      output.set('app/src/NativeDirectoryFlow.svelte',output.get(dest+'NativeDirectoryFlow.svelte').replaceAll('from "../','from "./'));
      output.delete(dest+'NativeDirectoryFlow.svelte');
      output.set(dest+entry,index.replace('./NativeDirectoryFlow.svelte','../DirectoryFlow.svelte'));
    }
  }
  return output;
}

