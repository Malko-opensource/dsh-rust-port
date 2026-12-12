import ts from 'typescript';
import {popupBody,popupTree,namedFunction,popupHookModule,raw,requirePopup,unwrap} from './popup-hooks.mjs';
import {popupMarkup,renderValue} from './popup-markup.mjs';

export const popupDir='packages/client/ui-primitives/src/client/';
export const popupSources=['Menu.tsx','MenuRow.tsx','SubmenuPanel.tsx','Toast.tsx','pointer-grace.ts','useMenuSubmenu.ts','ConnectionIndicator.tsx','StateDot.tsx'].map(s=>popupDir+s);
const primitive='app/src/primitives/';
const read=(sources,file)=>popupTree(file,sources.get(popupDir+file));
const returnValue=fn=>fn.body.statements.at(-1).expression;
const member=(declarations,name)=>declarations.find(n=>n.name.text===name).initializer;
function attributes(node) {
  const el=ts.isJsxElement(node)?node.openingElement:node;
  return new Map(el.attributes.properties.filter(ts.isJsxAttribute).map(a=>[raw(a.name),a.initializer]));
}

export function popupViews(sources) {
  const output=new Map();
  output.set('app/src/menu-hooks.svelte.js',popupHookModule(sources,popupDir));
  const menu=read(sources,'Menu.tsx'),row=read(sources,'MenuRow.tsx'),sub=read(sources,'SubmenuPanel.tsx'),toast=read(sources,'Toast.tsx');
  const modules=new Map([['Menu',menu],['MenuRow',row],['SubmenuPanel',sub],['Toast',toast],...['StateDot','ConnectionIndicator'].map(name=>[name,read(sources,name+'.tsx')])]);
  // Every behavioral helper is re-emitted from its owner, including timers and fallback focus.
  const columns=namedFunction(row,'menuIconColumns');
  output.set('app/src/menu-columns.js',raw(columns)+'\n');
  const iconFile='../ported/'+popupDir+'icons/index.ts';
  for (const [name,tree] of modules) {
    const fn=namedFunction(tree,name),body=fn.body.statements;
    let props=raw(fn.parameters[0].name);
    if(name==='SubmenuPanel')props=props.replace(/}$/,', enterPortal, leavePortal }');
    const imports=new Set(), moduleLines=[],markup=popupMarkup(name,{},name==='MenuRow' ? {
      expression(node) {
        if(ts.isIdentifier(node) && node.text==='icon') return '{#if icon?.slotKey}<ForwardSlot request={icon} />{:else}{@render renderValue(icon)}{/if}';
      },
    } : {});
    const includes=(...lines)=>lines.forEach(l=>imports.add(l));
    includes('import {nativeControlProps,primaryClick} from "./control-dom.js";');
    if(name==='MenuRow') includes('import ForwardSlot from "../ForwardSlot.svelte";');
    for(const stmt of tree.statements.filter(ts.isImportDeclaration)) {
      const spec=stmt.moduleSpecifier.text;
      if(spec==='clsx')includes(raw(stmt));
      if(spec.endsWith('.module.css'))includes('import css from "../ported/'+popupDir+spec.slice(2)+'";');
    }
    let extra='',extraBefore='',snippets='',componentBody;
    if(name==='Menu') {
      includes('import {untrack} from "svelte";','import {popupDomRef,popupRef,observeExternalAnchor} from "./popup-dom.svelte.js";',
        'import {useMenuSubmenu,usePointerGrace,menuHoverAllowed} from "../menu-hooks.svelte.js";',
        'import {menuIconColumns} from "../menu-columns.js";','import {isBehindModal} from "./modal-layer.ts";',
        ...['touchModality:input-modality','observeComposition:keyboard-composition','focusWithoutRing:focus'].map(pair=>{
          const [name,file]=pair.split(':');return 'import {'+name+'} from "../ported/'+popupDir+file+'.ts";';
        }));
      moduleLines.push(raw(namedFunction(menu,'menuButtons')));
      const declarations=body.filter(ts.isVariableStatement).flatMap(s=>[...s.declarationList.declarations]);
      const rowRenderer=member(declarations,'renderEntry'),[decoration,hasSub,entry]=rowRenderer.body.statements;
      requirePopup(rowRenderer.body.statements.length===3&&ts.isIfStatement(decoration)&&ts.isReturnStatement(decoration.thenStatement)
        &&ts.isVariableStatement(hasSub)&&ts.isReturnStatement(entry),'row renderer');
      const local=hasSub.declarationList.declarations[0];
      snippets+='{#snippet renderEntry('+rowRenderer.parameters.map(p=>raw(p.name)).join(', ')+')}{#if '+raw(decoration.expression)+'}'
        +markup.render(decoration.thenStatement.expression)+'{:else}{@const '+raw(local.name)+' = '+raw(local.initializer)+'}'
        +markup.render(entry.expression,{key:'entry.id'})+'{/if}{/snippet}\n';
      for(const n of ['rows','list'])snippets+='{#snippet '+n+'()}'+markup.render(member(declarations,n))+'{/snippet}\n';
      componentBody=popupBody(fn,{skip:['rows','list','renderEntry']});
      const attrs=attributes(unwrap(returnValue(fn)));
      requirePopup(attrs.has('onPointerLeave')&&attrs.has('onPointerEnter'),'portal hover');
      extra='function enterPortal(event) { ('+raw(attrs.get('onPointerEnter').expression)+')?.(event); }\n'
        +'function leavePortal(event) { const next=event.relatedTarget; if(next instanceof Node && (rootRef.current?.contains(next) || listRef.current?.contains(next) || submenu.contains(next))) return; ('+raw(attrs.get('onPointerLeave').expression)+')?.(event); }';
    } else if(name==='SubmenuPanel') {
      includes('import {menuIconColumns} from "../menu-columns.js";','import {menuHoverAllowed} from "../menu-hooks.svelte.js";');
      moduleLines.push(raw(namedFunction(sub,'anchors')));
      componentBody=popupBody(fn);
    } else if(name==='Toast') {
      for(const stmt of tree.statements.filter(ts.isVariableStatement))moduleLines.push(raw(stmt));
      includes('import {untrack} from "svelte";','import {popupRef,createBodyPortal} from "./popup-dom.svelte.js";');
      // The layout effect only keeps a callback ref fresh. A read-through ref has the same lifetime.
      const mirror=body.find(s=>ts.isExpressionStatement(s)&&s.expression.expression?.text==='useLayoutEffect'
        &&s.expression.arguments[0].getText().includes('latestOnDone.current = onDone'));
      requirePopup(mirror&&mirror.expression.arguments[1].getText()==='[onDone]','toast handler identity');
      const withoutMirror={...fn,body:{statements:body.filter(s=>s!==mirror)}};
      extra='const bodyPortal=createBodyPortal();';
      componentBody=popupBody(withoutMirror,{bindings:{latestOnDone:init=>{
        requirePopup(raw(init)==='useRef(onDone)','toast completion handler');return 'const latestOnDone={get current(){return onDone;}};';
      }}});
    } else if(name==='ConnectionIndicator'||name==='StateDot') {
      if(name==='ConnectionIndicator'){
        includes('import {untrack} from "svelte";');
        moduleLines.push(raw(tree.statements.find(n=>ts.isVariableStatement(n)&&n.declarationList.declarations[0].name.text==='EXIT_MS')));
      } else {
        includes('import {controlRef} from "./control-dom.js";');
        moduleLines.push(...['syncSpinner','pinSpinner'].map(n=>raw(namedFunction(tree,n))));
      }
      componentBody=popupBody({...fn,body:{statements:body.filter(s=>!ts.isIfStatement(s))}});
      if(name==='ConnectionIndicator'){
        // A binding named `state` turns `$state` into a store subscription: the prop is renamed locally, and the
        // rendered copy starts from the prop without tracking it.
        requirePopup(/^\{ state, /.test(props)&&componentBody.includes('$state.raw(state)'),'connection state prop');
        props=props.replace(/^\{ state, /,'{ state: connection, ');
        componentBody=componentBody.replace('$state.raw(state)','$state.raw(untrack(() => connection))').replace(/(?<![\w$.])state\b/g,'connection');
        extraBefore='// The prop is renamed locally: a binding named `state` turns `$state` into a store subscription.\n';
      }
    } else componentBody=popupBody(fn);
    let rendered=markup.render(returnValue(fn));
    for(const branch of [...body].filter(ts.isIfStatement).reverse()){
      const whenTrue=ts.isBlock(branch.thenStatement)?branch.thenStatement.statements[0]:branch.thenStatement;
      requirePopup(!branch.elseStatement&&ts.isReturnStatement(whenTrue)&&(!ts.isBlock(branch.thenStatement)||branch.thenStatement.statements.length===1),'early popup return');
      rendered='{#if '+raw(branch.expression)+'}'+markup.render(whenTrue.expression)+'{:else}'+rendered+'{/if}';
    }
    for(const tag of markup.imports) {
      if(tag.startsWith('Icon'))includes('import { '+tag+' } from '+JSON.stringify(iconFile)+';');
      else {
        requirePopup(['MenuRow','MenuDecoration','MenuSurface','Tooltip','ShortcutKeys','SubmenuPanel','SearchField','StateDot'].includes(tag),'component '+tag);
        includes('import '+tag+' from "./'+tag+'.svelte";');
      }
    }
    output.set(primitive+name+'.svelte',(moduleLines.length?'<script module>\n'+moduleLines.join('\n')+'\n</script>\n':'')
      +'<script>\n'+[...imports].join('\n')+'\n'+extraBefore+'let '+props+' = $props();\n'+componentBody+'\n'+extra+'\n</script>\n'
      +renderValue+'\n'+snippets+rendered+'\n');
  }
  const decoration=namedFunction(row,'renderMenuDecoration');
  const decor=popupMarkup('MenuDecoration').render(returnValue(decoration),{key:'entry.id'});
  output.set(primitive+'MenuDecoration.svelte','<script>\nimport css from "../ported/'+popupDir+'Menu.module.css";\nlet {entry}=$props();\n</script>\n'+renderValue+'\n'+decor+'\n');
  const button=namedFunction(menu,'MenuItemButton'), element=unwrap(returnValue(button));
  requirePopup(ts.isJsxSelfClosingElement(element)&&element.tagName.text==='MenuRow','menu item delegate');
  const attrs=element.attributes.properties.map(p=>ts.isJsxSpreadAttribute(p)?'{...'+raw(p.expression)+'}':raw(p.name)+'={'+raw(p.initializer.expression)+'}');
  output.set(primitive+'MenuItemButton.svelte','<script>\nimport MenuRow from "./MenuRow.svelte";\nlet '+raw(button.parameters[0].name)+'=$props();\n</script>\n<MenuRow '+attrs.join(' ')+'/>\n');
  return output;
}
