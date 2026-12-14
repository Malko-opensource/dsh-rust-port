// Parity of the client-ui-office-frame-forwarding Svelte ports against the original React components.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-office-frame-forwarding.test.js
import {afterEach,describe,expect,it,vi} from 'vitest';
import {createRawSnippet} from 'svelte';
import {both,observe,translator} from './parity.js';
import {en} from '../../../app/src/ported/packages/experimental/client-ui-office-frame-forwarding/src/client/locales.ts';
import {createPresentationStore} from '../../../app/src/client-modules/packages/experimental/client-ui-office-frame-forwarding/src/client/presentation-store.js';

const O='../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/';
const originals=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/**/*.{ts,tsx}');
const original=async(path,name)=>{
  const value=(await originals[O+'src/client/'+path]())[name];
  if(!value) throw Error('no export '+name+' in '+path);
  return value;
};
// RetainedViews renders FrameForwardingAttempt for each held view: both sides render a logging probe instead.
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-office-frame-forwarding/src/client/Preview.tsx',async()=>{
  const {React}=await import('./parity.js').then(m=>m.react());
  return {FrameForwardingAttempt:function FrameForwardingAttempt(props){
    const visible=props.useTabInfo().tab.visible;
    React.useEffect(()=>{props.log(['mount',props.resourceAddress]);return()=>{props.log(['unmount',props.resourceAddress]);};},[]);
    React.useEffect(()=>{props.log(['visible',props.resourceAddress,visible]);},[visible]);
    return React.createElement('span',{'data-held':props.resourceAddress});
  }};
});
vi.mock('../../../app/src/experimental/client-ui-office-frame-forwarding/FrameForwardingAttempt.svelte',()=>import('./HeldProbe.svelte'));
const port=name=>import(`../../../app/src/experimental/client-ui-office-frame-forwarding/${name}.svelte`).then(m=>m.default);
const t=translator(en);
afterEach(()=>{document.body.replaceChildren();});
async function compare(name,file,props,steps,exportName=name) {
  const [expected,actual]=await both(await original(file,exportName),await port(name),props,steps);
  expect(actual).toEqual(expected);
  return expected;
}
const mousedown=selector=>async({query,dispatch,log})=>{
  const event=new MouseEvent('mousedown',{bubbles:true,cancelable:true});
  dispatch(()=>query(selector).dispatchEvent(event));
  log.push(['mousedown prevented',event.defaultPrevented]);
};
const click=selector=>async({query,dispatch})=>{dispatch(()=>query(selector).click());};

describe('FileToolbarButton',()=>{
  it('renders the icon action, clicks, and keeps disabled',async()=>{
    for(const disabled of [false,true]) await compare('FileToolbarButton','primitives/FileToolbar.tsx',(framework,log,React)=>({
      icon:framework==='react'?React.createElement('i',{'data-icon':'play'}):createRawSnippet(()=>({render:()=>'<i data-icon="play"></i>'})),
      label:'Play',shortcutKeys:['P'],disabled,'data-extra':'x',onClick:()=>log.push('play'),
    }),[['click',click('button')]]);
  });
  it('calls the consumer focus and blur handlers once per transition',async()=>{
    const records=await compare('FileToolbarButton','primitives/FileToolbar.tsx',(framework,log)=>({icon:'▶',label:'Play',
      onFocus:()=>log.push('focus'),onBlur:()=>log.push('blur')}),[
      ['focus',async({query,dispatch})=>dispatch(()=>query('button').focus())],
      ['blur',async({query,dispatch})=>dispatch(()=>query('button').blur())],
    ]);
    expect(records[2].log).toEqual(['focus','blur']);
  });
  it('renders a text or numeric icon as the original renders a scalar ReactNode',async()=>{
    for(const icon of ['▶',7]) await compare('FileToolbarButton','primitives/FileToolbar.tsx',()=>({icon,label:'Play'}));
  });
});

describe('ToolbarButton',()=>{
  for(const action of ['play','stop','previous','next','pause','resume','retry','reconnect'])
    for(const active of [undefined,true,false]) it(action+' active '+active,async()=>{
      await compare('ToolbarButton','ToolbarButton.tsx',(framework,log)=>({action,label:'L '+action,disabled:action==='pause',active,onClick:()=>log.push('click')}),
        [['mousedown',mousedown('button')],['click',click('button')]]);
    });
});

