import ts from 'typescript';
import {popupBody,popupTree,namedFunction,raw,requirePopup} from './popup-hooks.mjs';
import {popupMarkup,renderValue} from './popup-markup.mjs';

const chat='packages/client/ui-chat/src/client/',primitive='packages/client/ui-primitives/src/client/';
export const actionView=chat+'chat/MessageIconActions.tsx',calendar=chat+'chat/use-calendar-day.ts',clipboard=primitive+'use-clipboard-copy.ts';
export const actionSources=[actionView,calendar,clipboard];
const base='app/src/transcript-actions/';
const files=new Map([[actionView,['MessageIconActions.svelte','MessageIconActions.svelte.d.ts','index.js','index.d.ts']],
  [calendar,['use-calendar-day.svelte.js','use-calendar-day.svelte.d.ts']],
  [clipboard,['use-clipboard-copy.svelte.js','use-clipboard-copy.svelte.d.ts']]]);
export const actionTargets=path=>(files.get(path)??[]).map(name=>base+name);
const checked=(v,label)=>requirePopup(v,'message actions '+label);
const match=(n,callee)=>ts.isCallExpression(n)&&ts.isIdentifier(n.expression)&&n.expression.text===callee;

function checkImports(tree,contract){
  const remaining=new Map(Object.entries(contract));
  for(const st of tree.statements.filter(ts.isImportDeclaration)){
    const names=remaining.get(st.moduleSpecifier.text),clause=st.importClause;
    const bindings=clause?.namedBindings;
    const value=clause?.name&&!bindings&&clause.name.text==='css'?['default']:
      !clause?.name&&bindings&&ts.isNamedImports(bindings)&&bindings.elements.every(el=>!el.propertyName)?bindings.elements.map(el=>el.name.text):[];
    checked(names&&value.length&&JSON.stringify(value.sort())===JSON.stringify([...names].sort()),'import '+st.moduleSpecifier.text);
    remaining.delete(st.moduleSpecifier.text);
  }
  checked(!remaining.size,'missing imports');
}

