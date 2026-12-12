// Parity of the remaining client-ui-forge Svelte ports (pickers, menus, review and worktree surfaces) against the
// original React components: identical props, normalized DOM compared after render and after replaying the
// interactions of the original package's own client tests.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-forge-remaining.test.js
import {afterEach,beforeEach,describe,expect,it,vi} from 'vitest';
import {controlRendering} from './rendering-clock.js';
import {both,childSlots,createSnapshotStore,observe,translator} from './parity.js';
import {en} from '../../../app/src/client-modules/packages/experimental/client-ui-forge/src/client/locales.js';

const O='../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/';
const originals=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/{src/client,tests}/**/*.{ts,tsx}');
const original=async(path,name)=>{
  const load=originals[O+path];
  if(!load) throw Error('no original '+path);
  const value=(await load())[name];
  if(!value) throw Error('no export '+name+' in '+path);
  return value;
};
const ports=import.meta.glob('../../../app/src/experimental/client-ui-forge/**/*.svelte');
const port=async name=>{
  const load=ports['../../../app/src/experimental/client-ui-forge/'+name+'.svelte'];
  if(!load) throw Error('no port '+name);
  return (await load()).default;
};
const t=translator(en);
afterEach(()=>{vi.useRealTimers();document.body.replaceChildren();});
/** The rendering clock, installed only around the tests with `rendering` steps (see rendering-clock.js). */
let clock;

async function compare(name,file,props,steps,options={}) {
  const [expected,actual]=await both(await original('src/client/'+file,options.name ?? name.split('/').at(-1)),await port(options.port ?? name),props,steps,options);
  expect(actual).toEqual(expected);
  return expected;
}
const sleep=ms=>new Promise(resolve=>setTimeout(resolve,ms));
/** Let pending reads settle (real timers), past `ms`. */
const wait=(ms=0)=>async({framework,React})=>{
  if(framework==='react') await React.act(async()=>{await sleep(ms);});
  else await sleep(ms);
};
const click=selector=>async({query,dispatch})=>{dispatch(()=>{const node=query(selector);if(!node)throw Error('no '+selector);node.click();});};
const clickText=(selector,text)=>async({queryAll,dispatch})=>{dispatch(()=>{const node=queryAll(selector).find(n=>n.textContent===text);if(!node)throw Error('no '+selector+' '+text);node.click();});};
const type=(selector,value)=>async({query,dispatch})=>{dispatch(()=>{
  const node=query(selector);
  Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(node,value);
  node.dispatchEvent(new Event('input',{bubbles:true}));
});};
const key=(selector,init)=>async({query,dispatch})=>{dispatch(()=>{query(selector).dispatchEvent(new KeyboardEvent('keydown',{bubbles:true,cancelable:true,...(typeof init==='string'?{key:init}:init)}));});};
/** Let a chain of resolved promises run without yielding to timers (jsdom's rendering update is a timer). */
const microtasks=async()=>{for(let i=0;i<20;i++) await Promise.resolve();};
/**
 * Press a control and let a send that answers at once settle on microtasks alone, inside React's `act` and before
 * Svelte's flush, so no rendering update (jsdom's focus fixup) can fall in between in either framework.
 */
const clickSettled=(selector,text)=>async({queryAll,dispatch,framework,React})=>{
  const node=queryAll(selector).find(n=>n.textContent===text);
  if(!node) throw Error('no '+selector+' '+text);
  if(framework==='react') await React.act(async()=>{node.click();await microtasks();});
  else {dispatch(()=>node.click());await microtasks();dispatch(()=>{});}
};
/**
 * Run one rendering update at the same point in both frameworks: jsdom's own focus fixup (a focused element that is no
 * longer focusable loses focus to the body), held off its real-time interval by the controlled clock in the tests that
 * call it, which install the clock (ReviewComposer); every other test keeps jsdom's own interval.
 */
const rendering=async({dispatch})=>dispatch(()=>{clock.frame();});
/** Press a trigger and let the read it starts settle, as the original tests do with fireEvent + settle(). */
const openAndList=selector=>async c=>{await click(selector)(c);await wait()(c);};
const ok=value=>({ok:true,value});
const failed={ok:false,error:{code:'gateway/bad-request',message:'failed'}};

describe('BaseMenu',()=>{
  const MAIN={ref:'refs/remotes/origin/main',name:'origin/main'};
  const RELEASE={ref:'refs/remotes/origin/release/2.4',name:'origin/release/2.4'};
  const TOPIC={ref:'refs/heads/topic',name:'topic'};
  const BRANCHES={automatic:{name:'origin/main',worktree:false},remote:[MAIN,RELEASE],local:[TOPIC]};
  const menu=(extra,lists)=>(framework,log)=>{
    let call=0;
    return {chosen:null,label:'origin/main',missing:false,note:en['diff.base.note'],visible:true,t,...extra,
      list:async(query)=>{log.push(['list',query]);const next=lists?.[call++] ?? (query===''?ok(BRANCHES):ok({automatic:BRANCHES.automatic,remote:[RELEASE],local:[]}));return next;},
      choose:base=>log.push(['choose',base])};
  };
  it('lists, chooses and closes',async()=>{
    await compare('BaseMenu','BaseMenu.tsx',menu(),[['open',openAndList('[data-forge-base]')],
      ['choose',clickText('[role=menuitem]','topic')],['closed',wait()]]);
  });
  it('names a worktree start and keeps the chosen row',async()=>{
    await compare('BaseMenu','BaseMenu.tsx',menu({chosen:TOPIC,label:'topic'},[ok({...BRANCHES,automatic:{name:'origin/main',worktree:true}})]),
      [['open',openAndList('[data-forge-base]')],['same',clickText('[role=menuitem]','topic')]]);
    await compare('BaseMenu','BaseMenu.tsx',menu({label:'Default'},[ok({...BRANCHES,automatic:null})]),[['open',openAndList('[data-forge-base]')]]);
  });
  it('says it is reading while the first listing is under way',async()=>{
    await compare('BaseMenu','BaseMenu.tsx',(framework,log)=>({...menu()(framework,log),list:query=>{log.push(['list',query]);return new Promise(()=>{});}}),
      [['open',openAndList('[data-forge-base]')]]);
  });
  it('reports a failed listing with a retry',async()=>{
    await compare('BaseMenu','BaseMenu.tsx',menu({},[failed]),[['open',openAndList('[data-forge-base]')],
      ['retry',async c=>{await click('[role=status] button')(c);await wait()(c);}]]);
  });
  it('filters at once, reads after a pause and picks the first match with Enter',async()=>{
    await compare('BaseMenu','BaseMenu.tsx',menu(),[['open',openAndList('[data-forge-base]')],
      ['type',type('[role=searchbox]',' REL')],['read',wait(250)],
      ['composing',key('[role=searchbox]',{key:'Enter',isComposing:true})],['a',key('[role=searchbox]',{key:'a'})],
      ['enter',key('[role=searchbox]',{key:'Enter'})]]);
  });
  it('says when nothing matches',async()=>{
    await compare('BaseMenu','BaseMenu.tsx',menu(),[['open',openAndList('[data-forge-base]')],
      ['type',type('[role=searchbox]','hotfix')],['enter',key('[role=searchbox]',{key:'Enter'})],['read',wait(200)]]);
  });
  it('marks a missing branch, closes on a second press, and stays closed while hidden',async()=>{
    await compare('BaseMenu','BaseMenu.tsx',menu({missing:true,label:'topic',chosen:TOPIC}),[['open',openAndList('[data-forge-base]')],
      ['close',click('[data-forge-base]')],['hide',async({update})=>update({visible:false})],['press hidden',click('[data-forge-base]')],
      ['show',async c=>{await c.update({visible:true});await wait()(c);}]]);
  });
});

describe('HeadMenu',()=>{
  const LOCAL={ref:'refs/heads/feature',name:'feature',worktree:'/work/feature'};
  const OTHER={ref:'refs/heads/other',name:'other'};
  const REMOTE={ref:'refs/remotes/origin/main',name:'origin/main'};
  const LISTING={automatic:null,remote:[REMOTE],local:[LOCAL,OTHER]};
  const menu=(extra,lists)=>(framework,log)=>{
    let call=0;
    return {chosen:null,own:'main',missing:false,visible:true,t,...extra,
      list:async(query)=>{log.push(['list',query]);return lists?.[call++] ?? ok(LISTING);},choose:head=>log.push(['choose',head])};
  };
  it('lists own, local and remote rows and chooses a worktree branch',async()=>{
    await compare('HeadMenu','HeadMenu.tsx',menu(),[['open',openAndList('[data-forge-head]')],
      ['choose',clickText('[role=menuitem]','featureWorktree')]]);
  });
  it('shows a chosen missing branch and returns to the own checkout',async()=>{
    await compare('HeadMenu','HeadMenu.tsx',menu({chosen:{ref:OTHER.ref,name:'other',worktree:null},missing:true}),[['open',openAndList('[data-forge-head]')],
      ['type',type('[role=searchbox]','mai')],['own',clickText('[role=menuitem]','mainThis session')]]);
  });
  it('reports a failure',async()=>{
    await compare('HeadMenu','HeadMenu.tsx',menu({},[failed]),[['open',openAndList('[data-forge-head]')]]);
  });
});

describe('LensFilterMenu',()=>{
  const lenses=[{id:'fixture/exports',title:'Exports',count:1},{id:'fixture/tests',title:'Tests',count:null}];
  const lens=(extra)=>(framework,log)=>({lenses,chosen:null,run:{kind:'idle'},visible:true,t,choose:id=>log.push(['choose',id]),...extra});
  it('opens, chooses a lens and no lens',async()=>{
    await compare('LensFilter','LensFilter.tsx',lens(),[['open',click('[data-forge-filter-lens]')],
      ['choose',clickText('[role=menuitem]','Exports1')],['reopen',click('[data-forge-filter-lens]')],
      ['none',clickText('[role=menuitem]',en['filterLens.none'])]],{name:'LensFilterMenu'});
  });
  it('shows the chosen lens, its count and its progress',async()=>{
    for(const run of [{kind:'idle'},{kind:'running',done:null,total:null},{kind:'running',done:2,total:5},{kind:'ready',files:{}}])
      await compare('LensFilter','LensFilter.tsx',lens({chosen:lenses[0],run}),[['open',click('[data-forge-filter-lens]')],['hide',async({update})=>update({visible:false})]],{name:'LensFilterMenu'});
    await compare('LensFilter','LensFilter.tsx',lens({chosen:lenses[1]}),[],{name:'LensFilterMenu'});
  });
});

