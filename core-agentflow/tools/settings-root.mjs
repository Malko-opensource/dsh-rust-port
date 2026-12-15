import ts from 'typescript';
import {popupBody,popupTree,namedFunction,raw,requirePopup,containsJsx} from './popup-hooks.mjs';
import {popupMarkup} from './popup-markup.mjs';

export const settingsRootPath='packages/client/ui-settings-general/src/client/SettingsRoot.tsx';
const target='app/src/settings-views/SettingsRoot/';
const selectors=['useStore','useConnectionState','useSections','useOnboardingSteps','useSessions','useDesktopUpdate','useShortcuts','useDocumentPortal'];

export function slotCall(call,render,imports) {
  const name=raw(call.expression),[seat,input,options]=call.arguments;
  requirePopup(ts.isStringLiteral(seat)&&input&&call.arguments.length<=3,'settings slot call');
  const outlet=name==='renderSlot'?'ForwardSlot':'FactoryOutlet';
  imports.add(outlet);
  const snippets=[],fields=[];
  if(options) {
    requirePopup(ts.isObjectLiteralExpression(options),'settings slot options');
    for(const p of options.properties){
      requirePopup(ts.isPropertyAssignment(p),'settings slot option');
      if(['fallback','children'].includes(p.name.text))snippets.push([p.name.text,p.initializer]);
      else fields.push(raw(p));
    }
  }
  const args=[raw(seat),raw(input)];
  if(fields.length)args.push('{'+fields.join(', ')+'}');
  const tag='<'+outlet+' request={'+name+'('+args.join(', ')+')}';
  return snippets.length?tag+'>'+snippets.map(([key,node])=>'{#snippet '+key+'()}'+render(node)+'{/snippet}').join('')+'</'+outlet+'>':tag+' />';
}

export function settingsRoot(source) {
  const tree=popupTree('SettingsRoot.tsx',source);
  const components=new Map();
  for(const n of tree.statements.filter(ts.isImportDeclaration)){
    for(const e of n.importClause?.namedBindings?.elements??[]) {
      if(n.moduleSpecifier.text==='@deepseek-ai/dsh-client-ui-primitives/client') {
        if(e.name.text.startsWith('Icon'))components.set(e.name.text,'../../ported/packages/client/ui-primitives/src/client/icons/index.ts');
        else if(e.name.text!=='useModalLayer')components.set(e.name.text,'../../primitives/'+e.name.text+'.svelte');
      } else if(n.moduleSpecifier.text==='./DesktopUpdateIndicator.tsx')components.set(e.name.text,'../DesktopUpdateIndicator/index.js');
    }
  }
  components.set('SettingsPanel','./SettingsPanel.svelte');
  components.set('FactoryOutlet','../../FactoryOutlet.svelte');
  components.set('ForwardSlot','../../ForwardSlot.svelte');
  const output=new Map();
  const css=tree.statements.find(n=>ts.isImportDeclaration(n)&&n.moduleSpecifier.text.endsWith('.module.css'));
  requirePopup(css?.importClause.name.text==='css','settings root stylesheet');
  for(const name of ['SettingsPanel','SettingsRoot']){
    const fn=namedFunction(tree,name),statements=[...fn.body.statements];
    const last=statements.pop();
    requirePopup(ts.isReturnStatement(last),'settings root result');
    const renderer=popupMarkup(name,{renderSlot:slotCall,renderFactorySlot:slotCall,
      navIcon:n=>'{@render navIcon('+n.arguments.map(raw).join(', ')+')}'});
    let props,script,snippets='',constants='';
    const imports=['import clsx from "clsx";','import css from "../../ported/'+settingsRootPath.slice(0,settingsRootPath.lastIndexOf('/')+1)+css.moduleSpecifier.text.slice(2)+'";'];
    if(name==='SettingsRoot'){
      const members=statements.shift().declarationList.declarations[0];
      requirePopup(ts.isObjectBindingPattern(members.name)&&raw(members.initializer)===raw(fn.parameters[0].name),'settings root props');
      props=raw(members.name);
      const at=statements.findIndex(s=>ts.isVariableStatement(s)&&s.declarationList.declarations[0].name.text==='connectionIndicator');
      const branch=statements[at+1];
      requirePopup(at>=0&&ts.isIfStatement(branch)&&!containsJsx(branch),'connection recovery selection');
      statements.splice(at+1,1);
      script=popupBody({...fn,body:{statements}},{selectors,bindings:{
        connectionIndicator:()=> 'let connectionIndicator = $derived.by(() => { let connectionIndicator;\n'+raw(branch)+'\nreturn connectionIndicator; });',
      }});
      imports.push('import {popupRef} from "../../primitives/popup-dom.svelte.js";','import {untrack} from "svelte";');
      constants=tree.statements.filter(ts.isVariableStatement).map(raw).join('\n');
    } else {
      props=raw(fn.parameters[0].name);
      const modal=statements.find(s=>ts.isExpressionStatement(s)&&s.expression.expression?.text==='useModalLayer');
      requirePopup(modal?.expression.arguments.map(raw).join(',')==='panel,true,onClose','settings modal lifetime');
      script=popupBody({...fn,body:{statements:statements.filter(s=>s!==modal)}},{bindings:{panel:init=>{
        requirePopup(raw(init)==='useRef(null)','settings panel ref');return 'const panel = popupDomRef();';
      }}});
      script+='\n$effect(() => { const element=panel.current; if(element) return attachModal(element, () => onClose()); });';
      imports.push('import {popupDomRef} from "../../primitives/popup-dom.svelte.js";','import {attachModal} from "../../primitives/modal-layer.ts";');
      const icons=namedFunction(tree,'navIcon');
      const parts=[...icons.body.statements],fallback=parts.pop();
      requirePopup(ts.isReturnStatement(fallback)&&parts.every(s=>ts.isIfStatement(s)&&!s.elseStatement&&ts.isReturnStatement(s.thenStatement)),'nav icon selection');
      snippets='{#snippet navIcon('+raw(icons.parameters[0].name)+')}'+parts.map((s,i)=>(i?'{:else if ':'{#if ')+raw(s.expression)+'}'+renderer.render(s.thenStatement.expression)).join('')+'{:else}'+renderer.render(fallback.expression)+'{/if}{/snippet}\n';
    }
    const markup=renderer.render(last.expression);
    for(const tag of renderer.imports){
      if(tag==='Portal'&&name==='SettingsRoot')continue;
      const path=components.get(tag);requirePopup(path,'settings root component '+tag);
      imports.push('import '+(path.endsWith('.svelte')?tag:'{'+tag+'}')+' from '+JSON.stringify(path)+';');
    }
    if(renderer.helpers.has('primaryClick'))imports.push('import {primaryClick} from "../../primitives/control-dom.js";');
    output.set(target+name+'.svelte',(constants?'<script module>\n'+constants+'\n</script>\n':'')
      +'<script>\n'+imports.join('\n')+'\nlet '+props+' = $props();\n'+script+'\n</script>\n'+snippets+markup+'\n');
  }
  output.set(target+'index.js','export {default as SettingsRoot} from "./SettingsRoot.svelte";\n');
  return output;
}
