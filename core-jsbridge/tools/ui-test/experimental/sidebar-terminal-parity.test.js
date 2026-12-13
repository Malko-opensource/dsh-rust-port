// @vitest-environment jsdom
// React-vs-Svelte parity of the ui-sidebar-terminal views (packages/client/ui-sidebar-terminal @ 841f76d) and
// app/src/sidebar-terminal, with the real xterm.js on both sides (the original's install for React, the product's
// @xterm/xterm 6.0.0 and @xterm/addon-fit 0.11.0 for Svelte): the same props and steps, normalized DOM (parity.js) and the
// calls each side makes on a recording terminal model. Covers Korean IME composition in the terminal body and in the
// title rename, wide characters in output and input, and the guide's shell picker menu.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/sidebar-terminal-parity.test.js
import {afterEach,beforeAll,expect,test,vi} from 'vitest';
import {flushSync} from 'svelte';
import {both,createSnapshotStore,observe,translator} from './parity.js';
import {bindSnapshotSelector} from '../../../app/src/sidebar-snapshot.js';
import {TerminalBody as ReactBody} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/terminal.tsx';
import {TerminalTitle as ReactTitle} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/TerminalTitle.tsx';
import {TerminalGuide as ReactGuide} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/TerminalGuide.tsx';
import {TerminalCleanup as ReactCleanup} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/TerminalCleanup.tsx';
import {TerminalRecovery as ReactRecovery} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/TerminalRecovery.tsx';
import {en} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/locales.ts';
// The module instance the original's terminal.tsx imports: its package's own specifier, resolved like the spec's.
import * as OriginalXterm from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/node_modules/@xterm/xterm';
import * as ProductXterm from '@xterm/xterm';
import SvelteBody from '../../../app/src/sidebar-terminal/TerminalBody.svelte';
import SvelteTitle from '../../../app/src/sidebar-terminal/TerminalTitle.svelte';
import SvelteGuide from '../../../app/src/sidebar-terminal/TerminalGuide.svelte';
import SvelteCleanup from '../../../app/src/sidebar-terminal/TerminalCleanup.svelte';
import SvelteRecovery from '../../../app/src/sidebar-terminal/TerminalRecovery.svelte';

const t=translator(en);
const info={id:'terminal',title:'bash',shell:{path:'/bin/bash',name:'bash',args:['-i']},cwd:'/workspace',cols:80,rows:24,
  state:'running',exitCode:null,origin:'user',control:'user'};
const environment={cwd:'/workspace',maxCols:200,maxRows:100,scrollback:1000,maxInputBytes:1000,maxBufferedBytes:100_000};
const theme={preference:'light',fontSizes:{text:14,code:11,terminal:13},fontFamilies:{text:'',code:'',terminal:''},
  active:{id:'light',colorScheme:'light',tokens:{}},themes:[],revision:0};
const wait=ms=>new Promise(resolve=>{setTimeout(resolve,ms);});

// The xterm instance each framework opened, for reading its buffer.
const opened=[];
beforeAll(()=>{
  for(const module of [OriginalXterm,ProductXterm]) {
    const open=module.Terminal.prototype.open;
    module.Terminal.prototype.open=function(node){opened.push(this);return open.call(this,node);};
  }
  // jsdom has no matchMedia, which xterm's DOM renderer reads for the device pixel ratio.
  window.matchMedia??=()=>({matches:false,addListener(){},removeListener(){},addEventListener(){},removeEventListener(){}});
});
// A failed run leaves its tree mounted; clear it so the next case's portals are its own.
afterEach(()=>{opened.length=0;document.body.removeAttribute('data-dockkit-tab');document.body.replaceChildren();});

