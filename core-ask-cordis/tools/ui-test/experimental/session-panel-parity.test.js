// @vitest-environment jsdom
// Parity of the ui-session-panel port (app/src/session-panel) against the original React components (packages/client/
// ui-session-panel @ 841f76d): each pair mounted natively with the same props (parity.js run/both: React for the
// original, Svelte for the port), normalized DOM including portaled tooltips, and the calls each made, compared after
// the render and after each step. The panel's state is the real SessionPanelState of each run, its dock probe measured
// by a ResizeObserver whose width a step sets. Child slots go through parity.js childSlots: the product's dispatcher
// for the port, the original dispatcher's markup for the original. The original package's specs run against the ports
// in session-panel.test.js.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/session-panel-parity.test.js
import {afterAll,afterEach,beforeEach,describe,expect,it,vi} from 'vitest';
import {both,childSlots,observe,translator} from './parity.js';
import {en,zh} from '../../../app/src/ported/packages/client/ui-session-panel/src/client/locales.ts';
import {SessionPanelState} from '../../../app/src/client-modules/packages/client/ui-session-panel/src/client/visibility.js';
import SessionPanel from '../../../app/src/session-panel/SessionPanel.svelte';
import SessionPanelToggle from '../../../app/src/session-panel/SessionPanelToggle.svelte';
import ProjectRow from '../../../app/src/session-panel/ProjectRow.svelte';
import PanelFold from '../../../app/src/session-panel/PanelFold.svelte';
import PanelDetails from '../../../app/src/session-panel/PanelDetails.svelte';
import EnvironmentSection from '../../../app/src/session-panel/EnvironmentSection.svelte';

const {SessionPanel:OSessionPanel}=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/SessionPanel.tsx');
const {SessionPanelToggle:OToggle}=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/SessionPanelToggle.tsx');
const {ProjectRow:OProjectRow}=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/ProjectRow.tsx');
const {PanelFold:OPanelFold}=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/PanelFold.tsx');
const {PanelDetails:OPanelDetails}=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/PanelDetails.tsx');
const {EnvironmentSection:OEnvironmentSection}=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-session-panel/src/client/EnvironmentSection.tsx');
const {contextMenuHook}=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/context-menu.ts');

const SID='session-1';
const TOGGLE_ID=`dsh-session-panel-toggle-${SID}`;

/**
 * The dock probe's measured width, which a step changes: an observer reports it for a probe on observe and on `resize`.
 * Any other element is reported once with jsdom's size, as the original's test environment (scripts/test-dom-
 * environment.ts) does.
 */
const room={width:1,observers:new Set()};
const probe=target=>target instanceof Element && target.hasAttribute('data-session-panel-probe');
const entry=(target,width,height=0)=>{
  const size=[{inlineSize:width,blockSize:height}];
  return {target,contentRect:new DOMRectReadOnly(0,0,width,height),borderBoxSize:size,contentBoxSize:size,devicePixelContentBoxSize:size};
};
class RoomObserver {
  constructor(callback) { this.callback=callback; this.targets=new Set(); }
  observe(target) {
    if(this.targets.has(target)) return;
    this.targets.add(target);
    room.observers.add(this);
    this.callback([probe(target)?entry(target,room.width):entry(target,target.offsetWidth,target.offsetHeight)],this);
  }
  unobserve(target) { this.targets.delete(target); }
  disconnect() { this.targets.clear(); room.observers.delete(this); }
}
const resize=width=>async({dispatch})=>{
  room.width=width;
  dispatch(()=>{
    for(const observer of [...room.observers]) for(const target of observer.targets) if(probe(target)) observer.callback([entry(target,width)],observer);
  });
};
const originalObserver=Object.getOwnPropertyDescriptor(globalThis,'ResizeObserver');
beforeEach(()=>{
  room.width=1;room.observers.clear();localStorage.clear();
  Object.defineProperty(globalThis,'ResizeObserver',{configurable:true,writable:true,value:RoomObserver});
  vi.stubGlobal('matchMedia',vi.fn(()=>({matches:true,addEventListener() {},removeEventListener() {}})));
});
afterEach(()=>{vi.useRealTimers();vi.unstubAllGlobals();document.body.replaceChildren();});
afterAll(()=>{ if(originalObserver===undefined) Reflect.deleteProperty(globalThis,'ResizeObserver'); else Object.defineProperty(globalThis,'ResizeObserver',originalObserver); });