describe('ViewOptionsMenu',()=>{
  const options=(extra,log)=>({anyExpanded:false,hasFiles:true,split:true,wrap:false,hideTests:true,lenses:[],
    toggleExpansion:()=>log.push('expansion'),toggleSplit:()=>log.push('split'),toggleWrap:()=>log.push('wrap'),
    toggleTests:()=>log.push('tests'),refresh:()=>log.push('refresh'),chooseLens:id=>log.push(['lens',id]),...extra});
  const plugins=async(framework,React)=>{
    if(framework==='react') return close=>React.createElement('button',{type:'button',role:'menuitem',onClick:close},'Notes 2');
    const {createRawSnippet}=await import('svelte');
    return createRawSnippet(close=>({render:()=>'<button type="button" role="menuitem">Notes 2</button>',setup(node){node.addEventListener('click',()=>close()());}}));
  };
  const fold=level=>async({target})=>{if(level!==undefined)target.setAttribute('data-fold',level);};
  async function menu(extra,visible,level,steps) {
    const svelteRows=await plugins('svelte');
    return compare('ViewOptionsMenu','ViewOptionsMenu.tsx',(framework,log,React)=>({visible,t,
      options:options({plugins:framework==='react'?(close=>React.createElement('button',{type:'button',role:'menuitem',onClick:close},'Notes 2')):svelteRows,...extra},log)}),
      [['fold',fold(level)],...steps]);
  }
  it('lists every folded control outside a measured toolbar and closes on a second press',async()=>{
    await menu({},true,undefined,[['open',click('[data-forge-view-options]')],['close',click('[data-forge-view-options]')]]);
  });
  for(const level of ['1','2','3']) it('lists the controls folded at level '+level,async()=>{
    await menu({anyExpanded:true},true,level,[['open',click('[data-forge-view-options]')]]);
  });
  it('runs each control and closes, omits the test switch without one, and stays closed while hidden',async()=>{
    const steps=[];
    for(const name of [en['diff.expandAll'],en['diff.splitAria'],en['diff.wrapAria'],en['diff.refresh']])
      steps.push(['open '+name,click('[data-forge-view-options]')],['choose '+name,clickText('[role=menuitem]',name)]);
    await menu({hideTests:undefined},true,undefined,[...steps,['open',click('[data-forge-view-options]')],
      ['escape',async({dispatch})=>dispatch(()=>document.activeElement.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true})))]]);
    await menu({hasFiles:false},false,undefined,[['open hidden',click('[data-forge-view-options]')]]);
  });
  it('lists lenses at level 2, chooses one, and draws plugin rows that close the menu',async()=>{
    await menu({lenses:[{id:'fixture/exports',title:'Exports',count:1}]},true,'2',[['open',click('[data-forge-view-options]')],
      ['lens',clickText('[role=menuitem]','Exports1')],['reopen',click('[data-forge-view-options]')],['tests',clickText('[role=menuitem]',en['tests.hide'])],
      ['again',click('[data-forge-view-options]')],['plugin',clickText('[role=menuitem]','Notes 2')]]);
  });
});

describe('CommitMenu',()=>{
  const commit=(n,parent)=>({sha:String(n).repeat(40),title:'Commit '+n,authoredAt:'2020-01-0'+n+'T00:00:00Z',parent:parent===undefined?undefined:String(parent).repeat(40)});
  const LIST={commits:[commit(1),commit(2,1),commit(3,2),commit(4,9)],truncated:true};
  const settleOpen=c=>openAndList('[data-forge-commits]')(c);
  const shiftClick=sha=>async({query,dispatch})=>{dispatch(()=>query('[data-forge-commit="'+sha+'"]').closest('button').dispatchEvent(new MouseEvent('click',{bubbles:true,shiftKey:true})));};
  const row=sha=>async({query,dispatch})=>{dispatch(()=>query('[data-forge-commit="'+sha+'"]').closest('button').click());};
  const menu=(extra,results)=>(framework,log)=>{
    let call=0;
    return {chosen:null,visible:true,kept:'oldest',version:'v1',t,choose:range=>log.push(['choose',range]),...extra,
      list:async()=>{log.push('list');return results?.[call++] ?? ok(LIST);}};
  };
  it('lists commits, picks one, then a Shift run, and rejects a run off the first-parent line',async()=>{
    await compare('CommitMenu','CommitMenu.tsx',menu(),[['read',wait()],['open',settleOpen],['one',row(LIST.commits[0].sha)],
      ['reopen',settleOpen],['run',shiftClick(LIST.commits[2].sha)],
      ['update chosen',async({update})=>update({chosen:{from:LIST.commits[0].sha,to:LIST.commits[2].sha}})],
      ['open again',settleOpen],['off line',shiftClick(LIST.commits[3].sha)],['all',async c=>{await c.dispatch(()=>[...document.querySelectorAll('[role=menuitem]')][0].click());}]]);
  });
  it('shows a chosen single commit and a range on the trigger and keeps the newest note',async()=>{
    await compare('CommitMenu','CommitMenu.tsx',menu({kept:'newest',chosen:{from:LIST.commits[1].sha,to:LIST.commits[1].sha}}),[['read',wait()],['open',settleOpen],
      ['run from chosen',shiftClick(LIST.commits[2].sha)]]);
  });
  it('reports a failed read with a retry and renders nothing for a source without commits',async()=>{
    await compare('CommitMenu','CommitMenu.tsx',menu({},[failed]),[['read',wait()],['open',settleOpen],['retry',async c=>{await click('[role=status] button')(c);await wait()(c);}]]);
    await compare('CommitMenu','CommitMenu.tsx',menu({},[ok(null)]),[['read',wait()]]);
  });
  it('reads again for a new version and not while hidden',async()=>{
    await compare('CommitMenu','CommitMenu.tsx',menu({visible:false}),[['read',wait()],['show',async c=>{await c.update({visible:true});await wait()(c);}],
      ['version',async c=>{await c.update({version:'v2'});await wait()(c);}]]);
  });
});

describe('ForgeGlyph',()=>{
  for(const forge of ['github','gitlab','gitea',null]) for(const size of [undefined,12]) it(String(forge)+' '+String(size),async()=>{
    const [expected,actual]=await both(await original('src/client/glyphs.tsx','ForgeGlyph'),await port('ForgeGlyph'),()=>({forge,...(size===undefined?{}:{size})}));
    expect(actual).toEqual(expected);
  });
});

describe('ChangedFiles',()=>{
  const file=(path,extra)=>({path,previousPath:null,status:'modified',additions:3,deletions:1,binary:false,hunks:[],...extra});
  const FILES=[file('src/a.ts'),file('src/lib/b.ts',{previousPath:'src/b.ts'}),file('README.md',{additions:1200,deletions:0}),file('img/logo.png',{binary:true})];
  const props=(extra)=>(framework,log)=>({files:FILES,state:{query:'',collapsed:{},selected:'src/a.ts'},t,
    filter:q=>log.push(['filter',q]),toggle:p=>log.push(['toggle',p]),jump:p=>log.push(['jump',p]),
    threadCounts:new Map([['src/a.ts',2]]),viewed:new Set(['img/logo.png']),...extra});
  it('draws the tree with counts, threads, viewed and renamed rows and runs row actions',async()=>{
    await compare('ChangedFiles','ChangedFiles.tsx',props(),[
      ['toggle dir',async({queryAll,dispatch})=>dispatch(()=>queryAll('button[aria-expanded]')[0].click())],
      ['jump',async({query,dispatch})=>dispatch(()=>query('button[aria-label="README.md"]').click())],
      ['arrow left',key('button[aria-expanded]','ArrowLeft')],['arrow right',key('button[aria-expanded]','ArrowRight')],
      ['collapse',async({update})=>update({state:{query:'',collapsed:{src:true},selected:null}})],
      ['filter',type('input','zz')],['query',async({update})=>update({state:{query:'zz',collapsed:{},selected:null}})],
      ['query match',async({update})=>update({state:{query:'b',collapsed:{src:true},selected:null}})],
    ]);
  });
  it('draws a deleted file beside the added directory of the same path, at the top and inside a directory',async()=>{
    const files=[file('config',{status:'deleted'}),file('config/main',{status:'added'}),file('lib/config',{status:'deleted'}),file('lib/config/x.ts',{status:'added'}),file('lib/y.ts')];
    const records=await compare('ChangedFiles','ChangedFiles.tsx',props({files,state:{query:'',collapsed:{},selected:null}}),[
      ['collapse',async({update})=>update({state:{query:'',collapsed:{config:true,'lib/config':true},selected:null}})],
    ]);
    // Two rows named `config` at the top, and two inside `lib`.
    expect(JSON.stringify(records[0].root).match(/"config"/g)?.length).toBeGreaterThanOrEqual(4);
  });
  it('dismisses a renamed row\'s hover text when the row is clicked, and jumps',async()=>{
    vi.useFakeTimers();
    const renamedRow=({queryAll})=>queryAll('button').find(n=>n.getAttribute('aria-label')?.includes('src/b.ts'));
    const records=await compare('ChangedFiles','ChangedFiles.tsx',props(),[
      ['hover',async c=>{c.dispatch(()=>{const node=renamedRow(c);node.dispatchEvent(new PointerEvent('pointerover',{bubbles:true}));node.dispatchEvent(new PointerEvent('pointerenter'));});c.dispatch(()=>vi.advanceTimersByTime(600));}],
      ['click',async c=>{c.dispatch(()=>renamedRow(c).click());}]]);
    const tip=record=>record.portals.length;
    expect(tip(records[1])).toBeGreaterThan(tip(records[0]));
    expect(tip(records[2])).toBe(tip(records[0]));
    expect(records[2].log).toContainEqual(['jump','src/lib/b.ts']);
  });
  it('renders menu rows in the toolbar menu and jumps closing it',async()=>{
    await compare('ChangedFilesMenu','ChangedFiles.tsx',(framework,log)=>({...props()(framework,log),visible:true}),[
      ['open',click('[aria-haspopup=menu]')],['jump',async({query,dispatch})=>dispatch(()=>query('button[role=menuitem][aria-label="README.md"]').click())],
    ]);
    await compare('ChangedFilesMenu','ChangedFiles.tsx',(framework,log)=>({...props({files:[]})(framework,log),visible:true,loading:true}),[]);
  });
});

describe('FileTreePane',()=>{
  const FILES=[{path:'a.ts',previousPath:null,status:'added',additions:1,deletions:0,binary:false,hunks:[]}];
  for(const position of ['right','left','hidden']) it('resizes with the keyboard '+position,async()=>{
    await compare('FileTreePane','FileTreePane.tsx',(framework,log)=>({position,id:'tree-1',least:220,files:FILES,state:{query:'',collapsed:{},selected:null},t,
      filter:()=>{},toggle:()=>{},jump:()=>{},onWidth:w=>log.push(['width',w])}),[
      ['right',key('[role=separator]','ArrowRight')],['left',key('[role=separator]','ArrowLeft')],['end',key('[role=separator]','End')],
      ['home',key('[role=separator]','Home')],['other',key('[role=separator]','a')],['least',async({update})=>update({least:260})],
    ]);
  });
  it('bounds the pane by its parent, leaving the diff its least width, and follows a resize',async()=>{
    const widths={parent:580};
    // The double delivers a resize only to observers that observe the pane's parent, so the product must observe it.
    let observers=[];
    const parentOf=()=>document.querySelector('[data-position]')?.parentElement;
    vi.spyOn(HTMLElement.prototype,'clientWidth','get').mockImplementation(function(){return this.querySelector?.(':scope > [data-position]')?widths.parent:0;});
    vi.stubGlobal('ResizeObserver',class{constructor(c){this.callback=c;this.targets=new Set();observers.push(this);}observe(target){this.targets.add(target);}disconnect(){this.targets.clear();}});
    try {
      const records=await compare('FileTreePane','FileTreePane.tsx',(framework,log)=>{observers=[];widths.parent=580;return {position:'right',id:'tree-1',files:FILES,state:{query:'',collapsed:{},selected:null},t,
        filter:()=>{},toggle:()=>{},jump:()=>{},onWidth:w=>log.push(['width',w])};},[
        ['end',key('[role=separator]','End')],['narrower',async({dispatch})=>{widths.parent=400;dispatch(()=>{for(const o of observers) if(o.targets.has(parentOf())) o.callback([]);});}],
        ['wider',async({dispatch})=>{widths.parent=1200;dispatch(()=>{for(const o of observers) if(o.targets.has(parentOf())) o.callback([]);});}],['end again',key('[role=separator]','End')]]);
      expect(JSON.stringify(records[0])).toContain('"aria-valuemax":"260"');
    } finally { vi.restoreAllMocks(); vi.unstubAllGlobals(); }
  });
});