describe('ToolbarButton keyboard focus',()=>{
  it('shows the tooltip while its button has keyboard focus and withdraws it on blur',async()=>{
    const [expected]=[await compare('ToolbarButton','ToolbarButton.tsx',(framework,log)=>({action:'next',label:'Next slide',disabled:false,onClick:()=>log.push('click')}),[
      ['keyboard',async({dispatch})=>dispatch(()=>document.dispatchEvent(new KeyboardEvent('keydown',{key:'Tab',bubbles:true})))],
      ['focus',async({query,dispatch})=>dispatch(()=>query('button').focus())],
      ['blur',async({query,dispatch})=>dispatch(()=>query('button').blur())],
    ])];
    expect(JSON.stringify(expected[2].portals)).toContain('Next slide');
    expect(expected[3].portals).toEqual([]);
  });
});

describe('PresentationAction',()=>{
  it('follows the presentation registered for its own tab',async()=>{
    let store,play,otherPlay;
    await compare('PresentationAction','PresentationAction.tsx',(framework,log,React)=>{
      store=createPresentationStore().create();
      play=()=>log.push('play');otherPlay=()=>log.push('other');
      return {useTabInfo:()=>({tab:{id:'presentation'}}),useStore:observe(store,framework,React),t};
    },[
      ['other',async({dispatch})=>dispatch(()=>store.actions.present('other',{disabled:false,play:otherPlay}))],
      ['disabled',async({dispatch})=>dispatch(()=>store.actions.present('presentation',{disabled:true,play}))],
      ['click disabled',click('button')],
      ['enabled',async({dispatch})=>dispatch(()=>store.actions.present('presentation',{disabled:false,play}))],
      ['click',click('button')],
      ['retire',async({dispatch})=>dispatch(()=>store.actions.retire('presentation',play))],
    ]);
  });
});

describe('SheetTabs',()=>{
  const parts=[{index:0,name:'Sheet1'},{index:3,name:'Data'},{index:5,name:'Summary'}];
  const keydown=(selector,key)=>async({query,dispatch})=>{dispatch(()=>query(selector).dispatchEvent(new KeyboardEvent('keydown',{key,bubbles:true,cancelable:true})));};
  const props=(log,extra={})=>({parts,selected:3,onSelect:i=>log.push(['select',i]),label:'Sheets',listLabel:'All sheets',panelId:'panel',...extra});
  afterEach(()=>{vi.restoreAllMocks();});
  it('selects by click and walks the tabs by arrow, Home, and End, moving the focus',async()=>{
    await compare('SheetTabs','SheetTabs.tsx',(f,log)=>props(log),[['click',click('#panel-sheet-5')],
      ['right',keydown('#panel-sheet-3','ArrowRight')],['left',keydown('#panel-sheet-0','ArrowLeft')],['home',keydown('#panel-sheet-3','Home')],
      ['end',keydown('#panel-sheet-3','End')],['other',keydown('#panel-sheet-3','a')],['reselect',async({update})=>update({selected:5})]]);
  });
  it('offers the overflow menu while the tabs overflow, and drops it once they fit',async()=>{
    const widths={list:500,container:300};
    vi.spyOn(HTMLElement.prototype,'scrollWidth','get').mockImplementation(function(){return this.getAttribute('role')==='tablist'?widths.list:0;});
    vi.spyOn(HTMLElement.prototype,'clientWidth','get').mockImplementation(function(){return this.querySelector?.(':scope > div > [role=tablist]')?widths.container:0;});
    let observers=[];
    vi.stubGlobal('ResizeObserver',class{constructor(c){observers.push(c);}observe(){}disconnect(){}});
    const records=await compare('SheetTabs','SheetTabs.tsx',(f,log)=>{observers=[];widths.list=500;return props(log);},[
      ['open menu',async c=>{await click('[aria-haspopup=menu]')(c);}],['choose',async({dispatch})=>dispatch(()=>[...document.querySelectorAll('[role=menuitem]')].find(n=>n.textContent==='Summary').click())],
      ['reopen',async c=>{await click('[aria-haspopup=menu]')(c);}],
      // The tabs fit while the menu is open: the menu and its trigger go, and focus moves to the active tab.
      ['fits',async({dispatch,log})=>{widths.list=200;dispatch(()=>{for(const o of observers) o([]);});log.push(['focus',document.activeElement?.id||document.activeElement?.tagName]);}]]);
    vi.unstubAllGlobals();
    expect(JSON.stringify(records[0])).toContain('All sheets');
    expect(JSON.stringify(records[3])).toContain('menuitem');
    const fits=JSON.stringify(records[4]);
    expect(fits).not.toContain('menuitem');
    expect(fits).not.toContain('aria-haspopup');
    // Focus moves to the active tab as the strip stops overflowing (logged at that moment; both logs are compared).
    expect(records[4].log.at(-1)).toEqual(['focus','panel-sheet-3']);
  });
});