/** Compare the original and the port over the same props factory and steps. */
async function compare(Original,Port,props,steps=[],options={}) {
  const [expected,actual]=await both(Original,Port,props,steps,options);
  for(let i=0;i<expected.length;i+=1) expect({step:actual[i]?.step,...actual[i]}).toEqual({step:expected[i].step,...expected[i]});
  expect(actual.length).toBe(expected.length);
  return expected;
}
const press=(key,init={})=>async({dispatch})=>{dispatch(()=>{(document.activeElement??document.body).dispatchEvent(new KeyboardEvent('keydown',{key,bubbles:true,cancelable:true,...init}));});};
const pointerDown=selector=>async({query,dispatch})=>{const node=selector===null?document.body:query(selector);dispatch(()=>{node.dispatchEvent(new Event('pointerdown',{bubbles:true}));});};
const focus=selector=>async({query,dispatch})=>{dispatch(()=>{query(selector).focus();});};
const click=selector=>async({query,dispatch})=>{const node=query(selector);if(!node)throw Error('no '+selector);dispatch(()=>{node.click();});};
// jsdom lacks AnimationEvent: React DOM listens for the WebKit name there, Svelte for the standard one. Send both.
const animationEnd=selector=>async({query,dispatch})=>{dispatch(()=>{const node=query(selector);for(const type of ['animationend','webkitAnimationEnd']) node.dispatchEvent(new Event(type,{bubbles:true}));});};

/** A toggle button outside the panel, as the Session header renders it, for focus return and dismissal. */
function withToggle() {
  const toggle=document.createElement('button');
  toggle.id=TOGGLE_ID;
  toggle.textContent='toggle';
  return toggle;
}

const MODULE='@deepseek-ai/dsh-client-ui-session-panel';
/**
 * Child slots over parity.js childSlots for the port (the product's dispatcher), with the original dispatcher's markup
 * for the original (ui-renderer scoped-slots.tsx): a list renders one item anchor per entry (only the one `only`
 * names) in an outlet without a module, and an empty list or a keyed slot without an entry for its key renders the
 * empty outlet, which carries the rendering module. childSlots' own React stand-in leaves the module off an empty
 * list's outlet, which the original sets.
 */
function slotsFor(slots) {
  const port=childSlots(MODULE,slots);
  return {
    context:port.context,
    renderSlot(framework,React,owners) {
      if(framework==='svelte') return port.renderSlot(framework,React,owners);
      return (key,owner,opts)=>{
        owners?.push([key,Object.keys(owner).sort()]);
        const anchor=(attributes,...children)=>React.createElement('div',{...attributes,style:{display:'contents'}},...children);
        const outlet=(module,...children)=>anchor({'data-plugin':module,'data-slot':key},...children);
        if(slots[key]?.kind!=='list') return outlet(MODULE);
        const rows=slots[key].entries.filter(label=>opts?.only===undefined || label===opts.only);
        if(rows.length===0) return outlet(MODULE);
        return outlet(undefined,...rows.map(label=>anchor({'data-plugin':'probe','data-slot-item':'',key:label},React.createElement('b',{'data-entry':label},label))));
      };
    },
  };
}

const SECTIONS=[{id:'environment',label:'Environment'},{id:'change-requests',label:'Change requests'},{id:'jobs',label:'Jobs'}];
const sectionSlots=slotsFor({
  'conversation.session.panel.section':{kind:'list',entries:['environment','jobs']},
  'conversation.session.panel.section.actions':{kind:'keyed',entries:[]},
});