describe('WorktreeNameDialog',()=>{
  const dialog=(extra,results)=>(framework,log)=>{
    let call=0;
    return {mode:'name',initial:'dsh-',prefix:'dsh-',from:'refs/heads/main',named:false,t,close:()=>log.push('close'),...extra,
      submit:name=>{log.push(['submit',name]);const next=results?.[call++];return next instanceof Promise?next:Promise.resolve(next ?? 'accepted');}};
  };
  const field='[data-forge-worktree-name] input';
  const confirm=label=>clickText('[role=dialog] button',label);
  it('refuses names while they are typed and keeps Enter from requesting',async()=>{
    const steps=[];
    for(const value of ['','fix login','fix~1','-fix','/fix','worktree/','fix//login','fix..login','fix.','@','fix@{1}','fix/.login','fix.lock/login'])
      steps.push(['type '+value,type(field,value)],['enter '+value,key(field,{key:'Enter'})]);
    await compare('WorktreeNameDialog','WorktreeNameDialog.tsx',dialog(),steps);
  });
  it('hints at the prefix, the base, and HEAD',async()=>{
    await compare('WorktreeNameDialog','WorktreeNameDialog.tsx',dialog({prefix:'agent/',initial:'agent/'}),[['type',type(field,'agent/fix')]]);
    await compare('WorktreeNameDialog','WorktreeNameDialog.tsx',dialog({prefix:'',initial:'',from:null}),[]);
    await compare('WorktreeNameDialog','WorktreeNameDialog.tsx',dialog({mode:'retry',initial:'dsh-fix',named:true}),[]);
  });
  it('requests with Enter outside composition and closes once accepted',async()=>{
    await compare('WorktreeNameDialog','WorktreeNameDialog.tsx',dialog(),[['type',type(field,'dsh-fix')],
      ['composing',key(field,{key:'Enter',isComposing:true})],['a',key(field,{key:'a'})],['enter',async c=>{await key(field,{key:'Enter'})(c);await wait()(c);}]]);
  });
  it('stays busy until the Host answers, then shows its refusal for that name only',async()=>{
    await compare('WorktreeNameDialog','WorktreeNameDialog.tsx',dialog({},['branch-exists','invalid-name','failed']),[
      ['type',type(field,'dsh-taken')],['confirm',async c=>{await confirm(en['nameDialog.confirm'])(c);}],['answered',wait()],
      ['odd',type(field,'dsh-odd')],['confirm 2',async c=>{await confirm(en['nameDialog.confirm'])(c);await wait()(c);}],
      ['other',type(field,'dsh-other')],['confirm 3',async c=>{await confirm(en['nameDialog.confirm'])(c);await wait()(c);}],
      ['back to taken',type(field,'dsh-taken')]]);
  });
  it('returns a named request to generated names and cancels',async()=>{
    await compare('WorktreeNameDialog','WorktreeNameDialog.tsx',dialog({initial:'dsh-fix',named:true},['branch-exists']),[
      ['auto',async c=>{await confirm(en['nameDialog.auto'])(c);await wait()(c);}],['cancel',confirm(en['nameDialog.cancel'])],
      ['escape',async({dispatch})=>dispatch(()=>document.activeElement?.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true})))]]);
  });
});

describe('SubmitReview',()=>{
  const URL='https://github.com/octo/demo/pull/7';
  const selection=(extra={})=>({source:{kind:'change',url:URL,headSha:'h1',commits:null},comment:{path:'a.ts',side:'R',startLine:1,endLine:1,body:'Looks off',hunk:'@@'},...extra});
  async function review(setup,extra,steps) {
    const {ReviewQueue}=await originals[O+'src/client/review-queue.ts']();
    let queue;
    return compare('SubmitReview','SubmitReview.tsx',(framework,log)=>{
      localStorage.clear();
      const saved=setup?.saved;
      if(saved) localStorage.setItem('submit-review-'+framework,JSON.stringify({records:[],body:'',event:'comment',uncertain:null,...saved}));
      queue=new ReviewQueue('submit-review-'+framework);
      setup?.queue?.(queue);
      return {queue,url:URL,headSha:'h1',pending:null,events:null,busy:false,error:null,t,
        submit:()=>log.push('submit'),discard:undefined,close:()=>log.push('close'),check:()=>log.push('check'),reconcile:()=>log.push('reconcile'),...extra(log)};
    },steps.map(([l,s])=>[l,c=>s(c,queue)]));
  }
  const radio=value=>async({query,dispatch})=>{dispatch(()=>query('input[type=radio][value="'+value+'"]').click());};
  it('edits the summary and decision and requires a summary to request changes',async()=>{
    await review(undefined,()=>({}),[['type',async c=>{await c.dispatch(()=>{const node=c.query('textarea');Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype,'value').set.call(node,'Summary');node.dispatchEvent(new Event('input',{bubbles:true}));});}],
      ['request changes',radio('request-changes')],['approve',radio('approve')],['submit',clickText('[role=dialog] button',en['review.submit'])],['cancel',clickText('[role=dialog] button',en['review.cancel'])]]);
  });
  it('returns the summary and the decision to what the queue holds when it cannot save them',async()=>{
    const typeSummary=value=>async c=>{c.dispatch(()=>{const node=c.query('textarea');Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype,'value').set.call(node,value);node.dispatchEvent(new Event('input',{bubbles:true}));});};
    const records=await review(undefined,()=>({}),[
      ['full storage',async()=>{vi.spyOn(Storage.prototype,'setItem').mockImplementation(()=>{throw new Error('QuotaExceededError');});}],
      // A second refused edit leaves the queue's state as it was, so only the fields' own restoring shows it.
      ['type',typeSummary('Typed')],['approve',radio('approve')],['type again',typeSummary('Typed 2')],['request changes',radio('request-changes')],
      ['storage back',async()=>{vi.restoreAllMocks();}]]);
    // The live summary and the checked decision after the refused edits are those before them.
    const live=record=>JSON.stringify(record.portals).match(/":(?:value|checked)":"[^"]*"/g);
    expect(live(records.at(-1))).toEqual(live(records[0]));
    expect(JSON.stringify(records.at(-1).portals)).not.toContain('Typed');
  });
  it('blocks browser drafts beside a pending review, offers discarding, and limits decisions',async()=>{
    await review({saved:{comments:[selection()]}},log=>({pending:{comments:2},events:['comment'],discard:()=>log.push('discard')}),[
      ['discard',clickText('[role=dialog] button',en['review.discard'])],['keep',clickText('[role=group] button',en['review.cancel'])],
      ['discard again',clickText('[role=dialog] button',en['review.discard'])],['confirm',clickText('[role=group] button',en['review.discard'])],
      ['busy',async({update})=>update({busy:true})]]);
  });
  it('names a stale draft, a write error, and an uncertain write',async()=>{
    await review({saved:{comments:[selection({source:{kind:'change',url:URL,headSha:'old',commits:null}})]}},()=>({error:'Refused'}),[]);
    await review(undefined,()=>({error:'Refused'}),[]);
    await review({queue:q=>{q.begin({kind:'comment',headSha:'h1',comment:{path:'a.ts',side:'R',startLine:1,endLine:1,body:'x'}});}},()=>({}),[
      ['check',clickText('[role=dialog] button',en['review.recheck'])],['reconcile',clickText('[role=dialog] button',en['review.confirmRetry'])]]);
  });
});

describe('HostSettings',()=>{
  const stub=()=>import(/* @vite-ignore */'/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/index.ts');
  const COMMAND='glab auth login --hostname gitlab.example.com';
  async function hosts(options,steps=[]) {
    const {stubConfigForm}=await stub();
    const {HostSettingsForm}=await originals[O+'src/client/host-settings-form.ts']();
    let signIn;
    return compare('HostSettings','HostSettings.tsx',(framework,log,React)=>{
      const scope=stubConfigForm();
      if(options.unserved!==true) scope.publish({status:'ready',value:{hosts:options.hosts ?? ['gitlab.com']},base:{hosts:['gitlab.com']},user:{},writable:options.writable ?? true,revision:2});
      const form=new HostSettingsForm(scope.scope,()=>options.taken ?? []);
      const {hooks,...actions}=form.inject();
      signIn=createSnapshotStore(new Map(options.signIn ?? []));
      return {view:options.view ?? 'page',forge:options.forge ?? 'gitlab',...actions,useHostForm:observe(hooks.hostForm,framework,React),
        useSignIn:observe(signIn,framework,React),checkSignIn:(list,visibly)=>log.push(['check',[...list],visibly]),copyCommand:c=>log.push(['copy',c]),t};
    },steps.map(([l,s])=>[l,c=>s(c,signIn)]));
  }
  const add='input[aria-label="Host to add"]';
  it('names the list in the summary view',async()=>{await hosts({view:'summary'});});
  it('shows sign-in states, the command to copy, and the reason a host could not be checked',async()=>{
    await hosts({hosts:['gitlab.com','gitlab.example.com','git.corp'],signIn:[['gitlab.com',{state:'ready'}],
      ['gitlab.example.com',{state:'unauthenticated',signIn:{command:COMMAND}}],['git.corp',{state:'unavailable',message:'timed out'}]]},[
      ['copy',clickText('button',en['signin.copyShort'])],['recheck',click('button[aria-label="'+en['hosts.recheck']+'"]')],
      ['focus window',async({dispatch})=>dispatch(()=>window.dispatchEvent(new Event('focus')))],
      ['states',async({dispatch},s)=>dispatch(()=>s.set(new Map([['gitlab.com',{state:'checking'}]])))]]);
  });
  it('stages additions and removals, refuses bad hosts, and keeps one host',async()=>{
    await hosts({hosts:['gitlab.com'],taken:['github.com']},[
      ['remove last',click('[data-forge-host="gitlab.com"] button')],
      ['type bad',type(add,'not a host')],['add bad',key(add,'Enter')],['type taken',type(add,'github.com')],['add taken',clickText('button',en['hosts.add'])],
      ['type dup',type(add,'https://GITLAB.com/x')],['add dup',key(add,'Enter')],
      ['type ok',type(add,'gitlab.example.com:8443')],['composing',key(add,{key:'Enter',isComposing:true})],['add ok',key(add,'Enter')],
      ['remove first',click('[data-forge-host="gitlab.com"] button')],
      ['save',clickText('button',en['settings.save'])]]);
  });
  it('disables editing while read-only and when unserved',async()=>{
    await hosts({writable:false,forge:'github',hosts:['github.com']});
    await hosts({unserved:true});
  });
});

