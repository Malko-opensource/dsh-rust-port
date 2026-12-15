// @vitest-environment jsdom
// Parity of the ui-action-cards port (app/src/action-cards) against the original React components (packages/client/
// ui-action-cards @ 841f76d): each pair mounted natively with the same props (parity.js run/both: React for the original,
// Svelte for the port), normalized DOM including the portaled tooltip, and the calls each made, compared after the
// render and after each step. Bodies register through each side's own registry (registry.ts / registry.js) over the
// same effect-running context. The original package's specs run against the ports in action-cards.test.js.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/action-cards-parity.test.js
import {ORIGINAL_ROOT} from '../../sibling-repos.mjs';
import {afterAll,beforeEach,describe,expect,it} from 'vitest';
import {both,observe,react,translator} from './parity.js';
import {en,zh} from '../../../app/src/ported/packages/client/ui-action-cards/src/client/locales.ts';
import ActionCard from '../../../app/src/action-cards/ActionCard.svelte';
import ActionCardTail from '../../../app/src/action-cards/ActionCardTail.svelte';
import FoldedText from '../../../app/src/action-cards/FoldedText.svelte';
import SettingsRow from '../../../app/src/action-cards/SettingsRow.svelte';
import {ActionCardRegistry} from '../../../app/src/action-cards/registry.js';
import BodyProbe from './action-card-body-probe.svelte';

const O=ORIGINAL_ROOT+'/packages/client/ui-action-cards/src/client/';
const original=await import(/* @vite-ignore */ O+'Card.tsx');
const {SettingsRow:OSettingsRow}=await import(/* @vite-ignore */ O+'SettingsRow.tsx');
const {ActionCardRegistry:ORegistry}=await import(/* @vite-ignore */ O+'registry.ts');

// The original's DOM test environment (scripts/test-dom-environment.ts): a ResizeObserver reporting jsdom's sizes once,
// which the settings row's tooltip needs to show its bubble.
class TestResizeObserver {
  constructor(callback) { this.callback = callback; this.targets = new Set(); }
  observe(target) {
    if (this.targets.has(target)) return;
    this.targets.add(target);
    const width = target instanceof HTMLElement ? target.offsetWidth : 0;
    const height = target instanceof HTMLElement ? target.offsetHeight : 0;
    const size = [{ inlineSize: width, blockSize: height }];
    this.callback([{ target, contentRect: new DOMRectReadOnly(0, 0, width, height), borderBoxSize: size, contentBoxSize: size, devicePixelContentBoxSize: size }], this);
  }
  unobserve(target) { this.targets.delete(target); }
  disconnect() { this.targets.clear(); }
}
const originalObserver=Object.getOwnPropertyDescriptor(globalThis,'ResizeObserver');
beforeEach(()=>{ Object.defineProperty(globalThis,'ResizeObserver',{configurable:true,writable:true,value:TestResizeObserver}); });
afterAll(()=>{ if(originalObserver===undefined) Reflect.deleteProperty(globalThis,'ResizeObserver'); else Object.defineProperty(globalThis,'ResizeObserver',originalObserver); });

/** A context whose effects run at once and return their disposer, as a plugin fiber's do. */
const effects={effect:(run)=>{const dispose=run();return ()=>{dispose?.();};}};
const cardId='card-1';
const proposal={cardId,turn:3,action:'test_action',title:'Counter',brief:'Keep my task count visible.',details:{value:'a'}};
const longBrief='计'.repeat(129)+'👩🏽‍💻'+'\n\n保留完整方案，点击创建后交给 Creator。';

const {React}=await react();
/** A React body with the probe's markup. */
const reactBody=log=>function Body({summary,fallback,act,t,Folded,decision,mode}) {
  if(mode==='fallback') return fallback;
  return React.createElement('div',{'data-body':'probe','data-phase':decision?.phase},summary,
    React.createElement('button',{type:'button',onClick:()=>{void act('start',{value:'x'}).then((result)=>{log.push('body result '+JSON.stringify(result));});}},t('start')),
    React.createElement(Folded,{text:'Details '.repeat(40),expandLabel:'more',collapseLabel:'less'}));
};

/**
 * A promise a step settles, made anew for each framework's run (both runs one after the other): `held.resolve` settles
 * the current run's.
 */
function deferred() {
  const held={promise:undefined,resolve:undefined,fresh() {
    held.promise=new Promise((done)=>{held.resolve=done;});
    return held;
  }};
  return held;
}
/** The body namespace's language for a cached translator; a step switches it. */
const bodyLanguage={current:'en'};
const cachedStart=key=>({en:{start:'Start'},zh:{start:'开始'}})[bodyLanguage.current][key] ?? key;
/** A result list entry as one run uses it. */
const fresh=value=>value?.fresh ? value.fresh() : value;

/**
 * The frame's props for either framework. `results` are what successive `act` calls return: a value, an Error to
 * reject with, or a deferred a step resolves. A body registers through each side's own registry.
 */