/**
 * Panel props for either framework over a fresh SessionPanelState: `pinned` the docking preference, `overlay` whether
 * the overlay is open, `reduced` the reduced-motion answer, `width` the probe's width at the start. `extra.state` receives the run's state for steps.
 */
function panel({pinned=true,overlay=false,reduced=true,sections=SECTIONS,holder={},width=1}={}) {
  return (framework,log,React)=>{
    localStorage.clear();
    // Each run starts from the same room: the runs share the observer stand-in, one after the other.
    room.width=width;
    const state=new SessionPanelState();
    holder.state=state;
    if(!pinned) state.pinned.set(false);
    if(overlay) state.overlay.set(SID);
    const sectionStore={getSnapshot:()=>sections,subscribe:()=>()=>{}};
    return {
      sessionId:SID,
      useVisibility:observe(state.visibility,framework,React),
      useSections:observe(sectionStore,framework,React),
      useProbes:observe(state.probes,framework,React),
      createProbeRef:(sessionId,probe)=>{log.push('createProbeRef '+sessionId);return state.createProbeRef(sessionId,probe);},
      closeOverlay:(sessionId)=>{log.push('closeOverlay '+sessionId);state.closeOverlay(sessionId);},
      moveSection:(id,target,placement)=>{log.push(`move ${id} ${target} ${placement}`);},
      renderSlot:sectionSlots.renderSlot(framework,React),
      useMediaQuery:query=>reduced && query==='(prefers-reduced-motion: reduce)',
      t:translator(en),
    };
  };
}
const panelOptions={svelte:{context:sectionSlots.context}};
const stateStep=(holder,fn)=>async({dispatch})=>{dispatch(()=>{fn(holder.state);});};