// A Svelte hook instance is created once per mounted caller. A returned
// getter tracks a scalar; an object exposes each original result by getter.
function sourceHook(tree,fn){
  checked(tree.statements.every(s=>s===fn||ts.isImportDeclaration(s)),'hook module initialization');
  checked(!fn.parameters.length||fn.parameters.length===1&&ts.isIdentifier(fn.parameters[0].name),'hook input');
  const statements=fn.body.statements,ret=statements.at(-1);
  checked(ts.isReturnStatement(ret)&&ret.expression&&statements.slice(0,-1).every(s=>!ts.isReturnStatement(s)),'hook result');
  const bindings={},states=new Set(),callbacks=new Set(),effects=[],params=fn.parameters.map(p=>p.name.text);
  const namesOf=new Set(params);
  for(const st of statements.slice(0,-1)){
    if(ts.isExpressionStatement(st)){
      const call=st.expression;
      checked(match(call,'useEffect')&&call.arguments.length===2&&ts.isArrowFunction(call.arguments[0])&&
        ts.isArrayLiteralExpression(call.arguments[1])&&!call.arguments[1].elements.length,'mount effect');
      effects.push(call.arguments[0]);continue;
    }
    checked(ts.isVariableStatement(st)&&st.declarationList.flags&ts.NodeFlags.Const&&st.declarationList.declarations.length===1,'hook declaration');
    const d=st.declarationList.declarations[0],init=d.initializer;
    if(match(init,'useState')){
      checked(init.arguments.length===1&&ts.isArrayBindingPattern(d.name)&&d.name.elements.length===2&&
        d.name.elements.every(e=>ts.isBindingElement(e)&&ts.isIdentifier(e.name)),'state');
      const [value,set]=d.name.elements.map(e=>e.name.text);
      states.add(value);namesOf.add(value);namesOf.add(set);
    } else if(match(init,'useRef')){
      checked(ts.isIdentifier(d.name)&&init.arguments.length===1,'ref');
      namesOf.add(d.name.text);
    } else if(match(init,'useCallback')){
      const [cb,deps]=init.arguments;
      checked(ts.isIdentifier(d.name)&&init.arguments.length===2&&ts.isArrowFunction(cb)&&ts.isArrayLiteralExpression(deps)&&
        deps.elements.every(e=>ts.isIdentifier(e)&&(states.has(e.text)||params.includes(e.text))),'callback dependencies');
      const snapshots=deps.elements.map(raw);
      checked(new Set(snapshots).size===snapshots.length,'duplicate callback dependency');
      const capture=n=>{
        if(ts.isIdentifier(n)&&(states.has(n.text)||params.includes(n.text)))checked(snapshots.includes(n.text),'missing callback dependency '+n.text);
        ts.forEachChild(n,capture);
      };
      capture(cb);
      // Each callback closes over the input and state of the render that
      // published it. An older callback retains those old values.
      bindings[d.name.text]=()=> 'let '+d.name.text+' = $derived((('+snapshots.join(', ')+') => '+raw(cb)+')('+snapshots.join(', ')+'));';
      callbacks.add(d.name.text);namesOf.add(d.name.text);
    }else checked(false,'unknown hook local '+raw(d.name));
  }
  function initialOnly(n){
    if(ts.isIdentifier(n))checked(!states.has(n.text)&&!params.includes(n.text),'snapshot read by mount-only effect');
    ts.forEachChild(n,initialOnly);
  }
  effects.forEach(initialOnly);
  const expr=ret.expression;
  let result;
  if(ts.isIdentifier(expr)&&states.has(expr.text))result='return () => '+expr.text+';';
  else{
    checked(ts.isObjectLiteralExpression(expr)&&expr.properties.every(p=>ts.isShorthandPropertyAssignment(p)&&
      (states.has(p.name.text)||callbacks.has(p.name.text))),'hook object');
    result='return { '+expr.properties.map(p=>'get '+p.name.text+'() { return '+p.name.text+'; }').join(', ')+' };';
  }
  const sourceArgs=params.map(p=>'read_'+p);
  checked(sourceArgs.every(p=>!namesOf.has(p)&&!tree.text.includes(p)),'input binding conflict');
  const reads=params.map((p,i)=>'let '+p+'=$derived(typeof '+sourceArgs[i]+'==="function"?'+sourceArgs[i]+'():'+sourceArgs[i]+');');
  return 'export function '+fn.name.text+'('+sourceArgs.join(', ')+') {\n'+[...reads,popupBody(fn,{bindings,inHook:true}),result].join('\n')+'\n}\n';
}

