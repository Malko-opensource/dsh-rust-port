import ts from 'typescript';
import {mountedPartCall} from './product-view-part-call.mjs';
import {browserModule} from './browser-declarations.mjs';
import {documentComponentSetup} from './document-views.mjs';
import {namedFunction, raw, unwrap, popupTree, containsJsx} from './popup-hooks.mjs';
import {popupMarkup} from './popup-markup.mjs';

const base='packages/client/ui-sidebar-files/src/client/';
const dest='app/src/workspace-browser/';
const modules='../client-modules/'+base, originals='../ported/'+base;
const widgets=['FileTree','FileNavigator','FilesBody','FilesTitle','NavigatorToggle','SearchSettings'];
export const workspaceBrowserSources=['index.ts','face.ts','definition.tsx',...widgets.map(n=>n+'.tsx')].map(p=>base+p);
const hookNames=['useFactorySlot','useTabInfo','useContextMenu','useSessions','useStore','useRowWidth','useCanOpen','useSearchPreferences'];
const hooked=Object.fromEntries(hookNames.map(h=>[h,true]));

function check(ok,issue) { if(!ok) throw Error('Unmapped workspace browser source: '+issue); }
function mod(source,name,imports) {
  const tree=ts.createSourceFile(base+name,source.toString(),ts.ScriptTarget.Latest,true);
  return browserModule(tree,{target:dest+name.replace(/\.tsx?$/,'.js'),imports});
}
const storePath='../ported/packages/client/store/src/client/index.ts';
function plugin(source) {
  const imports={'@deepseek-ai/dsh-client-store':storePath,'./definition.tsx':'./definition.js','./face.ts':'./face.js'};
  for(const file of ['search-workspace','search-preferences','store','locales'])imports['./'+file+'.ts']=modules+file+'.js';
  for(const view of widgets.filter(n=>n!=='SearchSettings'))imports['./'+view+'.tsx']='./'+view+'.svelte';
  let code=mod(source,'index.ts',imports);
  for(const name of widgets.filter(n=>n!=='SearchSettings')){
    const from='import { '+name+' } from "./'+name+'.svelte";';
    check(code.includes(from),name+' plugin import');
    code=code.replace(from,'import '+name+' from "./'+name+'.svelte";');
  }
  return code;
}
function face(source) {
  const imports={'@deepseek-ai/dsh-client-store':storePath,'@deepseek-ai/dsh-typert-protocol':'../gateway/protocol/index.js'};
  for(const name of ['store','directory-node','search-tree'])imports['./'+name+'.ts']=modules+name+'.js';
  for(const name of ['navigator-layout','search-rules'])imports['./'+name+'.ts']=originals+name+'.ts';
  return mod(source,'face.ts',imports);
}

function utilities(tree,names) {
  return names.map(name=>{
    const node=tree.statements.find(st=>st.name?.text===name || st.declarationList?.declarations[0].name.text===name);
    check(node && !containsJsx(node),name);
    return 'export '+raw(node);
  }).join('\n')+'\n';
}

const helperImports={
  selectSessionDirectory:'../client-modules/packages/api/session-controller/src/client/sessions/directories.js',
  fileAddressFor:'../ported/packages/util/workspace-path/src/index.ts',
  classifyFileType:'../ported/packages/client/ui-primitives/src/client/file-classification.js',
  matchRanges:modules+'search-tree.js',defaultSearchPreferences:originals+'search-rules.ts',
};
for(const key of ['addRule','defaultRules','isDefaultRules','removeRule','setRuleEnabled'])helperImports[key]=originals+'search-rules.ts';
for(const key of ['DEFAULT_NAVIGATOR_WIDTH','PUSH_FROM','locateFile','navigatorGeometry','relativeFileOf'])helperImports[key]=modules+'store.js';
for(const key of ['failureLine','parentOf','searchDirectories','treeRootOf','workspaceDirectories','workspaceEntries'])helperImports[key]=modules+'workspace-tree.js';
for(const key of ['RESIZE_STEP','emptyHint','moveAlongRows','navigatorMode'])helperImports[key]='./navigation.js';
for(const key of ['levelsOf','orderOf','NO_ENTRIES','EmptyAccessory'])helperImports[key]='./tree.js';
const nativeTags=new Set(['div','button','input','section','aside','p','ul','li','span','label','mark']);
const childNames={Level:'TreeLevel',Entry:'TreeEntry',Name:'TreeName',SearchNotes:'SearchNotes',SearchFailure:'SearchFailure',SearchSettings:'SearchSettings'};