describe('ReviewComposer',()=>{
  /** A test that calls `rendering`, with the rendering clock installed around it and restored after. */
  const withClock=test=>async()=>{
    clock=controlRendering();
    try { await test(); } finally { clock.restore(); clock=undefined; }
  };
  const SOURCE={kind:'change',url:'https://github.com/octo/demo/pull/7',headSha:'h1',commits:null};
  const selection=(body='')=>({source:SOURCE,comment:{path:'a.ts',side:'R',startLine:3,endLine:5,body,hunk:'@@'}});
  const kit=childSlots('forgePanel',{'forge.diff.comment.actions':{kind:'list',entries:['notes']}});
  const textarea='section textarea';
  const typeArea=value=>async({query,dispatch})=>{dispatch(()=>{const node=query(textarea);Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype,'value').set.call(node,value);node.dispatchEvent(new Event('input',{bubbles:true}));});};
  const owners={};
  async function composer(body,actions,steps,extra={}) {
    const records=await compare('ReviewComposer','ReviewComposer.tsx',(framework,log,React)=>{
      // Owner keys are recorded once per framework below; React calls renderActions on every render, Svelte when it changes.
      const render=kit.renderSlot(framework,React,owners[framework]=[]);
      return {selection:selection(body),t,close:()=>log.push('close'),...(extra.visible===undefined?{}:{visible:extra.visible}),
        actions:{source:SOURCE,addToInput:s=>{log.push(['quote',s.comment.body]);return actions.accept ?? true;},onQuoted:s=>log.push(['quoted',s.comment.body]),
          ...(actions.queue?{queue:async s=>{log.push(['queue',s.comment.body]);return actions.queue();}}:{}),
          ...(actions.publish?{publish:async s=>{log.push(['publish',s.comment.body]);return actions.publish();}}:{}),
          reviewStarted:actions.reviewStarted,publishingBlocked:actions.blocked,
          renderActions:owner=>render('forge.diff.comment.actions',owner)}};
    },steps,{svelte:{context:kit.context}});
    expect(owners.svelte[0]).toEqual(owners.react[0]);
    return records;
  }
  it('quotes into the input once text is written and closes',async()=>{
    await composer('',{},[['type',typeArea('Looks off')],['quote',clickText('section button',en['review.addToInput'])],['blank',typeArea('  ')]]);
  });
  it('keeps the form when the input refuses the quote',async()=>{
    await composer('Note',{accept:false},[['new body',async({update})=>update({selection:selection('Fresh')})],
      ['quote',clickText('section button',en['review.addToInput'])],['type clears',typeArea('Note 2')],
      // The reset default follows the selection's body; the edited live text stays.
      ['newer body',async({update})=>update({selection:selection('Fresher')})]]);
  });
  it('queues on the pending review and publishes through the split menu, keeping text on failure',withClock(async()=>{
    const fail='Refused';
    await composer('Draft',{queue:async()=>fail,publish:async()=>undefined,reviewStarted:true},[
      ['queue',clickSettled('section button',en['review.queue'])],['rendered',rendering],
      ['menu',click('section button[aria-haspopup=menu]')],['publish',async c=>{await clickText('[role=menuitem]',en['review.publish'])(c);await wait()(c);}]]);
    // A send that throws at once keeps the field focused, as it is enabled again before the next rendering update.
    // The tag of the focused element in a step's record (the composer's textarea, or none once focus went to the body).
    const focusedIn=record=>{
      const find=nodes=>{for(const node of nodes){if(typeof node!=='object' || node===null) continue;if(node.attributes?.[':focused']==='true') return node.tag;const inner=find(node.children ?? []);if(inner) return inner;}return undefined;};
      return find([...record.root,...record.portals])==='textarea';
    };
    const thrown=await composer('Draft',{queue:async()=>{throw Error('x');}},[['start',clickSettled('section button',en['review.startReview'])],['rendered',rendering]]);
    expect(thrown.map(focusedIn)).toEqual([true,true,true]);
    // A send still pending at a rendering update: the disabled field loses focus there and stays blurred after it fails or throws.
    let pending;
    const later=()=>new Promise((resolve,reject)=>{pending={resolve,reject};});
    for(const end of [p=>p.resolve('Refused'),p=>p.reject(Error('x'))]) {
      const records=await composer('Draft',{queue:later},[['start',clickText('section button',en['review.startReview'])],['pending',rendering],
        ['settled',async c=>{c.dispatch(()=>end(pending));await wait()(c);}],['rendered',rendering]]);
      expect(records.map(focusedIn)).toEqual([true,true,false,false,false]);
    }
  }));
  it('publishes directly without a review queue, blocked while a write runs, and hides the split action when not visible',async()=>{
    await withClock(async()=>{await composer('Draft',{publish:async()=>'No'},[['publish',clickSettled('section button',en['review.publish'])],['rendered',rendering]]);})();
    await composer('Draft',{publish:async()=>undefined,blocked:true},[]);
    await composer('Draft',{queue:async()=>undefined},[],{visible:false});
  });
});

describe('ReviewControls',()=>{
  const COUNTS={all:6,interface:1,implementation:2,test:3};
  let fonts;
  beforeEach(()=>{fonts=new EventTarget();Object.defineProperty(document,'fonts',{configurable:true,value:fonts});});
  afterEach(()=>{Reflect.deleteProperty(document,'fonts');vi.restoreAllMocks();vi.unstubAllGlobals();});
  const lens=(log,extra={})=>({lens:'all',counts:COUNTS,hideTests:false,t,choose:l=>log.push(['choose',l]),...extra});
  const seg=v=>'[role=radiogroup][aria-label="'+en['lens.aria']+'"] [data-segment="'+v+'"]';
  it('LensControl chooses by click and walks enabled lenses by key, moving the focus',async()=>{
    await compare('LensControl','ReviewControls.tsx',(f,log)=>({...lens(log),need:w=>log.push(['need',w])}),[
      ['click',click(seg('interface'))],['right',key(seg('all'),'ArrowRight')],['end',key(seg('all'),'End')],['home',key(seg('all'),'Home')],
      ['left',key(seg('all'),'ArrowLeft')],['up',key(seg('all'),'ArrowUp')],['down',key(seg('all'),'ArrowDown')],['other',key(seg('all'),'a')]]);
    await compare('LensControl','ReviewControls.tsx',(f,log)=>({...lens(log,{hideTests:true,lens:'test'}),need:w=>log.push(['need',w])}),[]);
  });
  it('LensControl shows counts while they fit, labels alone otherwise, and measures again on resize and font loads',async()=>{
    const widths={cell:400,counted:300,labels:200};
    let resized=[];
    vi.stubGlobal('ResizeObserver',class{constructor(c){resized.push(c);}observe(){}disconnect(){}});
    const part=element=>{
      const measures=element.parentElement;
      if(measures?.getAttribute('aria-hidden')==='true') return element===measures.firstElementChild?'counted':'labels';
      if(element.querySelector(':scope > [aria-hidden=true] > div > [role=radiogroup]')) return 'root';
      if(element.firstElementChild?.querySelector(':scope > [aria-hidden=true] > div > [role=radiogroup]')) return 'cell';
      return null;
    };
    vi.spyOn(HTMLElement.prototype,'getBoundingClientRect').mockImplementation(function(){
      const role=part(this);
      return new DOMRect(0,0,role==='cell'?widths.cell:role==='root'?Math.max(0,widths.cell-16):role==='counted'?widths.counted:role==='labels'?widths.labels:0,28);
    });
    const resize=cell=>async({dispatch})=>{widths.cell=cell;dispatch(()=>{for(const r of resized) r();});};
    await compare('LensControl','ReviewControls.tsx',(f,log)=>{widths.cell=400;resized=[];return {...lens(log,{lens:'interface'}),need:w=>log.push(['need',w])};},[
      ['narrow',resize(250)],['zero',resize(0)],['wide',resize(500)],
      ['fonts',async({dispatch})=>{widths.cell=260;dispatch(()=>fonts.dispatchEvent(new Event('loadingdone')));}]]);
  });
  it('SegmentedChoice names a hidden count in its hover text',async()=>{
    vi.useFakeTimers();
    const segments=[{value:'a',label:'A',count:2,disabledTip:null},{value:'b',label:'B',count:null,disabledTip:null},{value:'c',label:'C',count:1,disabledTip:'Off'}];
    await compare('SegmentedChoice','ReviewControls.tsx',(f,log)=>({label:'Filter',value:'a',choose:v=>log.push(v),counted:false,segments}),[
      // React emulates pointer enter from pointerover; Svelte listens to the native event. Send both.
      ['hover',async({query,dispatch})=>{dispatch(()=>{const node=query('[data-segment=a]');node.dispatchEvent(new PointerEvent('pointerover',{bubbles:true}));node.dispatchEvent(new PointerEvent('pointerenter'));});dispatch(()=>vi.advanceTimersByTime(600));}]]);
  });
  it('LensMenu names the lens, chooses another, disables the hidden test lens, and stays closed while hidden',async()=>{
    const trigger='[data-forge-lens-menu]';
    await compare('LensMenu','ReviewControls.tsx',(f,log)=>({...lens(log),visible:true}),[['open',click(trigger)],['choose',clickText('[role=menuitem]',en['lens.implementation']+'2')],['reopen',click(trigger)],['close',click(trigger)]]);
    await compare('LensMenu','ReviewControls.tsx',(f,log)=>({...lens(log,{hideTests:true,counts:{...COUNTS,test:0}}),visible:true}),[['open',click(trigger)]]);
    await compare('LensMenu','ReviewControls.tsx',(f,log)=>({...lens(log),visible:false}),[['open',click(trigger)]]);
  });
  it('HideTestsSwitch toggles from the switch and its label; ViewedProgress shows the share',async()=>{
    await compare('HideTestsSwitch','ReviewControls.tsx',(f,log)=>({hidden:false,toggle:()=>log.push('toggle'),t}),[['switch',click('[role=switch]')],['label',click('[data-forge-hide-tests] span')]]);
    await compare('ViewedProgress','ReviewControls.tsx',()=>({viewed:2,total:4,t}),[]);
    await compare('ViewedProgress','ReviewControls.tsx',()=>({viewed:0,total:0,t}),[]);
  });
});