function frame({results=[],body=false,mode,dict=en,decision,extra={},language}={}) {
  return (framework,log)=>{
    const queue=results.map(fresh);
    const bodies=new Map();
    if(body) {
      const registry=framework==='react'?new ORegistry(effects):new ActionCardRegistry(effects);
      registry.register({action:'test_action',locale:'testCard',Body:framework==='react'?reactBody(log):BodyProbe});
      for(const [action,value] of registry.source.getSnapshot()) bodies.set(action,{locale:value.locale,
        render:(props,t)=>value.render({...props,mode,log},t)});
    }
    return {proposal,decision,sessionId:'session-1',t:translator(dict),
      act:async(...args)=>{
        log.push('act '+JSON.stringify(args));
        const next=queue.shift();
        if(next instanceof Error) throw next;
        return next?.promise ?? next;
      },
      // With `language`, bind returns one cached translator that reads the current language, as the product locale's
      // bind does; otherwise a new translator per call.
      bind:(locale)=>{log.push('bind '+locale);return language?cachedStart:translator({start:'Start'});},
      useBodies:select=>select(bodies),...extra};
  };
}

// Each click lets the promise chains it starts run out (a macrotask), so both sides show what an awaited write left;
// parity.js's settle then flushes each framework.
const drain=()=>new Promise((resolve)=>{setTimeout(resolve,0);});
const click=(selector)=>async({query,dispatch})=>{const node=query(selector);if(!node)throw Error('no '+selector);dispatch(()=>{node.click();});await drain();};
const clickText=(text)=>async({queryAll,dispatch})=>{const node=queryAll('button').find(button=>button.textContent===text);if(!node)throw Error('no button '+text);dispatch(()=>{node.click();});await drain();};

/** Compare the original and the port over the same props factory and steps. */
async function compare(Original,Port,props,steps=[]) {
  const [expected,actual]=await both(Original,Port,props,steps);
  for(let i=0;i<expected.length;i+=1) expect({step:actual[i]?.step,...actual[i]}).toEqual({step:expected[i].step,...expected[i]});
  expect(actual.length).toBe(expected.length);
  return expected;
}

describe('ActionCard',()=>{
  it('offers only Not now without a body and reports a refusal, lost replies, a rejection and an acceptance',async()=>{
    const pending=deferred();
    const expected=await compare(original.ActionCard,ActionCard,frame({results:[pending,undefined,new Error('disconnected'),{status:'unconfirmed',reason:'closing'},{status:'accepted'}]}),[
      ['dismiss',clickText('Not now')],
      ['refused',async()=>{pending.resolve({status:'refused',reason:'unknown'});await drain();}],
      ['lost',clickText('Not now')],
      ['rejected',clickText('Not now')],
      ['unconfirmed',clickText('Not now')],
      ['accepted',clickText('Not now')],
    ]);
    // While the first dismissal is pending, Not now is disabled.
    expect(expected[1].root[0].children[0].children.at(-1).children[0].attributes.disabled).toBe('');
    expect(expected.at(-1).log.filter(line=>line.startsWith('act')).length).toBe(5);
  });
  it.each([['dismissed'],['finished'],['running']])('shows the fallback of a %s card without actions',async(phase)=>{
    await compare(original.ActionCard,ActionCard,frame({decision:{cardId,action:'test_action',phase}}));
  });
  it('folds a long brief in Chinese and toggles it',async()=>{
    const props=frame({dict:zh});
    const longProps=(framework,log)=>({...props(framework,log),proposal:{...proposal,brief:longBrief}});
    await compare(original.ActionCard,ActionCard,longProps,[['expand',clickText(zh.expandBrief)],['collapse',clickText(zh.collapseBrief)]]);
  });
  it('renders a registered body with the summary, its translator, the fold and a card-bound action',async()=>{
    const expected=await compare(original.ActionCard,ActionCard,frame({body:true,results:[{status:'accepted'}],decision:{cardId,action:'test_action',phase:'running'}}),[
      ['start',clickText('Start')],
      ['expand',clickText('more')],
    ]);
    expect(expected.at(-1).log).toEqual(['bind testCard','act ["card-1","start",{"value":"x"}]','body result {"status":"accepted"}']);
  });
  it('hands a body the fallback, whose Not now dismisses the card',async()=>{
    await compare(original.ActionCard,ActionCard,frame({body:true,mode:'fallback',results:[{status:'accepted'}]}),[['dismiss',clickText('Not now')]]);
  });
  it('re-renders a registered body on a locale change when its namespace translator is cached',async()=>{
    const props=frame({body:true,language:true,decision:{cardId,action:'test_action',phase:'running'}});
    const expected=await compare(original.ActionCard,ActionCard,(framework,log)=>{bodyLanguage.current='en';return props(framework,log);},
      [['zh',async({update})=>{bodyLanguage.current='zh';update({t:translator(zh)});}]]);
    expect(JSON.stringify(expected.at(-1).root)).toContain('开始');
  });
  it('follows a locale change',async()=>{
    await compare(original.ActionCard,ActionCard,frame(),[['zh',async({update})=>{update({t:translator(zh)});}]]);
  });
});