export function transcriptActionFiles(sources){
  const read=p=>popupTree(p,sources.get(p)),types=p=>ts.createSourceFile(p,sources.get(p).toString(),ts.ScriptTarget.Latest,true,p.endsWith('.tsx')?ts.ScriptKind.TSX:ts.ScriptKind.TS);
  const out=new Map(),clock=read(calendar),copy=read(clipboard),tree=read(actionView);
  const wordClock='../client-modules/'+chat+'chat/message-chrome.js';
  checkImports(clock,{react:['useState','useEffect'],'./message-chrome.ts':['startOfLocalDay','msUntilNextLocalMidnight']});
  checkImports(copy,{react:['useState','useCallback','useRef','useEffect'],'./clipboard.ts':['writeClipboard']});
  const [calendarJs,calendarDts]=actionTargets(calendar),[copyJs,copyDts]=actionTargets(clipboard);
  out.set(calendarJs,'import {untrack} from "svelte";\nimport {startOfLocalDay,msUntilNextLocalMidnight} from "'+wordClock+'";\n'+sourceHook(clock,namedFunction(clock,'useCalendarDay')));
  out.set(calendarDts,'export declare function useCalendarDay(): () => number;\n');
  out.set(copyJs,'import {untrack} from "svelte";\nimport {popupRef} from "../primitives/popup-dom.svelte.js";\nimport {writeClipboard} from "../ported/'+primitive+'clipboard.ts";\n'+sourceHook(copy,namedFunction(copy,'useClipboardCopy')));
  const copyType=types(clipboard).statements.find(s=>ts.isInterfaceDeclaration(s)&&s.name.text==='ClipboardCopyState');
  checked(copyType,'clipboard state type');
  out.set(copyDts,copyType.getText()+'\nexport declare function useClipboardCopy(text:string|(()=>string)): ClipboardCopyState;\n');
  const name='MessageIconActions',fn=namedFunction(tree,name),script=[];
  checkImports(tree,{react:['useId'],'@deepseek-ai/dsh-client-ui-primitives/client':['IconBranchOutlineRegular','IconCheckOutlineRegular','IconCopyOutlineRegular','Tooltip','useClipboardCopy'],
    './message-chrome.ts':['formatMessageClock'],'./use-calendar-day.ts':['useCalendarDay'],'./MessageIconActions.module.css':['default']});
  checked(tree.statements.every(s=>s===fn||ts.isImportDeclaration(s)),'view module initialization');
  const markup=popupMarkup(name,{}, {snippets:new Set(['clockEl']),expression:n=>
    ts.isIdentifier(n)&&['usageAction','extraActions'].includes(n.text)?'{@render renderValue('+n.text+')}':undefined});
  const vars=fn.body.statements.filter(ts.isVariableStatement).flatMap(s=>[...s.declarationList.declarations]);
  const clockEl=vars.find(d=>d.name.text==='clockEl');
  const binding=vars.find(d=>ts.isObjectBindingPattern(d.name)&&match(d.initializer,'useClipboardCopy'));
  checked(clockEl&&binding&&raw(binding.name).replaceAll(/\s/g,'')==='{copied,onCopy}'&&raw(binding.initializer.arguments[0])==='text','clipboard consumer');
  script.push(popupBody(fn,{skip:['clockEl'],bindings:{
    day:init=>{checked(match(init,'useCalendarDay')&&!init.arguments.length,'calendar call');return 'const readDay=useCalendarDay();\nlet day=$derived(readDay());';},
    [raw(binding.name)]:()=> 'const clipboard=useClipboardCopy(()=>text);\nlet copied=$derived(clipboard.copied),onCopy=$derived(clipboard.onCopy);'
  }}));
  const body=markup.render(fn.body.statements.at(-1).expression),time=markup.render(clockEl.initializer);
  const controls=[...markup.imports];
  checked(controls.includes('Tooltip')&&controls.every(n=>['Tooltip','IconBranchOutlineRegular','IconCheckOutlineRegular','IconCopyOutlineRegular'].includes(n)),'control owner');
  const [view,viewDts,index,dts]=actionTargets(actionView);
  out.set(view,'<script>\nimport Tooltip from "../primitives/Tooltip.svelte";\nimport {'+controls.filter(n=>n!=='Tooltip').join(',')+'} from "../ported/'+primitive+'icons/index.ts";\nimport css from "../ported/'+chat+'chat/MessageIconActions.module.css";\nimport {formatMessageClock} from "'+wordClock+'";\nimport {useClipboardCopy} from "./use-clipboard-copy.svelte.js";\nimport {useCalendarDay} from "./use-calendar-day.svelte.js";\n'+(markup.helpers.has('primaryClick')?'import {primaryClick} from "../primitives/control-dom.js";\n':'')+'let '+raw(fn.parameters[0].name)+' = $props();\n'+script.join('\n')+'\n</script>\n'+renderValue+'\n{#snippet clockEl()}'+time+'{/snippet}\n'+body+'\n');
  const props=types(actionView).statements.find(s=>ts.isInterfaceDeclaration(s)&&s.name.text===name+'Props');
  checked(props,'public props');
  out.set(index,'export {default as '+name+'} from "./'+name+'.svelte";\n');
  out.set(viewDts,'export {'+name+' as default} from "./index.js";\n');
  out.set(dts,'import type {Component,Snippet} from "svelte";\nimport type {ChatViewSlotProps} from "../client-modules/'+chat+'contract/slots.js";\ntype ViewContent=Snippet|string|number|bigint|boolean|undefined|null|Iterable<ViewContent>|PromiseLike<ViewContent>;\n'+
    props.getText().replaceAll(/\bReactNode\b/g,'ViewContent')+'\nexport declare const '+name+': Component<'+name+'Props>;\n');
  return out;
}