/** Per-run fixtures: the view store, theme store and a model that logs each call. */
let current;
function fixtures(initial,log,onMount) {
  const store=createSnapshotStore(initial);
  const themes=createSnapshotStore(theme);
  const model={
    mount:()=>{log.push(['mount']);onMount?.(store);return ()=>{log.push(['detach']);};},
    refresh:async()=>{log.push(['refresh']);}, connect:()=>{log.push(['connect']);},
    write:(data,typed)=>{log.push(['write',data,typed]);}, resize:(cols,rows)=>{log.push(['resize',cols,rows]);},
    acknowledge:revision=>{log.push(['acknowledge',revision]);}, rename:async title=>{log.push(['rename',title]);},
  };
  const openTab=(...args)=>{log.push(['openTab',...args]);};
  current={store,themes,model};
  return {store,themes,model,openTab};
}
function terminalProps(initial,onMount) {
  return (framework,log,React)=>{
    const {store,themes,model,openTab}=fixtures(initial,log,onMount);
    const useTerminal=framework==='react'
      ?(_key,select)=>{const value=React.useSyncExternalStore(store.subscribe,store.getSnapshot);return select===undefined?value:select(value);}
      :(()=>{const read=bindSnapshotSelector(store);return (_key,select)=>read(select??(value=>value));})();
    return {useTabInfo:()=>({tab:{id:'tab',title:'Terminal',visible:true,actions:{openTab}}}),
      useTerminal,useTheme:observe(themes,framework,React),view:()=>model,t};
  };
}
/** The screen's xterm subtree differs only by xterm's own instance-numbered classes: replaced by its accessible input. */
function prune(node) {
  if(node===null || typeof node!=='object') return node;
  if(node.tag==='div' && node.attributes.class==='screen') {
    const textarea=find(node,child=>child.tag==='textarea');
    // The cursor colors land in its style on xterm's render frame, whose timing differs between runs: compared after
    // waiting for a frame in the wide-character case (screenStyle).
    const {style:_style,...attributes}=node.attributes;
    return {...node,attributes,children:['<xterm '+JSON.stringify(textarea?.attributes['aria-label'])+'>']};
  }
  return {...node,children:node.children.map(prune)};
}
function find(node,match) {
  if(node===null || typeof node!=='object') return undefined;
  if(match(node)) return node;
  for(const child of node.children) { const found=find(child,match); if(found) return found; }
  return undefined;
}
const pruned=records=>records.map(record=>({...record,root:record.root.map(prune),portals:record.portals.map(prune)}));
/** The buffer the screen shows, read from the xterm instance the run opened. */
const screen=()=>{
  const xterm=opened.at(-1);
  const buffer=xterm.buffer.active;
  return {lines:[0,1,2].map(row=>buffer.getLine(row)?.translateToString(true)),cursor:[buffer.cursorX,buffer.cursorY],
    screenStyle:xterm.element?.parentElement?.style.cssText,
    widths:[...'한글テスト😀'].map((_char,index)=>buffer.getLine(0)?.getCell(index*2)?.getWidth())};
};
const textarea=()=>document.querySelector('.xterm-helper-textarea');
function fire(target,type,init={},Kind=Event) {
  const event=new Kind(type,{bubbles:true,cancelable:true,...init});
  for(const [key,value] of Object.entries(init)) if(!(key in event) || event[key]!==value) Object.defineProperty(event,key,{value});
  target.dispatchEvent(event);
}
/** One IME composition on the focused helper textarea as Chrome reports it: each update rewrites the composed text. */
async function compose(target,steps,commit) {
  fire(target,'keydown',{key:'Process',code:'KeyG',keyCode:229,isComposing:false},KeyboardEvent);
  fire(target,'compositionstart',{data:''},CompositionEvent);
  const base=target.value;
  for(const text of steps) {
    fire(target,'keydown',{key:'Process',keyCode:229,isComposing:true},KeyboardEvent);
    target.value=base+text;
    fire(target,'compositionupdate',{data:text},CompositionEvent);
    fire(target,'input',{data:text,inputType:'insertCompositionText',isComposing:true},InputEvent);
  }
  target.value=base+commit;
  fire(target,'compositionend',{data:commit},CompositionEvent);
  fire(target,'keyup',{key:'Process',keyCode:229},KeyboardEvent);
  await wait(20);
}

test('terminal body statuses, buttons and errors render alike across the view phases', async()=>{
  const states=[
    ['failed',{phase:'failed',writable:false,environment,error:'unavailable'}],
    ['disconnected',{phase:'disconnected',writable:false,environment,info,error:'socket closed'}],
    ['read-only',{phase:'connected',writable:false,environment,info}],
    ['exited',{phase:'connected',writable:false,environment,info:{...info,state:'exited',exitCode:5}}],
    ['missing',{phase:'failed',writable:false,environment,issue:'missingTerminal',error:'raw'}],
    ['unknown issue',{phase:'failed',writable:false,environment,issue:'inputFull',error:'raw'}],
    ['closed',{phase:'closed',writable:false,environment,info}],
    ['absent',undefined],
  ];
  const steps=states.map(([label,state])=>[label,async()=>{current.store.set(state);}]);
  steps.push(['reconnect click',async()=>{current.store.set({phase:'disconnected',writable:false,environment,info});await Promise.resolve();
    flushSync();document.querySelector('[role=status] button').click();}]);
  const [expected,actual]=await both(ReactBody,SvelteBody,terminalProps({phase:'loading',writable:false}),steps);
  expect(pruned(actual)).toEqual(pruned(expected));
  expect(expected.at(-1).log).toContainEqual(['connect']);
});