describe('ActionCardTail',()=>{
  const card=(id,turn)=>({...proposal,cardId:id,turn});
  const tailProps=(view,{end=true,closing={},tail=true}={})=>(framework,log)=>({
    ...frame()(framework,log),
    useProjection:(key,select)=>{log.push('projection '+key);return select===undefined?view:select(view);},
    turn:{turn:3,start:undefined,end:end?{type:'turn/end',seq:1,time:0,data:{turn:3,reason:{kind:'max-tokens'}}}:undefined,
      status:end?'closed':'open',steps:[],data:{get:(key)=>{log.push('turn data '+key);return tail?{closing}:undefined;},source:()=>({getSnapshot:()=>undefined,subscribe:()=>()=>{}})}},
  });
  it.each([
    ['no view',undefined,{}],
    ['another turn',{decisions:{},proposals:{earlier:card('earlier',2)}},{}],
    ['the lowest card id',{decisions:{},proposals:{b:card('b',3),a:card('a',3),c:card('c',3)}},{}],
    ['an open turn',{decisions:{},proposals:{a:card('a',3)}},{end:false}],
    ['no closing answer',{decisions:{},proposals:{a:card('a',3)}},{closing:null}],
    ['no turn-tail data',{decisions:{},proposals:{a:card('a',3)}},{tail:false}],
    ['a dismissed card',{decisions:{a:{cardId:'a',action:'test_action',phase:'dismissed'}},proposals:{a:card('a',3)}},{}],
    ['an inherited member id',{decisions:{},proposals:{toString:card('toString',3)}},{}],
  ])('%s',async(_label,view,options)=>{
    await compare(original.ActionCardTail,ActionCardTail,tailProps(view,options));
  });
});

describe('FoldedText',()=>{
  const toggle=[['expand',clickText('more')],['collapse',clickText('less')]];
  it.each([
    ['short text',`Keep my task count visible.\n\nPersist across conversations.\nVerify removal.`,[]],
    ['an exact fit',`${'计'.repeat(129)}👩🏽‍💻a`,[]],
    ['one unit over',`${'计'.repeat(129)}👩🏽‍💻ab`,toggle],
    ['a long mixed text',longBrief,toggle],
    ['Latin text','word '.repeat(80),toggle],
    // Runs of whitespace count as one space in the preview budget and leave the preview; the full text keeps them.
    ['spaced text','word \n\n   '.repeat(60),toggle],
    ['spaced text within the budget','word \n\n   '.repeat(50),[]],
  ])('%s',async(_label,text,steps)=>{
    await compare(original.FoldedText,FoldedText,()=>({text,expandLabel:'more',collapseLabel:'less'}),steps);
  });
});

describe('SettingsRow',()=>{
  /** A config form snapshot store and a writer whose results the steps choose. */
  const row=(snapshot,results=[])=>(framework,log)=>{
    let current={status:'ready',value:{enabled:true},base:{},user:{},revision:0,writable:true,...snapshot};
    const listeners=new Set();
    const source={getSnapshot:()=>current,subscribe:(listener)=>{listeners.add(listener);return ()=>{listeners.delete(listener);};}};
    const queue=results.map(fresh);
    const useCardSettings=observe(source,framework,React);
    return {useCardSettings,t:translator(en),setEnabled:async(enabled)=>{
      log.push('set '+enabled);
      const next=queue.shift();
      if(next instanceof Error) throw next;
      const accepted=await (next?.promise ?? next ?? true);
      if(accepted) {current={...current,value:{enabled}};for(const listener of [...listeners]) listener();}
      return accepted;
    }};
  };
  it('shows the details tooltip and writes a toggle',async()=>{
    const expected=await compare(OSettingsRow,SettingsRow,row({}),[['details',click('button[aria-label]')],['toggle',click('[role=switch]')]]);
    expect(JSON.stringify(expected[1].portals)).toContain(en['settings.details']);
    expect(expected[2].log).toEqual(['set false']);
  });
  it('keeps the value and reports a refused and a failed write',async()=>{
    await compare(OSettingsRow,SettingsRow,row({},[false,new Error('Disconnected')]),[['refused',click('[role=switch]')],['failed',click('[role=switch]')]]);
  });
  it('disables the switch while a write is pending',async()=>{
    const pending=deferred();
    await compare(OSettingsRow,SettingsRow,row({},[pending]),[['pending',click('[role=switch]')],['accepted',async()=>{pending.resolve(true);await drain();}]]);
  });
  it.each([['loading',{status:'loading',value:undefined}],['read-only',{writable:false}],['off',{value:{enabled:false}}]])('%s',async(_label,snapshot)=>{
    await compare(OSettingsRow,SettingsRow,row(snapshot));
  });
});