function outputComponent(tree, fnName, owner) {
  const fn=namedFunction(tree,fnName), props=fn.parameters[0].name, declarations=[], setup=[], snippets=[];
  const isTree=owner==='FileTree', componentName=childNames[fnName]??owner;
  const propsName=raw(props);
  const bound=new Set(),partImports=new Set();
  let idCount=0;
  function declareItems(items){
    for(const st of items){
      const d=st.declarationList?.declarations[0];
      if(d && (containsJsx(d.initializer) || raw(d.name)==='navigator')){
        const key=raw(d.name);check(['label','navigator'].includes(key),key);
        bound.add(key);snippets.push('{#snippet '+key+'()}'+render(d.initializer)+'{/snippet}');
      }else if(d && d.initializer?.expression?.text==='useId'){
        if(!idCount)setup.push('const instanceId=$props.id();');
        setup.push('const '+raw(d.name)+'=instanceId+'+JSON.stringify('-'+raw(d.name))+';');idCount++;
      }else declarations.push(st);
    }
  }
  const kit=popupMarkup(fnName,{
    renderSlot:node=>'<ForwardSlot request={'+raw(node)+'}/>',
    renderFactorySlot:node=>'<FactoryOutlet request={'+raw(node)+'}/>',
  },{nativeTags,sourceKeys:true,bubblingFocus:true,componentSpread:new Set(['PathLabel']),
    callbackRefs:new Set(['navigatorRef','bodyRef','inputRef','toggleRef','current ? input.currentRef : undefined']),
    expression(node){
      if(fnName==='FilesBody'){
        const part=mountedPartCall(node,{name:'FilesBodyStatusMarkup',classKey:'status',imports:partImports,
          path:'packages/client/ui-sidebar-files/src/client/FilesBody.tsx',target:'app/src/workspace-browser/FilesBody.svelte'});
        if(part)return part;
      }
      if(bound.has(raw(node)))return '{@render '+raw(node)+'()}';
      if(raw(node)==='text')return '{text}';
    }});
  const render=node=>kit.render(node);
  function body(stmts){
    for(let i=0;i<stmts.length;i++){
      const stmt=stmts[i];
      if(ts.isReturnStatement(stmt)) return render(stmt.expression);
      if(ts.isIfStatement(stmt)){
        const cond=raw(stmt.expression);
        const branch=ts.isBlock(stmt.thenStatement)?stmt.thenStatement.statements:[stmt.thenStatement];
        check(!stmt.elseStatement,'unhandled else in '+fnName);
        const yes=body(branch),no=body(stmts.slice(i+1));
        return '{#if '+cond+'}'+yes+(no?'{:else}'+no:'')+'{/if}';
      }
      declareItems([stmt]);
    }
    return '';
  }
  let markup;
  if(fnName==='Name'){
    // Draw the same unmatched slices and mark ranges in one keyed Svelte list.
    const parts=fn.body.statements;
    check(parts.length===7 && raw(parts[4]).includes('parts.push(<mark') && raw(parts[5]).includes('parts.push(name.slice(at))'),'highlight fragments');
    declareItems([parts[0]]);
    markup='<span class={css.name}>{#each ranges as [start,end], index (start)}{name.slice(index ? ranges[index-1][1] : 0,start)}<mark class={css.match}>{name.slice(start,end)}</mark>{/each}{name.slice(ranges.at(-1)?.[1] ?? 0)}</span>';
  }else markup=body(fn.body.statements);
  let script=documentComponentSetup(declarations,componentName,props,hooked);
  if(fnName==='FileNavigator') {
    // Preserve the upstream local pane record without shadowing the Svelte state rune.
    script=script.replace(/let state =/g,'let paneState =').replace(/\bstate\?\./g,'paneState?.');
  }
  // Native input events carry edits immediately, and focusout is the bubbling DOM blur counterpart.
  markup=markup.replace(/onchange=\{\(event\) => \{ setQuery/g,'oninput={(event) => { setQuery')
    .replace(/onchange=\{\(event\) => \{\s*setText/g,'oninput={(event) => { setText')
    .replaceAll('event.nativeEvent.isComposing','event.isComposing')
    .replaceAll('</input>','').replaceAll('autoFocus={true}','autofocus').replaceAll('autoComplete=','autocomplete=')
    .replaceAll('spellCheck=','spellcheck=');
  if(fnName==='SearchNotes'){
    check(markup.includes('<Button ') && markup.includes('use:attach {...anchorEvents({})}'),'tooltip on component');
    markup=markup.replace('use:attach {...anchorEvents({})}', '{attach} {...anchorEvents({})}');
  }
  if(fnName==='FileNavigator'){
    // Tooltip adds its pointer and focus listeners. The settings button also handles mousedown.
    check(markup.includes('anchorEvents({"onmousedown"'), 'settings focus protection');
    markup=markup.replace('anchorEvents({"onmousedown"', 'composeAnchor(anchorEvents,{"onmousedown"');
    setup.push('const composeAnchor=(events,own)=>({...own,...events(own)});');
    markup=markup.replace('<aside ', '<!-- svelte-ignore a11y_no_noninteractive_element_interactions (Arrow and Escape events bubble from the tree controls.) -->\n<aside ')
      .replace('<div class={css.separator}', '<!-- svelte-ignore a11y_no_noninteractive_tabindex (The separator owns keyboard resizing.) -->\n<div class={css.separator}');
  }
  if(fnName==='SearchSettings'){
    // React focuses on insertion, including a settings pane reopened in the same document.
    check(markup.includes(' autofocus'), 'add-rule autofocus');
    markup=markup.replace(' autofocus', ' {@attach node => { node.focus(); }}');
  }
  const imports=new Set(partImports);
  function named(id,path){imports.add('import {'+id+'} from '+JSON.stringify(path)+';');}
  function component(id,path){imports.add('import '+id+' from '+JSON.stringify(path)+';');}

  const text=[script,...setup,...snippets,markup].join('\n');
  for(const [key,path] of Object.entries(helperImports)) if(new RegExp('\\b'+key+'\\b').test(text))named(key,path);
  if(/\buntrack\b/.test(text))named('untrack','svelte');
  if(/\bpopupRef\b/.test(text))named('popupRef','../primitives/popup-dom.svelte.js');
  if(/\bcontrolRef\b/.test(text))named('controlRef','../primitives/control-dom.js');
  if(/\bnativeControlProps\b/.test(text))named('nativeControlProps','../primitives/control-dom.js');
  if(kit.helpers.has('primaryClick'))named('primaryClick','../primitives/control-dom.js');
  if(/\bclsx\b/.test(text))component('clsx','clsx');
  if(/\bcss\b/.test(text))component('css',originals+(isTree?'FileTree':'FilesBody')+'.module.css');
  for(const [id,path] of [['ForwardSlot','../ForwardSlot.svelte'],['FactoryOutlet','../FactoryOutlet.svelte']]) if(text.includes('<'+id+' '))component(id,path);
  for(const id of kit.imports){
    if(id==='Accessory')continue;
    if(childNames[id])component(id,'./'+childNames[id]+'.svelte');
    else if(id.startsWith('Icon'))named(id,'../ported/packages/client/ui-primitives/src/client/icons/index.ts');
    else if(id==='PathLabel')component(id,'../documents/PathLabel.svelte');
    else {check(['Tooltip','Button','StateDot','FileTypeIcon'].includes(id),'component '+id);component(id,'../primitives/'+id+'.svelte');}
  }
  return ['<script>',...imports,'let '+propsName+'=$props();',...setup,script,'</script>',...snippets,markup,''].join('\n');
}

export function workspaceBrowserViews(sources){
  const source=name=>sources.get(base+name);
  const result=new Map([[dest+'index.js',plugin(source('index.ts'))],[dest+'face.js',face(source('face.ts'))],
    [dest+'definition.js',mod(source('definition.tsx'),'definition.tsx',{'@deepseek-ai/dsh-client-ui-primitives/client':'../guide-artwork.js'})]]);
  for(const name of widgets){
    const file=name+'.tsx',tree=popupTree(file,source(file));
    const components=name==='FileTree'?['Name','Entry','Level','FileTreeView']:name==='FileNavigator'?['FileNavigator','SearchNotes','SearchFailure']:[name];
    if(name==='FileTree'){
      result.set(dest+'tree.js',utilities(tree,['EmptyAccessory','byName','parentOf','levelsOf','orderOf','NO_ENTRIES']));
    }else if(name==='FileNavigator'){
      result.set(dest+'navigation.js',[
        'import {PUSH_FROM} from '+JSON.stringify(modules+'store.js')+';',
        'import {FILL_BELOW} from '+JSON.stringify(originals+'navigator-layout.ts')+';',
        utilities(tree,['RESIZE_STEP','navigatorMode','emptyHint','moveAlongRows']).replaceAll('event.nativeEvent.isComposing','event.isComposing'),
      ].join('\n'));
    }
    for(const fn of components)result.set(dest+(childNames[fn]??name)+'.svelte',outputComponent(tree,fn,name));
  }
  return result;
}