describe('SessionPanel',()=>{
  it('docks with its sections and hides and shows with the room to dock, at once',async()=>{
    await compare(OSessionPanel,SessionPanel,panel(),[['narrow',resize(0.5)],['wide',resize(1)],['hidden',resize(0)]],panelOptions);
  });
  it('renders only its probe while docking is off, and its reserve mark follows the preference',async()=>{
    const holder={};
    await compare(OSessionPanel,SessionPanel,panel({pinned:false,holder}),[['pin',stateStep(holder,state=>{state.pinned.set(true);})],
      ['unpin',stateStep(holder,state=>{state.pinned.set(false);})]],panelOptions);
  });
  it('shows as an overlay without room and closes on Escape, returning focus to the toggle',async()=>{
    const toggle=withToggle();
    const expected=await compare(OSessionPanel,SessionPanel,(f,l,R)=>{document.body.append(toggle);return panel({overlay:true,width:0})(f,l,R);},[
      ['enter',press('Enter')],
      ['focus section',async({query,dispatch})=>{dispatch(()=>{const aside=query('aside');aside.tabIndex=-1;aside.focus();});}],
      ['escape',press('Escape')],
    ],panelOptions);
    expect(expected.at(-1).log).toContain('closeOverlay '+SID);
  });
  it('keeps Escape for a composing input method and for a handler that took it, and closes on an outside pointerdown',async()=>{
    const expected=await compare(OSessionPanel,SessionPanel,panel({overlay:true,width:0}),[
      ['composing',async({dispatch})=>{dispatch(()=>{document.dispatchEvent(new Event('compositionstart'));document.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',isComposing:true,bubbles:true}));document.dispatchEvent(new Event('compositionend'));document.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}));});}],
      ['released',async({dispatch})=>{dispatch(()=>{document.dispatchEvent(new KeyboardEvent('keyup',{key:'Escape',bubbles:true}));});}],
      ['taken',async({dispatch})=>{dispatch(()=>{const event=new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true});event.preventDefault();document.dispatchEvent(event);});}],
      ['inside',pointerDown('aside')],
      ['outside',pointerDown(null)],
    ],panelOptions);
    expect(expected.at(-1).log.filter(line=>line.startsWith('closeOverlay'))).toEqual(['closeOverlay '+SID]);
  });
  it('plays the entrance and the exit for a press, ending each with the panel\'s own animation',async()=>{
    const holder={};
    const expected=await compare(OSessionPanel,SessionPanel,panel({pinned:false,reduced:false,holder}),[
      ['show',stateStep(holder,state=>{state.toggle(SID);})],
      ['row animation',animationEnd('[data-session-panel-section="jobs"] h2')],
      ['entered',animationEnd('aside')],
      ['hide',stateStep(holder,state=>{state.toggle(SID);})],
      ['show again',stateStep(holder,state=>{state.toggle(SID);})],
      ['hide again',stateStep(holder,state=>{state.toggle(SID);})],
      ['exited',animationEnd('aside')],
    ],panelOptions);
    const motion=record=>record.root.find(node=>node.tag==='aside')?.attributes['data-session-panel-motion'] ?? (record.root.some(node=>node.tag==='aside')?'none':'absent');
    expect(expected.map(record=>[record.step,motion(record)])).toEqual([['render','absent'],['show','enter'],['row animation','enter'],
      ['entered','none'],['hide','exit'],['show again','enter'],['hide again','exit'],['exited','absent']]);
  });
  it('plays nothing for reduced motion and shows at once when the room changes during a press',async()=>{
    const holder={};
    await compare(OSessionPanel,SessionPanel,panel({pinned:true,reduced:true,holder}),[
      ['hide',stateStep(holder,state=>{state.toggle(SID);})],
      ['show',stateStep(holder,state=>{state.toggle(SID);})],
      ['narrow',resize(0)],
    ],panelOptions);
  });
  it('returns focus to the toggle when the docked panel hides with focus inside',async()=>{
    const toggle=withToggle();
    await compare(OSessionPanel,SessionPanel,(f,l,R)=>{document.body.append(toggle);return panel()(f,l,R);},[
      ['focus',async({query,dispatch})=>{dispatch(()=>{const aside=query('aside');aside.tabIndex=-1;aside.focus();});}],
      ['narrow',resize(0)],
    ],panelOptions);
  });
  it('reorders by dragging a title row: marks, placement, drop, and Environment',async()=>{
    const transfer=()=>({setData:vi.fn(),effectAllowed:'',dropEffect:'',setDragImage:vi.fn()});
    const fire=(selector,type,y,x=150)=>async({query,dispatch})=>{
      const node=query(selector);
      if(type==='dragstart' || type==='dragend') {
        for(const id of ['environment','change-requests','jobs']) {
          const section=query(`[data-session-panel-section="${id}"]`);
          const top={environment:100,'change-requests':140,jobs:180}[id];
          section.getBoundingClientRect=()=>({top,bottom:top+40,left:0,right:300,width:300,height:40,x:0,y:top,toJSON:()=>({})});
          section.querySelector('h2').parentElement.getBoundingClientRect=()=>({top,bottom:top+20,left:0,right:300,width:300,height:20,x:0,y:top});
        }
      }
      const event=new Event(type,{bubbles:true,cancelable:true});
      Object.defineProperties(event,{clientX:{value:x},clientY:{value:y},dataTransfer:{value:transfer()}});
      dispatch(()=>{node.dispatchEvent(event);});
    };
    const head=id=>`[data-session-panel-section="${id}"] > div`;
    const section=id=>`[data-session-panel-section="${id}"]`;
    // jsdom does no layout, so the hidden-section rule never applies and every section shows.
    const expected=await compare(OSessionPanel,SessionPanel,panel(),[
      ['start on environment',fire(head('environment'),'dragstart',105)],
      ['start',fire(head('jobs'),'dragstart',185)],
      ['over before',fire(section('change-requests'),'dragover',150)],
      ['over after',fire(section('change-requests'),'dragover',170)],
      ['leave inside',fire(section('change-requests'),'dragleave',160)],
      ['leave outside',fire(section('change-requests'),'dragleave',139)],
      ['over self',fire(section('jobs'),'dragover',190)],
      ['over environment',fire(section('environment'),'dragover',105)],
      ['drop',fire(section('environment'),'drop',105)],
      ['end',fire(head('jobs'),'dragend',185)],
      ['stray over',fire(section('change-requests'),'dragover',150)],
    ],panelOptions);
    const marks=record=>record.root.find(node=>node.tag==='aside').children.map(node=>[node.attributes['data-dragging'] ?? null,node.attributes['data-drop-target'] ?? null]);
    expect(Object.fromEntries(expected.map(record=>[record.step,marks(record)]))).toMatchObject({
      'start':[[null,null],[null,null],['',null]],'over before':[[null,null],[null,'before'],['',null]],
      'over after':[[null,null],[null,'after'],['',null]],'leave inside':[[null,null],[null,'after'],['',null]],
      'leave outside':[[null,null],[null,null],['',null]],'over environment':[[null,'after'],[null,null],['',null]],
      'drop':[[null,null],[null,null],[null,null]],
    });
    expect(expected.at(-1).log).toEqual(['createProbeRef '+SID,'move jobs environment after']);
  });
});

describe('SessionPanelToggle',()=>{
  const indicator=slotsFor({'conversation.session.panel.indicator':{kind:'list',entries:['3 running']}});
  function toggleProps({dockable,pinned=true,overlay=false,dict=zh}={}) {
    return (framework,log,React)=>{
      const state={visibility:{pinned,overlay:overlay?SID:null}};
      const entries=new Map(dockable===undefined?[]:[[SID,dockable]]);
      return {
        sessionId:SID,
        useDockable:select=>select(entries),
        useVisibility:select=>select(state.visibility),
        toggle:id=>{log.push('toggle '+id);},
        renderSlot:indicator.renderSlot(framework,React),
        t:translator(dict),
      };
    };
  }
  const options={svelte:{context:indicator.context}};
  const hover=async({query,dispatch})=>{dispatch(()=>{const node=query('button');node.dispatchEvent(new Event('pointerover',{bubbles:true}));node.dispatchEvent(Object.assign(new Event('pointerenter'),{pointerType:'mouse'}));});};
  const advance=ms=>async({dispatch})=>{dispatch(()=>{vi.advanceTimersByTime(ms);});};
  it.each([
    ['docked',{dockable:true}],['docking off',{dockable:true,pinned:false}],['overlay open',{dockable:false,overlay:true}],
    ['no room',{dockable:false}],['unavailable',{dockable:undefined,overlay:true}],['english',{dockable:true,dict:en}],
  ])('renders %s and its click and hover tooltip like the original',async(name,input)=>{
    vi.useFakeTimers();
    const expected=await compare(OToggle,SessionPanelToggle,toggleProps(input),[['hover',hover],['499',advance(499)],['500',advance(1)],['click',click('button')]],options);
    // A click withdraws the tooltip.
    const shown=record=>JSON.stringify([record.root,record.portals]).includes('"role":"tooltip"');
    expect(expected.map(shown)).toEqual([false,false,false,true,false]);
    expect(expected.at(-1).log).toEqual(['toggle '+SID]);
  });
});

describe('ProjectRow',()=>{
  const factories=childSlots('@deepseek-ai/dsh-client-ui-session-panel',{},['contextMenu.button']);
  function rowProps({workingDirectory,cwd,workspacePath,home}={}) {
    return (framework,log,React)=>{
      const useContextMenu=contextMenuHook((target,point)=>{log.push('menu '+JSON.stringify(target)+' '+JSON.stringify(point));});
      return {
        sessionId:SID,
        useProjection:key=>key==='workingDirectory'?workingDirectory:undefined,
        useWorkspaces:select=>select({items:workspacePath===undefined?[]:[{path:workspacePath,sessionIds:[SID]}]}),
        useSessions:select=>select({byId:cwd===undefined?{}:{[SID]:{cwd}}}),
        useHost:select=>select({home,isLoopback:true}),
        useContextMenu,
        renderFactorySlot:factories.renderFactorySlot(framework,React),
        t:translator(zh),
      };
    };
  }
  const options={svelte:{context:factories.context}};
  const contextMenu=async({query,dispatch})=>{dispatch(()=>{query('[data-session-panel-project]').dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true,clientX:5,clientY:6}));});};
  // Keyboard focus shows the tooltip after the focus delay; the step lets it pass.
  const focusFolder=async({query,dispatch})=>{
    dispatch(()=>{document.body.dispatchEvent(new KeyboardEvent('keydown',{key:'Tab',bubbles:true}));query('[data-row-part="content"] [tabindex="0"]').focus();});
    await new Promise((resolve)=>{setTimeout(resolve,20);});
  };
  it.each([
    ['a worktree under home',{workingDirectory:'/Users/me/projects/app/.worktrees/fix',cwd:'/Users/me/projects/app',home:'/Users/me'}],
    ['the creation directory',{cwd:'/srv/app',workspacePath:'/srv'}],
    ['the listing Workspace at the root',{workingDirectory:null,workspacePath:'/srv'}],
    ['home itself',{workingDirectory:'/Users/me',home:'/Users/me'}],
    ['a Windows path',{workingDirectory:'C:\\work\\app'}],
    ['a drive root',{workingDirectory:'C:\\'}],
  ])('shows %s, its tooltip on focus, and opens the directory menu',async(name,input)=>{
    const expected=await compare(OProjectRow,ProjectRow,rowProps(input),[['focus',focusFolder],['menu',contextMenu]],options);
    expect(JSON.stringify([expected[1].root,expected[1].portals])).toContain('"role":"tooltip"');
    expect(expected.at(-1).log).toHaveLength(1);
  });
  it('renders nothing before the directory is known',async()=>{
    const [expected,actual]=await both(OProjectRow,ProjectRow,rowProps({}),[],options);
    expect(actual).toEqual(expected);
    expect(expected[0].root).toEqual([]);
  });
});