test('Korean IME composition in the terminal sends only the committed syllables, as typed input', async()=>{
  const state={phase:'connected',writable:true,environment,info};
  const steps=[
    ['focus',async()=>{textarea().focus();}],
    ['compose 한',async()=>{await compose(textarea(),['ㅎ','하','한'],'한');}],
    ['compose 글',async()=>{await compose(textarea(),['ㄱ','그','글'],'글');}],
    ['Enter',async()=>{fire(textarea(),'keydown',{key:'Enter',code:'Enter',keyCode:13},KeyboardEvent);await wait(5);}],
  ];
  const [expected,actual]=await both(ReactBody,SvelteBody,terminalProps(state),steps);
  expect(pruned(actual)).toEqual(pruned(expected));
  const writes=expected.at(-1).log.filter(entry=>entry[0]==='write');
  // Sanity of the original run: two committed syllables (no jamo or partial syllables) and Enter, all typed.
  expect(writes).toEqual([['write','한',true],['write','글',true],['write','\r',true]]);
});

test('wide characters keep two cells in the screen and pass through input unchanged', async()=>{
  const snapshot={type:'snapshot',writable:true,sequence:0,info,screen:'한글テスト😀\r\n漢字'};
  const state={phase:'connected',writable:true,environment,info,render:{revision:1,frame:snapshot}};
  const screens={};
  const steps=[
    ['written',async({framework})=>{await wait(20);screens[framework]=[screen()];}],
    ['output',async({framework})=>{current.store.set({...state,render:{revision:2,frame:{type:'output',sequence:1,data:'\r\n가나다'}}});
      await wait(20);screens[framework].push(screen());}],
    ['input',async({framework})=>{opened.at(-1).input('한글😀',false);await wait(5);screens[framework].push(screen());}],
  ];
  const [expected,actual]=await both(ReactBody,SvelteBody,terminalProps(state),steps);
  expect(pruned(actual)).toEqual(pruned(expected));
  expect(screens.svelte).toEqual(screens.react);
  expect(screens.react[1].lines).toEqual(['한글テスト😀','漢字','가나다']);
  // xterm's default Unicode 6 tables give the emoji one cell; neither side loads the unicode11 addon.
  expect(screens.react[0].widths).toEqual([2,2,2,2,2,1]);
  expect(screens.react[1].screenStyle).toContain('--terminal-cursor');
  expect(expected.at(-1).log.filter(entry=>entry[0]==='write')).toEqual([['write','한글😀',false]]);
});

test('Korean composition in the title rename commits only after composition, on a plain Enter', async()=>{
  const state={phase:'connected',writable:true,environment,info:{...info,title:'bash'}};
  const input=()=>document.querySelector('input');
  const steps=[
    ['edit',async()=>{fire([...document.querySelectorAll('span')].find(node=>node.textContent==='bash'),'dblclick',{},MouseEvent);}],
    ['compose',async()=>{
      const field=input();
      field.value='';
      fire(field,'compositionstart',{data:''},CompositionEvent);
      for(const text of ['ㅌ','터','터ㅁ','터미','터미ㄴ','터미널']) {
        fire(field,'keydown',{key:'Process',keyCode:229,isComposing:true},KeyboardEvent);
        field.value=text;
        fire(field,'input',{data:text,inputType:'insertCompositionText',isComposing:true},InputEvent);
      }
    }],
    ['Enter while composing',async()=>{fire(input(),'keydown',{key:'Enter',keyCode:229,isComposing:true},KeyboardEvent);}],
    // Some engines report the composition only through isComposing, with the key's own keyCode.
    ['Enter flagged composing',async()=>{fire(input(),'keydown',{key:'Enter',keyCode:13,isComposing:true},KeyboardEvent);}],
    ['Enter reported as 229',async()=>{fire(input(),'keydown',{key:'Enter',keyCode:229,isComposing:false},KeyboardEvent);}],
    ['commit',async()=>{fire(input(),'compositionend',{data:'터미널'},CompositionEvent);}],
    ['Enter',async()=>{fire(input(),'keydown',{key:'Enter',keyCode:13,isComposing:false},KeyboardEvent);}],
  ];
  // The title finds its chip when it mounts: the dockkit tab attribute is on an ancestor (body) before each render.
  const props=terminalProps(state);
  const [expected,actual]=await both(ReactTitle,SvelteTitle,(...args)=>{document.body.setAttribute('data-dockkit-tab','tab');return props(...args);},steps);
  expect(actual).toEqual(expected);
  expect(expected.at(-1).log.filter(entry=>entry[0]==='rename')).toEqual([['rename','터미널']]);
  expect(expected[3].root.some(node=>node.tag==='input')).toBe(true);
});