describe('ReviewThreads and ThreadList',()=>{
  const tHost=(k,p)=>t(k,{forge:'GitHub',noun:'PR',...p});
  const OLD='b'.repeat(40);
  const LINE={kind:'line',side:'R',startLine:3,endLine:3};
  let fx;
  beforeEach(async()=>{
    fx=await originals[O+'tests/thread-fixtures.client.ts']();
    Object.defineProperty(Element.prototype,'scrollIntoView',{configurable:true,value(){}});
  });
  afterEach(()=>{Reflect.deleteProperty(Element.prototype,'scrollIntoView');});
  const acts=(log,extra={})=>({author:'octo',focused:null,forge:'github',addToInput:(th,r)=>{log.push(['quote',th.id,r]);return extra.accept ?? true;},
    openLink:u=>log.push(['link',u]),readText:async(c,p)=>{log.push(['read',c.slice(0,7),p]);return extra.read ?? {ok:true,value:'a\nb\nc'};},
    inputFailed:()=>log.push('failed'),writes:null,...extra.over});
  const writes=(log,results=[])=>({write:async w=>{log.push(['write',w]);const r=results.shift();if(r instanceof Error) throw r;return r;},reviewStarted:false,canReview:true});
  const card=(make,steps,extra={})=>compare('ThreadCard','ReviewThreads.tsx',(f,log)=>{const {thread,place=LINE,...rest}=make(log);return {thread,place,actions:acts(log,rest),t:tHost};},steps);
  const typeArea=(selector,value)=>async({query,dispatch})=>{dispatch(()=>{const node=query(selector);Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype,'value').set.call(node,value);node.dispatchEvent(new Event('input',{bubbles:true}));});};
  const settle=async c=>{await wait()(c);};
  it('Avatar shows the image, the first letter after an error, or a mark',async()=>{
    await compare('Avatar','ReviewThreads.tsx',()=>({author:{login:'octo',avatarUrl:'https://avatars.example/u/1',bot:false}}),[['error',async({query,dispatch})=>dispatch(()=>query('img').dispatchEvent(new Event('error')))]]);
    await compare('Avatar','ReviewThreads.tsx',()=>({author:null,size:24}),[]);
  });
  it('ThreadCard shows comments with tags and Markdown, quotes, refuses, and opens its page',async()=>{
    const thread=fx.reviewThread({comments:[fx.reviewComment({author:{login:'octo',avatarUrl:null,bot:false},body:'**Bold** <b>raw</b> `x`'}),fx.reviewComment({author:{login:'ci',avatarUrl:null,bot:true},pending:true}),fx.reviewComment({author:null})]});
    await card(()=>({thread}),[['quote',clickText('button',en['review.addToInput'])],['open',clickText('button',tHost('thread.openOnHost'))]]);
    await card(()=>({thread,accept:false}),[['quote',async c=>{await clickText('button',en['review.addToInput'])(c);await settle(c);}]]);
    const file=fx.reviewThread({subject:'file',current:null,original:null,comments:[fx.reviewComment({url:null})]});
    await card(()=>({thread:file,place:{kind:'file'}}),[]);
  });
  it('ThreadCard measures ages anew on every update, even one that keeps the thread',async()=>{
    // A comment made an hour before the clock starts; the clock moves a day, then the place changes with the same thread.
    const start=Date.parse('2026-10-09T00:00:00Z');
    const thread=fx.reviewThread({comments:[fx.reviewComment({createdAt:new Date(start-3_600_000).toISOString(),updatedAt:new Date(start-3_600_000).toISOString()})]});
    vi.useFakeTimers({toFake:['Date']});
    const records=await compare('ThreadCard','ReviewThreads.tsx',(f,log)=>{vi.setSystemTime(start);return {thread,place:LINE,actions:acts(log,{}),t:tHost};},[
      ['a day later',async({update})=>{vi.setSystemTime(start+86_400_000);update({place:{...LINE}});}]]);
    vi.useRealTimers();
    expect(JSON.stringify(records.at(-1).root)).not.toEqual(JSON.stringify(records[0].root));
  });
  it('ThreadCard folds a resolved thread until unfolded or jumped to',async()=>{
    const thread=fx.reviewThread({id:'r1',resolved:true});
    await card(()=>({thread}),[['expand',clickText('button',en['thread.expand'])],['collapse',clickText('button',en['thread.collapse'])]]);
    await card(()=>({thread,over:{focused:{id:'r1',revision:1}}}),[['collapse',clickText('button',en['thread.collapse'])]]);
  });
  it('ThreadCard shows an outdated thread with its hunk and the file at that commit',async()=>{
    const thread=fx.reviewThread({id:'old',current:null,original:{commit:OLD,startLine:2,endLine:3},diffHunk:'@@ -1 +1,3 @@\n a\n+b\n+c'});
    await card(()=>({thread,place:{kind:'outdated'}}),[['view',async c=>{await clickText('button',en['thread.viewOriginal'])(c);await settle(c);}],['hide',clickText('button',en['thread.hideOriginal'])]]);
    await card(()=>({thread,place:{kind:'outdated'},read:{ok:false,error:{message:'gone'}}}),[['view',async c=>{await clickText('button',en['thread.viewOriginal'])(c);await settle(c);}]]);
    await card(()=>({thread:{...thread,side:'L',diffHunk:null},place:{kind:'outdated'}}),[]);
  });
  it('ThreadCard replies at once or into a review, keeping text after a refusal, and resolves',async()=>{
    const thread=fx.reviewThread({id:'t1',viewerCanReply:true,viewerCanResolve:true});
    await card(log=>({thread,over:{writes:writes(log,['Locked',undefined,undefined,'No',new Error('x')])}}),[
      ['open reply',clickText('button',en['thread.replyPlaceholder'])],['type',typeArea('textarea','Thanks')],
      ['reply',async c=>{await clickText('button',en['thread.reply'])(c);await settle(c);}],
      ['menu',click('button[aria-haspopup=menu][aria-label="'+en['thread.replyActions']+'"]')],
      ['start',async c=>{await clickText('[role=menuitem]',en['review.startReview'])(c);await settle(c);}],
      ['resolve',async c=>{await clickText('button',en['thread.resolve'])(c);await settle(c);}],
      ['resolve refused',async c=>{await clickText('button',en['thread.resolve'])(c);await settle(c);}],
      ['resolve throws',async c=>{await clickText('button',en['thread.resolve'])(c);await settle(c);}]]);
    await card(log=>({thread,over:{writes:{...writes(log),reviewStarted:true}}}),[['open reply',clickText('button',en['thread.replyPlaceholder'])],['type',typeArea('textarea','Q')],
      ['queue',async c=>{await clickText('button',en['review.queue'])(c);await settle(c);}]]);
    await card(log=>({thread,over:{writes:{...writes(log),canReview:false}}}),[['open reply',clickText('button',en['thread.replyPlaceholder'])],['cancel',clickText('button',en['review.cancel'])]]);
  });
  it('ThreadCard edits and deletes the user\'s comment, asking first',async()=>{
    const own=()=>fx.reviewThread({id:'t2',comments:[fx.reviewComment({id:'c1',body:'Mine',viewerCanEdit:true,viewerCanDelete:true})]});
    const menu='button[aria-haspopup=menu]';
    const thread=own();
    await card(log=>({thread,over:{writes:writes(log,['Refused',undefined])}}),[
      ['menu',click(menu)],['edit',clickText('[role=menuitem]',en['review.edit'])],['type',typeArea('textarea','Mine 2')],
      ['save refused',async c=>{await clickText('button',en['thread.save'])(c);await settle(c);}],['save',async c=>{await clickText('button',en['thread.save'])(c);await settle(c);}],
      ['menu again',click(menu)],['delete',clickText('[role=menuitem]',en['review.remove'])],['cancel',clickText('[role=group] button',en['review.cancel'])]]);
    await card(log=>({thread,over:{writes:writes(log,['Nope'])}}),[['menu',click(menu)],['delete',clickText('[role=menuitem]',en['review.remove'])],
      ['confirm',async c=>{await clickText('[role=group] button',en['review.remove'])(c);await settle(c);}]]);
  });
  it('ThreadCard keeps a reply and a comment edit open together, folding only once both close',async()=>{
    const thread=fx.reviewThread({id:'t4',viewerCanReply:true,comments:[fx.reviewComment({id:'c4',body:'Mine',viewerCanEdit:true})]});
    await compare('ThreadCard','ReviewThreads.tsx',(f,log)=>({thread,place:LINE,actions:acts(log,{over:{writes:writes(log)}}),t:tHost}),[
      ['open reply',clickText('button',en['thread.replyPlaceholder'])],['menu',click('button[aria-haspopup=menu]')],
      ['edit',clickText('[role=menuitem]',en['review.edit'])],['resolved elsewhere',async({update})=>update({thread:{...thread,resolved:true}})],
      ['cancel edit',async({dispatch})=>dispatch(()=>[...document.querySelectorAll('[data-forge-thread-comment] button')].find(n=>n.textContent===en['review.cancel']).click())],
      ['cancel reply',clickText('button',en['review.cancel'])]]);
  });
  it('ThreadCard keeps a thread resolved elsewhere open while a reply is written',async()=>{
    const thread=fx.reviewThread({id:'t3',viewerCanReply:true});
    await compare('ThreadCard','ReviewThreads.tsx',(f,log)=>({thread,place:LINE,actions:acts(log,{over:{writes:writes(log)}}),t:tHost}),[
      ['open reply',clickText('button',en['thread.replyPlaceholder'])],
      ['resolved elsewhere',async({update})=>update({thread:{...thread,resolved:true}})],
      ['cancel',clickText('button',en['review.cancel'])]]);
  });
  it('OutdatedThreads renders nothing empty, folds, and opens again for a later jump',async()=>{
    const thread=fx.reviewThread({id:'old',current:null,original:{commit:OLD,startLine:2,endLine:3}});
    await compare('OutdatedThreads','ReviewThreads.tsx',(f,log)=>({threads:[],actions:acts(log),t:tHost}),[]);
    await compare('OutdatedThreads','ReviewThreads.tsx',(f,log)=>({threads:[thread],actions:acts(log),t:tHost}),[
      ['fold',clickText('[data-forge-outdated-threads] > div button',en['thread.collapse'])],
      ['jump',async({update},)=>update({actions:{...acts([]),focused:{id:'old',revision:2}}})],
      ['fold again',clickText('[data-forge-outdated-threads] > div button',en['thread.collapse'])],
      ['unfold',clickText('[data-forge-outdated-threads] > div button',en['thread.expand'])]]);
  });
  const list=(entries,extra={},steps=[])=>compare('ThreadList','ThreadList.tsx',(f,log)=>({entries,files:extra.files ?? [],truncated:extra.truncated ?? false,url:'https://github.com/octo/demo/pull/7',
    filter:extra.filter ?? 'all',claim:false,claimed:()=>log.push('claimed'),choose:v=>log.push(['choose',v]),open:(e,c)=>log.push(['open',e.thread.id,c]),
    openLink:u=>log.push(['link',u]),forge:'github',close:()=>log.push('close'),t:tHost}),steps);
  it('ThreadList says when there are none, orders and describes threads, and acts',async()=>{
    await list([]);
    await list([{thread:fx.reviewThread(),place:LINE}],{filter:'resolved',truncated:true});
    const entries=[
      {thread:fx.reviewThread({id:'gone',current:null,original:{commit:OLD,startLine:2,endLine:3},comments:[fx.reviewComment(),fx.reviewComment()]}),place:{kind:'outdated'}},
      {thread:fx.reviewThread({id:'late'}),place:{kind:'line',side:'R',startLine:9,endLine:9}},
      {thread:fx.reviewThread({id:'away',current:null,original:null,resolved:true}),place:{kind:'elsewhere'}},
      {thread:fx.reviewThread({id:'whole',subject:'file',current:null,original:null}),place:{kind:'file'}},
      {thread:fx.reviewThread({id:'early',comments:[fx.reviewComment({body:'# Title\n> **Note** `code` [link](https://example.test) <sub>x</sub>',author:{login:'ci',avatarUrl:null,bot:true}})]}),place:{kind:'line',side:'L',startLine:2,endLine:4}},
    ];
    await list(entries,{},[['open',click('[data-forge-thread-item=gone]')],['filter',click('[role=radio][data-segment=unresolved]')],['key',key('[role=radio][data-segment=all]','ArrowRight')],
      ['escape',key('[data-forge-thread-list]','Escape')],['close',click('button[aria-label="'+en['thread.close']+'"]')],['back',clickText('button',en['thread.back'])],
      ['scrim',click('[aria-hidden=true]')],['all',clickText('button',tHost('thread.openAll'))]]);
  });
  it('ThreadList groups threads by file in file order and claims focus once opened',async()=>{
    const at=(id,path,side,line)=>({thread:fx.reviewThread({id,path}),place:{kind:'line',side,startLine:line,endLine:line}});
    const files=[fx.diffFile('b.ts',[{oldStart:1,oldLines:2,newStart:1,newLines:2,lines:[' a','-b','+B']}])];
    await list([{thread:fx.reviewThread({path:'c.ts',comments:[]}),place:{kind:'file'}},at('late','b.ts','L',9),at('added','b.ts','R',2),at('other','a.ts','R',3),at('deleted','b.ts','L',2)],{files,filter:'unresolved'},
      [['claim',async({update})=>update({claim:true})]]);
  });
});