describe('PanelFold and PanelDetails',()=>{
  it.each([[false],[true]])('renders the fold control expanded=%s and calls onToggle',async(expanded)=>{
    await compare(OPanelFold,PanelFold,(framework,log)=>({expanded,label:expanded?'Show less':'Show 14 more',name:'Show (subagents)',onToggle:()=>{log.push('toggle');}}),[['click',click('button')]]);
  });
  it.each([
    [{title:'Survey',lines:['Owner: arch','second'],status:{state:'done',label:'Completed'},facts:[{kind:'tokens',label:'3.3M tok'},{kind:'duration',label:'6m 56s'}]}],
    [{title:'sleep 30'}],[{lines:['bash'],status:{state:'ongoing',label:'running'}}],[{facts:[]}],[{status:{state:'failed',label:'Failed'},facts:[{kind:'duration',label:'1s'}]}],
  ])('renders the details %j',async(input)=>{
    await compare(OPanelDetails,PanelDetails,()=>input);
  });
  it('renders the Environment rows with the section owner values',async()=>{
    const rows=slotsFor({'conversation.session.panel.environment.row':{kind:'list',entries:['project','checkout']}});
    const owners={react:[],svelte:[]};
    const expected=await compare(OEnvironmentSection,EnvironmentSection,(framework,log,React)=>({presentation:'overlay',dismissOverlay:()=>{},
      renderSlot:rows.renderSlot(framework,React,owners[framework])}),[],{svelte:{context:rows.context}});
    expect(owners.svelte).toEqual(owners.react);
    expect(owners.react).toEqual([['conversation.session.panel.environment.row',['dismissOverlay','presentation']]]);
    expect(JSON.stringify(expected[0].root)).toContain('checkout');
  });
});