test('the guide shell picker loads, marks the remembered shell and opens the chosen one', async()=>{
  const choices={shells:[{name:'bash',path:'/bin/bash',args:['-i']},{name:'zsh',path:'/bin/zsh',args:['-i']},{name:'fish',path:'/opt/fish',args:[]}],
    selectedShell:'/bin/zsh'};
  let fail=true;
  const props=(framework,log,React)=>{
    fail=true;
    const shortcuts=createSnapshotStore([{id:'terminal.new',label:en.new,aliases:[],binding:null,modified:false,conflicts:[],issue:null,keys:['Ctrl','`'],aria:'Control+`'}]);
    return {title:en.new,description:en.description,kind:'terminal',t,useShortcuts:observe(shortcuts,framework,React),
      useTabInfo:()=>({tab:{id:'tab-guide',actions:{openTab:(...args)=>{log.push(['openTab',...args]);}}}}),
      loadShells:async signal=>{log.push(['loadShells']);signal.addEventListener('abort',()=>{log.push(['aborted']);});
        if(fail){fail=false;throw new Error('offline');} return choices;},
      selectShell:path=>{log.push(['selectShell',path]);}};
  };
  const trigger=()=>document.querySelector(`button[aria-label="${en.shell}"]`);
  const item=name=>[...document.querySelectorAll('[role=menuitem]')].find(node=>node.textContent.includes(name));
  const steps=[
    ['open',async()=>{trigger().click();await wait(5);}],
    ['retry',async()=>{item(en.retry).click();await wait(5);}],
    ['arrow',async()=>{fire(document.querySelector('[role=menu]'),'keydown',{key:'ArrowDown'},KeyboardEvent);}],
    ['choose fish',async()=>{item('fish').click();}],
    ['reopen',async()=>{trigger().click();await wait(5);}],
    ['escape',async()=>{fire(document.querySelector('[role=menu]'),'keydown',{key:'Escape'},KeyboardEvent);}],
    ['main button',async()=>{document.querySelector('button[aria-keyshortcuts]').click();}],
  ];
  const [expected,actual]=await both(ReactGuide,SvelteGuide,props,steps);
  expect(actual).toEqual(expected);
  expect(expected.at(-1).log).toEqual(expect.arrayContaining([['selectShell','/opt/fish'],
    ['openTab','terminal',{replaceTab:true,params:{shellPath:'/opt/fish'}}],['openTab','terminal',{replaceTab:true}]]));
});

test('cleanup notices and the recovery retry render alike', async()=>{
  const failures=createSnapshotStore([]);
  const cleanupProps=(framework,log,React)=>({useCloseFailures:observe(failures,framework,React),t,retryClose:id=>{log.push(['retryClose',id]);}});
  const cleanupSteps=[
    ['failed',async()=>{failures.set([{id:'build',title:'Build',message:'Host unavailable'},{id:'테스트',title:'테스트 터미널',message:'종료 실패'}]);}],
    ['retry second',async()=>{document.querySelectorAll('[role=alert] button')[1].click();}],
    ['cleared',async()=>{failures.set([]);}],
  ];
  const [expectedCleanup,actualCleanup]=await both(ReactCleanup,SvelteCleanup,cleanupProps,cleanupSteps);
  expect(actualCleanup).toEqual(expectedCleanup);
  let calls=0;
  const recoveryProps=(framework,log)=>{calls=0;return {t,restore:async()=>{log.push(['restore',++calls]);if(calls===1) throw new Error('Host unavailable');}};};
  const [expectedRecovery,actualRecovery]=await both(ReactRecovery,SvelteRecovery,recoveryProps,[
    ['failed',async()=>{await wait(5);}],['retry',async()=>{document.querySelector('button').click();await wait(5);}]]);
  expect(actualRecovery).toEqual(expectedRecovery);
  expect(expectedRecovery[1].root[0].attributes.title).toBe('Terminal recovery failed: Host unavailable');
});