describe('DocumentSurface',()=>{
  it('starts its session again only when one of the original effect dependencies changes, not for a new document object',async()=>{
    const info=part=>({documentType:'presentation',part,width:12000,height:6750,parts:[]});
    const doc=(id,part)=>({id,info:info(part),rendering:{}});
    let connection;
    await compare('DocumentSurface','DocumentSurface.tsx',(framework,log)=>{
      connection={frameForwardingSession:id=>{log.push(['session',id]);return undefined;}};
      const ref=()=>({current:null});
      return {document:doc('a',0),connection,channelEpoch:0,playing:false,suspended:false,zoom:1,visible:true,failed:false,
        viewport:ref(),documentElement:ref(),previewLayer:ref(),rows:ref(),columns:ref(),controls:ref(),contentView:ref(),t};
    },[
      ['same document, new object',async({update})=>update({document:doc('a',0)})],
      ['new info, same part',async({update})=>update({document:{...doc('a',0),info:{...info(0),width:9000}}})],
      ['next part',async({update})=>update({document:doc('a',1)})],
      ['zoom',async({update})=>update({zoom:2})],
      ['playing',async({update})=>update({playing:true})],
      ['part while playing',async({update})=>update({document:doc('a',2)})],
      ['another document',async({update})=>update({document:doc('b',2)})],
      ['channel epoch',async({update})=>update({channelEpoch:1})],
    ]);
  });
});

describe('RetainedViews',()=>{
  it('renders each held view into its target, keeps it while its key stays and unmounts it once its key goes',async()=>{
    const targets={};
    const target=key=>targets[key]??=document.body.appendChild(Object.assign(document.createElement('div'),{id:'target-'+key}));
    let views,listeners;
    const store={getSnapshot:()=>views,subscribe:listener=>{listeners.add(listener);return()=>listeners.delete(listener);}};
    const set=next=>{views=next;for(const listener of [...listeners]) listener();};
    let log;
    const view=(key,attached,revision=1)=>({key,target:target(key),attached,props:{resourceAddress:'doc-'+key,content:{kind:'renderer',revision},
      useTabInfo:()=>({tab:{id:key,visible:true}}),log:entry=>log.push(entry)}});
    const records=await compare('RetainedViews','RetainedViews.tsx',(framework,frameworkLog,React)=>{
      for(const key of Object.keys(targets)) delete targets[key];
      log=frameworkLog;listeners=new Set();views=[view('a',true),view('b',true)];
      return {useViews:observe(store,framework,React)};
    },[
      ['detach b',async({dispatch})=>dispatch(()=>set([view('a',true),view('b',false)]))],
      ['close a',async({dispatch})=>dispatch(()=>set([view('b',false)]))],
      ['reattach b',async({dispatch})=>dispatch(()=>set([view('b',true)]))],
      ['open c',async({dispatch})=>dispatch(()=>set([view('b',false),view('c',true)]))],
      ['new revision of c',async({dispatch})=>dispatch(()=>set([view('b',true),view('c',true,2)]))],
      ['held',async({log})=>{log.push(['held',[...document.querySelectorAll('[data-held]')].map(node=>node.parentElement.id+':'+node.dataset.held)]);}],
    ]);
    expect(records[2].log).toContainEqual(['unmount','doc-a']);
    // A view still held after another's unmount keeps following its props.
    expect(records[3].log.at(-1)).toEqual(['visible','doc-b',true]);
    expect(records[5].log.filter(([kind,address])=>address==='doc-c'&&kind!=='visible')).toEqual([['mount','doc-c'],['unmount','doc-c'],['mount','doc-c']]);
  });
});