describe('WorktreeToggle',()=>{
  const BASES={current:{ref:'refs/heads/main',name:'main'},defaults:[{ref:'refs/remotes/upstream/master',name:'upstream/master',remote:'upstream'}],
    local:[{ref:'refs/heads/release',name:'release'},{ref:'refs/heads/feat/x',name:'feat/x'}],
    remotes:[{name:'upstream',repository:'acme/demo',branches:[{ref:'refs/remotes/upstream/feat/y',name:'upstream/feat/y'}]},{name:'team/fork',repository:null,branches:[{ref:'refs/remotes/team/fork/idea',name:'team/fork/idea'}]}]};
  let cf;
  beforeEach(async()=>{cf=await originals[O+'tests/client-fixtures.client.ts']();});
  const editable=(over={},checkout)=>{const s=cf.ready({worktree:cf.worktree({editable:true,...over})});return checkout===undefined?s:{...s,checkout};};
  let panel;
  const toggle=(state,steps=[],opts={})=>compare('WorktreeToggle','WorktreeToggle.tsx',(f,log,React)=>{
    panel=createSnapshotStore({state:typeof state==='function'?state():state,disconnected:false});
    const results=[...(opts.requests ?? [])];
    return {usePanel:observe(panel,f,React),t:opts.t ?? t,
      request:async(from,name)=>{log.push(['request',from,name]);return results.shift() ?? 'accepted';},
      cancel:async()=>{log.push('cancel');return true;},
      bases:async(q)=>{log.push(['bases',q]);return opts.bases ?? {ok:true,value:BASES};}};
  },steps.map(([l,s])=>[l,c=>s(c,panel)]));
  const publish=state=>async({dispatch},p)=>dispatch(()=>p.set({state,disconnected:false}));
  const box='input[type=checkbox]';
  const openMenu=async c=>{await click('button[aria-haspopup=menu]')(c);await wait()(c);};
  it('renders nothing before a state, once not editable, while inspecting, on failure, and outside Git',async()=>{
    await toggle(null);
    await toggle(()=>cf.ready());
    await toggle(()=>editable({},{state:'pending'}));
    await toggle(()=>editable({},{state:'failed',message:'git status failed'}));
    await toggle(()=>editable({blocker:'not-git'},{state:'none'}));
  });
  it('shows the current branch, requests from it, holds the check until answered, and withdraws',async()=>{
    await toggle(()=>editable(),[['tip',click('[data-forge-current-branch]')],['check',click(box)],
      ['host answers',async(c,p)=>{await wait()(c);await publish(editable({request:{from:'refs/heads/main',name:null}}))(c,p);}],
      ['uncheck',click(box)],['host clears',async(c,p)=>{await wait()(c);await publish(editable())(c,p);}]]);
    await toggle(()=>editable({},{state:'ready',checkout:{...cf.ready().checkout.checkout,branch:null,commit:'abc1234'}}),[['check',async c=>{await click(box)(c);await wait()(c);}]]);
    await toggle(()=>editable({blocker:'dirty'}),[]);
    await toggle(()=>editable({blocker:'dirty',request:{from:null,name:null}}),[]);
  });
  it('lists pinned, local, and remote branches, chooses one, filters, and reports failures',async()=>{
    await toggle(()=>editable({request:{from:'main',name:null}}),[['open',openMenu],['choose',clickText('[role=menuitem]','release')],
      ['reopen',openMenu],['same',clickText('[role=menuitem]','main'+en['worktree.currentBranch'])],
      ['again',openMenu],['filter',async c=>{await type('[role=searchbox]','feat')(c);await wait(200)(c);}],['none',async c=>{await type('[role=searchbox]','zzz')(c);await wait(200)(c);}],
      ['toggle closed',click('button[aria-haspopup=menu]')]]);
    await toggle(()=>editable({request:{from:'main',name:null}}),[['open',openMenu]],{bases:{ok:false,error:{message:'boom'}}});
  });
  it('names the branch in the dialog, shows a chosen name, and stays fixed while created',async()=>{
    await toggle(()=>editable({request:{from:'refs/heads/main',name:null}}),[['open',openMenu],
      ['name entry',click('[data-forge-worktree-name-entry]')],
      ['type',type('[data-forge-worktree-name] input','dsh-topic')],['save',async c=>{await clickText('button',en['nameDialog.confirm'])(c);await wait()(c);}]],{requests:['accepted']});
    await toggle(()=>editable({request:{from:'refs/heads/main',name:'dsh-topic'}}),[['open',openMenu]]);
    await toggle(()=>editable({request:{from:null,name:'dsh-topic'}}),[]);
    await toggle(()=>editable({request:{from:'main',name:null},creation:cf.creation()}),[['failed',publish(editable({request:{from:'main',name:null},failure:cf.failure()}))]]);
  });
});

describe('WorktreeProgress',()=>{
  let cf;
  beforeEach(async()=>{cf=await originals[O+'tests/client-fixtures.client.ts']();});
  const requested=(from='main',over={},name=null)=>cf.ready({worktree:cf.worktree({request:{from,name},...over})});
  const removed=(branchExists=true,over={})=>cf.ready({directory:'/work/repo-dsh',worktree:cf.worktree({created:cf.created(),missing:{branchExists},...over})});
  const progress=(state,steps=[],opts={})=>{let panel;return compare('WorktreeProgress','WorktreeProgress.tsx',(f,log,React)=>{
    panel=createSnapshotStore({state:typeof state==='function'?state():state,disconnected:false});
    const restores=[...(opts.restores ?? [])];
    return {usePanel:observe(panel,f,React),t,stop:()=>log.push('stop'),retry:x=>log.push(['retry',x]),withdraw:()=>log.push('withdraw'),
      request:async(from,name)=>{log.push(['request',from,name]);return 'accepted';},
      restore:async()=>{log.push('restore');const r=restores.shift();if(r instanceof Error) throw r;return r;},leave:()=>log.push('leave')};
  },steps.map(([l,s])=>[l,c=>s(c,panel)]));};
  const publish=state=>async({dispatch},p)=>dispatch(()=>p.set({state:typeof state==='function'?state():state,disconnected:false}));
  it('renders nothing without an attempt, a waiting message, or a removal',async()=>{
    await progress(null);
    await progress(()=>requested());
    await progress(()=>cf.ready({worktree:cf.worktree({created:cf.created()})}));
    await progress(()=>cf.ready({worktree:cf.worktree({missing:{branchExists:true}})}));
    await progress(()=>requested('main',{failure:cf.failure()}));
  });
  it('follows a running creation, its details, stop, fetch step, and its end',async()=>{
    await progress(()=>requested('main',{creation:cf.creation(),waiting:'creation'}),[['details',clickText('button',en['creation.details'])],['stop',clickText('button',en['creation.cancel'])],
      ['checkout',publish(()=>requested('main',{creation:cf.creation({phase:'checkout'}),waiting:'creation'}))],['ends',publish(()=>requested('main'))]]);
    await progress(()=>requested(null,{creation:cf.creation({from:null,held:false})}));
    await progress(()=>requested('refs/remotes/origin/dev',{creation:cf.creation({from:'refs/remotes/origin/dev',fetch:true,phase:'fetch'}),waiting:'creation'}));
  });
  it('offers another attempt, the fetched version, a rename, or withdrawing after a failure or stop',async()=>{
    await progress(()=>requested('main',{failure:cf.failure(),waiting:'creation'}),[['retry',clickText('button',en['creation.retry'])],['skip',clickText('button',en['creation.skip'])],
      ['attempt',publish(()=>requested('main',{creation:cf.creation(),waiting:'creation'}))]]);
    await progress(()=>requested(null,{failure:cf.failure({branch:null,from:null}),waiting:'creation'}));
    await progress(()=>requested('refs/remotes/origin/dev',{failure:cf.failure({phase:'fetch',fetch:true,from:'refs/remotes/origin/dev'}),waiting:'creation'}),[['fetched',clickText('button',en['creation.useFetched'])]]);
    await progress(()=>requested('main',{failure:cf.failure({exists:true}),waiting:'creation'},'dsh/taken'),[
      ['rename',clickText('button',en['creation.rename'])],
      ['type',type('[data-forge-worktree-name] input','dsh/other')],['save',async c=>{await clickText('button',en['nameDialog.retry'])(c);await wait()(c);}]]);
    await progress(()=>requested('main',{failure:cf.failure({exists:true}),waiting:'creation'}));
    await progress(()=>requested('main',{waiting:'creation'}));
  });
  it('restores a removed worktree, shows a failure, follows another surface, and leaves',async()=>{
    await progress(()=>removed(null),[['restore',async c=>{await clickText('button',en['missing.restore'])(c);}],['answered',wait()],
      ['again',async c=>{await clickText('button',en['missing.restore'])(c);await wait()(c);}],['again throws',async c=>{await clickText('button',en['missing.restore'])(c);await wait()(c);}],
      ['leave',clickText('button',en['missing.leave'])],['host restores',publish(()=>removed(true,{restoration:{phase:'checkout'}}))],['back',publish(()=>cf.ready({worktree:cf.worktree({created:cf.created()})}))]],
      {restores:[undefined,'disk full',new Error('lost')]});
    await progress(()=>removed(false,{waiting:'restoration'}));
  });
});