test('the plugin module reaches xterm only through the lazily imported terminal body', async()=>{
  const {readFileSync}=await import('node:fs');
  const {resolve,dirname}=await import('node:path');
  const root=resolve(import.meta.dirname,'../../../app/src');
  const seen=new Set();
  const visit=file=>{
    if(seen.has(file)) return;
    seen.add(file);
    const text=readFileSync(file,'utf8');
    for(const [,specifier] of text.matchAll(/^\s*import\s[^'"]*['"]([^'"]+)['"]/gm)) if(specifier.startsWith('.')) {
      const target=resolve(dirname(file),specifier);
      if(target.startsWith(root+'/sidebar-terminal')) visit(target);
    }
  };
  visit(root+'/sidebar-terminal-plugin.js');
  const statics=[...seen].map(file=>readFileSync(file,'utf8'));
  expect(statics.some(text=>text.includes('@xterm/'))).toBe(false);
  expect(readFileSync(root+'/sidebar-terminal/LazyTerminalBody.svelte','utf8')).toMatch(/import\('\.\/TerminalBody\.svelte'\)/);
  expect(readFileSync(root+'/sidebar-terminal/TerminalScreen.svelte','utf8')).toMatch(/from '@xterm\/xterm'/);
});

test('a remounted body paints the retained frame before mount() reconnects and clears it', async()=>{
  // TerminalView.mount() on a view with info calls connect(), which clears `render` until the next snapshot.
  const reconnect=store=>{store.set({...store.getSnapshot(),phase:'connecting',writable:false,render:undefined});};
  const snapshot={type:'snapshot',writable:true,sequence:4,info,screen:'kept 화면\r\n$ '};
  const state={phase:'connected',writable:true,environment,info,render:{revision:3,frame:snapshot}};
  const screens={};
  const [expected,actual]=await both(ReactBody,SvelteBody,terminalProps(state,reconnect),[
    ['painted',async({framework})=>{await wait(20);screens[framework]=screen();}]]);
  expect(pruned(actual)).toEqual(pruned(expected));
  expect(screens.svelte.lines).toEqual(screens.react.lines);
  expect(screens.react.lines[0]).toBe('kept 화면');
  expect(expected.at(-1).log).toContainEqual(['mount']);
});

test('a host title arriving while the rename field is open behaves as the original', async()=>{
  const state={phase:'connected',writable:true,environment,info:{...info,title:'bash'}};
  const input=()=>document.querySelector('input');
  const retitle=title=>async()=>{current.store.set({...current.store.getSnapshot(),info:{...info,title},title});};
  const edit=async()=>{fire([...document.querySelectorAll('span')].find(node=>node.textContent==='bash'),'dblclick',{},MouseEvent);};
  const props=terminalProps(state);
  const chip=(...args)=>{document.body.setAttribute('data-dockkit-tab','tab');return props(...args);};
  // A clean field, then one the person has typed in.
  const [expectedClean,actualClean]=await both(ReactTitle,SvelteTitle,chip,[
    ['edit',edit],['host title',retitle('server')],
    ['Enter',async()=>{fire(input(),'keydown',{key:'Enter',keyCode:13},KeyboardEvent);}]]);
  expect(actualClean).toEqual(expectedClean);
  const [expectedTyped,actualTyped]=await both(ReactTitle,SvelteTitle,chip,[
    ['edit',edit],['typed',async()=>{input().value='내 터미널';fire(input(),'input',{data:'내 터미널',inputType:'insertText'},InputEvent);}],
    ['host title',retitle('server')],
    ['Enter',async()=>{fire(input(),'keydown',{key:'Enter',keyCode:13},KeyboardEvent);}]]);
  expect(actualTyped).toEqual(expectedTyped);
  expect(expectedTyped.at(-1).log.filter(entry=>entry[0]==='rename')).toEqual([['rename','내 터미널']]);
});