describe('EnvironmentRows',()=>{
  const SESSION='session-1';
  let cf,cm;
  beforeEach(async()=>{
    cf=await originals[O+'tests/client-fixtures.client.ts']();
    cm=await import(/* @vite-ignore */'/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/context-menu.ts');
  });
  afterEach(()=>{Reflect.deleteProperty(document,'visibilityState');});
  const kit=childSlots('forgePanel',{},['contextMenu.button']);
  const stores={};
  const checkout=(state,home,steps=[])=>compare('CheckoutRow','EnvironmentRows.tsx',(f,log,React)=>{
    stores.panel=createSnapshotStore({state:typeof state==='function'?state():state,disconnected:false});
    const host=createSnapshotStore({home,isLoopback:true});
    return {sessionId:SESSION,usePanel:observe(stores.panel,f,React),useHost:observe(host,f,React),useContextMenu:cm.contextMenuHook(target=>log.push(['menu',target])),
      renderFactorySlot:kit.renderFactorySlot(f,React),refreshIfStale:()=>log.push('refresh'),restore:()=>log.push('restore'),t};
  },steps,{svelte:{context:kit.context}});
  const publish=state=>async({dispatch})=>dispatch(()=>stores.panel.set({state,disconnected:false}));
  const hover=selector=>async({query,dispatch})=>{dispatch(()=>{const node=query(selector);node.dispatchEvent(new PointerEvent('pointerover',{bubbles:true}));node.dispatchEvent(new PointerEvent('pointerenter'));});};
  it('CheckoutRow refreshes on show, focus, and visibility, and renders nothing before a state',async()=>{
    await checkout(null,'/work',[['focus',async({dispatch})=>dispatch(()=>window.dispatchEvent(new Event('focus')))],
      ['hidden',async({dispatch})=>{Object.defineProperty(document,'visibilityState',{configurable:true,value:'hidden'});dispatch(()=>document.dispatchEvent(new Event('visibilitychange')));}],
      ['visible',async({dispatch})=>{Object.defineProperty(document,'visibilityState',{configurable:true,value:'visible'});dispatch(()=>document.dispatchEvent(new Event('visibilitychange')));}]]);
  });
  it('CheckoutRow warns of a failed inspection, names the branch and kind, shows the path, and opens the directory menu',async()=>{
    await checkout(()=>cf.ready({checkout:{state:'failed',message:'git status failed'}}),'/work');
    await checkout(()=>cf.ready({checkout:{state:'none'}}),'/work');
    vi.useFakeTimers();
    const named=await checkout(()=>cf.ready(),'/work',[['hover',hover('[data-forge-checkout] [data-row-part=content] > span')],['wait',async({dispatch})=>dispatch(()=>vi.advanceTimersByTime(500))],
      ['context menu',async({query,dispatch})=>dispatch(()=>query('[data-forge-checkout]').dispatchEvent(new MouseEvent('contextmenu',{bubbles:true,cancelable:true,clientX:5,clientY:6})))]]);
    const text=JSON.stringify(named);
    expect(text).toContain('Project directory: ~/repo');
    expect(text).toContain('"menu"');
    expect(text).toContain(en['checkout.projectActions']);
  });
  it('CheckoutRow names a detached HEAD, a created worktree, and a removed one with its restore',async()=>{
    await checkout(()=>cf.ready({},{branch:null,commit:'abc1234def',worktree:true}),'/work');
    await checkout(()=>cf.ready({directory:'/work/repo-dsh',worktree:cf.worktree({created:cf.created()})},{path:'/work/repo-dsh'}),'/work');
    await checkout(()=>cf.ready({directory:'/work/repo-dsh',worktree:cf.worktree({created:cf.created(),missing:{branchExists:true}})},{path:'/work/repo-dsh'}),'/work',[
      ['restore',clickText('button',en['checkout.restore'])],
      ['restoring',publish(cf.ready({directory:'/work/repo-dsh',worktree:cf.worktree({created:cf.created(),missing:{branchExists:true},restoration:{phase:'prepare'}})},{path:'/work/repo-dsh'}))]]);
  });
  it('ConnectionRow shows only while the stream is closed, and retries',async()=>{
    await compare('ConnectionRow','EnvironmentRows.tsx',(f,log,React)=>{stores.panel=createSnapshotStore({state:null,disconnected:true});
      return {sessionId:SESSION,usePanel:observe(stores.panel,f,React),reconnect:()=>log.push('reconnect'),t};},
      [['retry',clickText('button',en['retry'])],['open',async({dispatch})=>dispatch(()=>stores.panel.set({state:null,disconnected:false}))]]);
  });
  const local=(state,steps=[])=>compare('LocalChangesRow','EnvironmentRows.tsx',(f,log,React)=>{
    stores.panel=createSnapshotStore({state:typeof state==='function'?state():state,disconnected:false});
    return {sessionId:SESSION,usePanel:observe(stores.panel,f,React),dismissOverlay:()=>log.push('dismiss'),viewLocalChanges:()=>log.push('view'),createChangeRequest:()=>log.push('create'),t};
  },steps);
  it('LocalChangesRow sums the changes, opens them, and asks for a change request',async()=>{
    await local(null);
    await local(()=>cf.ready({local:null}),[['view',click('[data-forge-local] > button')]]);
    const files=[{path:'a.ts',additions:3,deletions:1},{path:'b.ts',additions:2,deletions:0}];
    const summed=await local(()=>cf.ready({local:{files,base:'main'}}),[['menu',click('button[aria-haspopup=menu]')],['create',clickText('[role=menuitem]',en['changes.local.create'])],
      ['menu again',click('button[aria-haspopup=menu]')],['view',clickText('[role=menuitem]',en['change.viewChanges'])]]);
    expect(JSON.stringify(summed)).toContain('+5');
    expect(JSON.stringify(summed)).toContain('"create"');
    await local(()=>cf.ready({local:{files:[],base:'main'}}),[]);
  });
});

describe('ChangeRequestOverview rows',()=>{
  let cf;
  beforeEach(async()=>{cf=await originals[O+'tests/client-fixtures.client.ts']();});
  const row=(name,props,steps=[])=>compare(name,'ChangeRequestOverview.tsx',(f,log)=>props(log,f),steps);
  const openRow=selector=>async c=>{await click(selector)(c);await wait()(c);};
  it('ChecksRow groups checks, reruns failed ones, shows quiet ones, opens links, and completes a truncated list',async()=>{
    const checks=[cf.check('lint',{state:'failure',rerun:'r1'}),cf.check('test',{state:'pending',startedAt:null}),cf.check('build',{state:'cancelled'}),
      cf.check('docs',{state:'success',url:null}),cf.check('skip',{state:'skipped'})];
    const snap=cf.snapshot(7,{checks,checksRollup:'failure',canRerunChecks:true});
    const base=(log)=>({entry:{url:snap.url},snapshot:snap,openLink:u=>log.push(['link',u]),readChecks:undefined,rerunChecks:async(e,r)=>{log.push(['rerun',r]);},t});
    const grouped=await row('ChecksRow',base,[['open',openRow('[data-forge-checks]')],['quiet',clickText('[role=menuitem]',t('checks.showQuiet',{count:2}))],
      ['rerun',async c=>{await clickText('[role=menuitem]',en['checks.rerunFailed'])(c);await wait()(c);}]]);
    expect(JSON.stringify(grouped)).toContain('"docs"');
    expect(JSON.stringify(grouped.at(-1).log)).toContain('rerun');
    await row('ChecksRow',log=>({...base(log),snapshot:cf.snapshot(7)}));
    let attempts=0;
    const truncated=cf.snapshot(7,{checks:[checks[0]],checksTruncated:true});
    await row('ChecksRow',log=>({...base(log),snapshot:truncated,readChecks:async()=>{attempts++;if(attempts%2===1) throw Error('rate limited');return {...truncated,checksTruncated:false,checks};}}),
      [['open',openRow('[data-forge-checks]')],['retry',async c=>{await clickText('[role=status] button',en['change.checks.retry'])(c);await wait()(c);}]]);
    // A poll that replaces the snapshot with the same URL, head and truncation keeps the finished read; a moved head reads again.
    const polled=await row('ChecksRow',log=>({...base(log),snapshot:truncated,readChecks:async(url,head)=>{log.push(['read',head]);return {...truncated,checksTruncated:false,checks};}}),
      [['open',openRow('[data-forge-checks]')],['same head',async c=>{c.update({snapshot:{...truncated}});await wait()(c);}],
        ['moved',async c=>{c.update({snapshot:{...truncated,headSha:'c'.repeat(40)}});await wait()(c);}]]);
    expect(polled[2].log.filter(entry=>entry[0]==='read')).toHaveLength(1);
    expect(polled[3].log.filter(entry=>entry[0]==='read')).toHaveLength(2);
  });
  it('ReviewRow lists reviewers, asks again, searches candidates, and stays a plain row without reviewers',async()=>{
    const reviewers=[
      {kind:'user',login:'ann',avatarUrl:null,verdict:'approved',reviewedSha:'b'.repeat(40),requested:false,codeOwner:true},
      {kind:'team',login:'core',avatarUrl:null,verdict:null,reviewedSha:null,requested:true,codeOwner:false},
      {kind:'bot',login:'ci-bot',avatarUrl:'https://avatars.example/b',verdict:'commented',reviewedSha:'a'.repeat(40),requested:false,codeOwner:false},
      {kind:'user',login:'-zed',avatarUrl:null,verdict:'changes-requested',reviewedSha:'a'.repeat(40),requested:false,codeOwner:false}];
    const snap=cf.snapshot(7,{reviewers,canRequestReviews:true,reviewersTruncated:true});
    const candidates=[{login:'bea',name:'Bea',avatarUrl:null,suggested:true},{login:'cy',name:'cy',avatarUrl:null,suggested:false}];
    const base=log=>({entry:{url:snap.url},snapshot:snap,value:'Approved',tone:'success',openLink:u=>log.push(['link',u]),coarsePointer:true,t,
      requestReviews:async(e,r)=>{log.push(['request',r]);},reviewerCandidates:async(u,q)=>{log.push(['candidates',q]);return candidates.filter(c=>c.login.includes(q));}});
    const asked=await row('ReviewRow',base,[['open',openRow('[data-forge-review]')],['again',async c=>{await clickText('[role=menuitem]',t('reviewers.rerequestAria',{login:'ann'}))(c);await wait()(c);}],
      ['reopen',openRow('[data-forge-review]')],['search',async c=>{await clickText('[role=menuitem]',en['reviewers.requestMore'])(c);await wait()(c);}],
      ['type',async c=>{await type('input[aria-label="'+en['reviewers.search']+'"]','c')(c);await wait(200)(c);}],['enter',async c=>{await key('input[aria-label="'+en['reviewers.search']+'"]','Enter')(c);await wait()(c);}]]);
    expect(JSON.stringify(asked.at(-1).log)).toContain('"cy"');
    expect(JSON.stringify(asked)).toContain('"bea"');
    await row('ReviewRow',base,[['open',openRow('[data-forge-review]')],['truncated',clickText('[role=menuitem]',en['reviewers.truncated'])]]);
    await row('ReviewRow',log=>({...base(log),snapshot:cf.snapshot(7)}));
    await row('ReviewRow',log=>({...base(log),snapshot:cf.snapshot(7,{canRequestReviews:true}),reviewerCandidates:async()=>{throw Error('x');}}),[['open',openRow('[data-forge-review]')],
      ['search',async c=>{await clickText('[role=menuitem]',en['reviewers.requestMore'])(c);await wait()(c);}]]);
  });
  it('MergeRow shows the merge state, offers the branch update, and refuses a moved head',async()=>{
    const snap=cf.snapshot(7,{branchUpdates:['merge','rebase']});
    let snapshotNow=snap;
    const base=log=>({entry:{url:snap.url},snapshot:snapshotNow,icon:'·',value:'No conflicts',tone:undefined,updateBranch:async(e,r)=>{log.push(['update',r]);},t});
    const merged=await row('MergeRow',base,[['open',openRow('[data-forge-update-branch]')],['rebase',clickText('[role=menuitem]',en['branch.method.rebase']+t('branch.note.rebase',{base:'main'}))],
      ['confirm',async c=>{await clickText('[role=menuitem]',en['branch.confirm'])(c);await wait()(c);}],
      ['reopen',openRow('[data-forge-update-branch]')],['head moves',async({update})=>update({snapshot:{...snap,headSha:'c'.repeat(40)}})]]);
    expect(JSON.stringify(merged.at(-1).log)).toContain('rebase');
    expect(JSON.stringify(merged.at(-1))).toContain(en['branch.changed']);
    await row('MergeRow',log=>({...base(log),snapshot:cf.snapshot(7)}));
    await row('MergeRow',log=>({...base(log),updateBranch:undefined}));
  });
  it('IssuesRow links the closing issues with tooltips, or renders nothing',async()=>{
    const issue=(n,over={})=>({number:n,title:'Issue '+n,url:'https://github.com/octo/demo/issues/'+n,state:'open',repository:{owner:'octo',name:'demo'},...over});
    const snap=cf.snapshot(7,{closingIssues:[issue(1),issue(2,{repository:{owner:'Other',name:'lib'},state:'closed'})],closingIssuesTruncated:true});
    await row('IssuesRow',log=>({snapshot:snap,openLink:u=>log.push(['link',u]),t}),[['open',clickText('a','#1')]]);
    await row('IssuesRow',log=>({snapshot:cf.snapshot(7),openLink:u=>log.push(['link',u]),t}));
  });
  it('ThreadGlyph and RowParts',async()=>{
    await compare('ThreadGlyph','ChangeRequestOverview.tsx',()=>({size:16}),[]);
  });
});

describe('ChangeRequestCard',()=>{
  const NOW=Date.parse('2026-10-09T12:00:00Z');
  let cf;
  beforeEach(async()=>{cf=await originals[O+'tests/client-fixtures.client.ts']();});
  const card=(entry,{expanded=false,actions={},steps=[]}={})=>compare('ChangeRequestCard','ChangeRequestCard.tsx',(f,log)=>({locale:'en',entry:typeof entry==='function'?entry():entry,expanded,
    onToggle:()=>log.push('toggle'),now:NOW,coarsePointer:true,t,
    actions:{openLink:u=>log.push(['link',u]),copyLink:u=>log.push(['copy',u]),retry:()=>log.push('retry'),remove:e=>log.push(['remove',e.url]),
      viewChanges:e=>log.push(['changes',e.url]),markReady:async e=>{log.push(['ready',e.url]);},merge:async(e,r)=>{log.push(['merge',r]);},
      autoMerge:async(e,r)=>{log.push(['auto',r]);},updateBranch:async(e,r)=>{log.push(['update',r]);},...actions}}),steps);
  const menu='button[aria-haspopup=menu][aria-label^="Actions for"]';
  it('shows the line of open, draft, merged, closed, unpolled, failed, and unserved change requests',async()=>{
    await card(()=>cf.entry(7,cf.snapshot(7,{checksRollup:'failure',checks:[cf.check('lint',{state:'failure'})]})));
    await card(()=>cf.entry(8,cf.snapshot(8,{draft:true,checksRollup:'pending',checks:[cf.check('t',{state:'pending'})]})));
    await card(()=>cf.entry(9,cf.snapshot(9,{state:'merged',closedAt:'2026-10-09T10:00:00Z'})),{expanded:true});
    await card(()=>cf.entry(10,cf.snapshot(10,{state:'closed',closedAt:null})),{expanded:true});
    await card(()=>cf.entry(11,null));
    await card(()=>cf.entry(12,{code:'rate-limited',message:'slow down'},{kept:cf.snapshot(12)}),{steps:[['retry',clickText('button',en['retry'])]]});
    await card(()=>cf.unserved('https://example.test/x'),{steps:[['open',clickText('.notice button, button',t('change.view'))]]});
  });
  it('opens changes from its line, the page with a modifier or middle button, toggles, and runs its menu',async()=>{
    const ran=await card(()=>cf.entry(7,cf.snapshot(7,{draft:true})),{steps:[['line',click('[data-row-part=body]')],
      ['meta',async({query,dispatch})=>dispatch(()=>query('[data-row-part=body]').dispatchEvent(new MouseEvent('click',{bubbles:true,metaKey:true})))],
      ['middle',async({query,dispatch})=>dispatch(()=>query('[data-row-part=body]').dispatchEvent(new MouseEvent('auxclick',{bubbles:true,button:1})))],
      ['toggle',click('button[aria-expanded][aria-label^="Show details"], button[aria-label*="#7"][aria-expanded]:not([aria-haspopup])')],
      ['menu',click(menu)],['ready',async c=>{await clickText('[role=menuitem]',en['change.markReady'])(c);await wait()(c);}],
      ['menu again',click(menu)],['copy',clickText('[role=menuitem]',en['change.copy'])],['menu 3',click(menu)],['remove',clickText('[role=menuitem]',en['change.remove'])]]});
    const ranLog=JSON.stringify(ran.at(-1).log);
    for(const word of ['changes','link','toggle','ready','copy','remove']) expect(ranLog).toContain('"'+word);
    await card(()=>cf.entry(7,cf.snapshot(7)),{actions:{remove:undefined,viewChanges:undefined,markReady:undefined},steps:[['menu',click(menu)]]});
  });
  it('shows the expanded rows and merges with the chosen method, refusing a moved head',async()=>{
    const snap=cf.snapshot(7,{mergeReady:true,unresolvedThreads:2,reviewDecision:'approved',checks:[cf.check('lint')],closingIssues:[]});
    const merged=await card(()=>cf.entry(7,snap),{expanded:true,steps:[['changes row',click('button[aria-describedby]')],
      ['merge menu',click('button[aria-haspopup=menu].mergeAction, [class*=mergeAction][aria-haspopup=menu]')],
      ['rebase',clickText('[role=menuitem]',t('change.mergeMethod.rebase')+t('change.mergeNote.rebase',{base:'main'}))],
      ['confirm',async c=>{await clickText('[role=menuitem]',en['change.mergeConfirm'])(c);await wait()(c);}]]});
    expect(JSON.stringify(merged.at(-1).log)).toContain('"method":"rebase"');
    expect(JSON.stringify(merged[0])).toContain('data-forge-threads');
    // New commits while the merge menu is open: the confirmation turns into the refusal and is disabled, and no merge runs.
    const moved=await card(()=>cf.entry(7,snap),{expanded:true,steps:[
      ['merge menu',click('button[aria-haspopup=menu].mergeAction, [class*=mergeAction][aria-haspopup=menu]')],
      ['rebase',clickText('[role=menuitem]',t('change.mergeMethod.rebase')+t('change.mergeNote.rebase',{base:'main'}))],
      ['head moves',async({update})=>update({entry:cf.entry(7,{...snap,headSha:'c'.repeat(40)})})],
      ['refused',async c=>{await clickText('[role=menuitem]',en['change.mergeChanged'])(c);await wait()(c);}]]});
    expect(JSON.stringify(moved[2])).not.toContain(en['change.mergeChanged']);
    expect(JSON.stringify(moved[3])).toContain(en['change.mergeChanged']);
    expect(JSON.stringify(moved.at(-1).log)).not.toContain('merge');
    await card(()=>cf.entry(7,cf.snapshot(7,{autoMerge:{enabled:false,canEnable:true,canDisable:false,method:null,enabledBy:null}})),{expanded:true,
      steps:[['auto menu',click('[class*=autoMergeAction][aria-haspopup=menu]')],['confirm',async c=>{await clickText('[role=menuitem]',en['change.autoMergeConfirm'])(c);await wait()(c);}]]});
    await card(()=>cf.entry(7,cf.snapshot(7,{autoMerge:{enabled:true,canEnable:false,canDisable:true,method:'squash',enabledBy:'octo'}})),{expanded:true,
      steps:[['on menu',click('[data-forge-auto-merge=on]')],['cancel',async c=>{await clickText('[role=menuitem]',en['change.autoMergeCancel'])(c);await wait()(c);}]]});
  });
});

describe('ChangeRequestsSection',()=>{
  let cf,storeModule;
  beforeEach(async()=>{cf=await originals[O+'tests/client-fixtures.client.ts']();storeModule=await originals[O+'src/client/change-requests-store.ts']();});
  const kit=childSlots('forgePanel',{'forge.change-request.card.actions':{kind:'list',entries:['pin']}},['conversation.session.panel.details','conversation.session.panel.fold']);
  const section=(state,steps=[])=>{let panel,store;return compare('ChangeRequestsSection','ChangeRequestsSection.tsx',(f,log,React)=>{
    panel=createSnapshotStore({state:typeof state==='function'?state():state,disconnected:false});
    store=storeModule.createChangeRequestsSectionStore().create();
    const lang=createSnapshotStore('en');
    const noop=name=>async(...a)=>{log.push([name,a.length]);};
    return {usePanel:observe(panel,f,React),useLocale:observe(lang,f,React),useMediaQuery:()=>false,useStore:observe(store,f,React),actions:store.actions,
      dismissOverlay:()=>log.push('dismiss'),refresh:noop('refresh'),remove:e=>log.push(['remove',e.url]),markReady:noop('ready'),merge:noop('merge'),
      autoMerge:noop('auto'),readChecks:noop('read'),rerunChecks:noop('rerun'),requestReviews:noop('request'),reviewerCandidates:async()=>[],updateBranch:noop('update'),
      openLink:u=>log.push(['link',u]),copyText:x=>log.push(['copy',x]),viewChanges:e=>log.push(['changes',e.url]),
      // React asks for the card's slot on every render, Svelte when the owner changes; the owner keys are compared once.
      renderSlot:kit.renderSlot(f,React,owners[f]=[]),renderFactorySlot:kit.renderFactorySlot(f,React),t};
  },steps.map(([l,s])=>[l,c=>s(c,{panel,store})]),{svelte:{context:kit.context}}).then(records=>{expect(owners.svelte[0]).toEqual(owners.react[0]);return records;});};
  const owners={};
  it('renders nothing without bindings or sign-in, and shows the sign-in row with a command or a reason',async()=>{
    await section(null);
    await section(()=>cf.ready());
    await section(()=>cf.ready({readiness:{state:'unauthenticated',message:null,signIn:{command:'gh auth login'}}}),[['copy',clickText('button',en['signin.copyShort'])]]);
    await section(()=>cf.ready({readiness:{state:'unavailable',message:'host down',signIn:null}}));
  });
  it('expands a single card, toggles cards, folds past three, and views changes closing the overlay',async()=>{
    await section(()=>cf.ready({changeRequests:[cf.entry(7,cf.snapshot(7))]}),[['collapse',click('[data-forge-change] button[aria-expanded=true]:not([aria-haspopup])')],
      ['line',click('[data-forge-change] [data-row-part=body]')]]);
    const many=()=>cf.ready({changeRequests:[1,2,3,4,5].map(n=>cf.entry(n,cf.snapshot(n)))});
    const folded=await section(many,[['expand',click('[data-forge-change] button[aria-expanded=false]:not([aria-haspopup])')]]);
    expect(JSON.stringify(folded)).toContain('conversation.session.panel.fold');
  });
  it('ChangeRequestsActions counts the bound change requests',async()=>{
    await compare('ChangeRequestsActions','ChangeRequestsSection.tsx',(f,l,React)=>({usePanel:observe(createSnapshotStore({state:cf.ready({changeRequests:[cf.entry(7,cf.snapshot(7))]}),disconnected:false}),f,React),t}),[]);
    await compare('ChangeRequestsActions','ChangeRequestsSection.tsx',(f,l,React)=>({usePanel:observe(createSnapshotStore({state:null,disconnected:false}),f,React),t}),[]);
  });
});
