// Parity of the client-ui-forge review page Svelte ports (review-page/*) against the original React components:
// identical props, normalized DOM compared after render and after replaying interactions of the original package's tests.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-forge-review.test.js
import {afterEach,beforeEach,describe,expect,it,vi} from 'vitest';
import * as detailTabs from './ReviewDetailTabs.svelte';
import {RemoteError} from '../../../app/src/gateway/protocol/index.js';
import {both,childSlots,createSnapshotStore,mark,observe,translator} from './parity.js';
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
/** Press a trigger and let the read it starts settle, as the original tests do with fireEvent + settle(). */
const openAndList=selector=>async c=>{await click(selector)(c);await wait()(c);};
const ok=value=>({ok:true,value});
const failed={ok:false,error:{code:'gateway/bad-request',message:'failed'}};


let cf,rf;
beforeEach(async()=>{cf=await originals[O+'tests/client-fixtures.client.ts']();rf=await originals[O+'tests/review-fixtures.client.ts']();});
const page=(name,file)=>(props,steps=[],options={})=>compare('review-page/'+name,'review-page/'+file,props,steps,options);

describe('ReviewNav',()=>{
  it('draws the glyph at the asked size',async()=>{
    await page('ReviewNavIcon','ReviewNav.tsx')(()=>({size:18}));
  });
  it('counts reviews asked of the user, capping at 99+, and renders nothing before a count or at zero',async()=>{
    let count;
    const records=await page('ReviewNavCount','ReviewNav.tsx')((f,log,React)=>{count=createSnapshotStore({state:null});return {useCount:observe(count,f,React),wide:false,t};},[
      ['three',async({dispatch})=>dispatch(()=>count.set({state:3}))],['wide',async({update})=>update({wide:true})],
      ['many',async({dispatch})=>dispatch(()=>count.set({state:120}))],['zero',async({dispatch})=>dispatch(()=>count.set({state:0}))]]);
    expect(records[0].root).toEqual([]);
    expect(JSON.stringify(records[3])).toContain('99+');
  });
});

describe('ReviewSkeleton',()=>{
  for(const name of ['HeaderSkeleton','DescriptionSkeleton','ActivitySkeleton','StatusSkeleton'])
    it(name,async()=>{await compare('review-page/'+name,'review-page/ReviewSkeleton.tsx',()=>({}),[]);});
});

describe('ReviewLabels',()=>{
  const labels=[{name:'bug',color:'d73a4a'},{name:'docs',color:'ffffff'},{name:'odd',color:'zz'},{name:'plain',color:null}];
  afterEach(()=>{vi.restoreAllMocks();vi.unstubAllGlobals();});
  it('shows every label that fits, folds the rest into a chip with every name, and measures again on resize',async()=>{
    const widths={line:1000};
    let observers=[];
    vi.spyOn(HTMLElement.prototype,'offsetWidth','get').mockImplementation(function(){return this.hasAttribute('data-forge-label')?50:this.hasAttribute('data-forge-label-more')?30:0;});
    vi.spyOn(HTMLElement.prototype,'clientWidth','get').mockImplementation(function(){return this.getAttribute('role')==='group'?widths.line:0;});
    // Each observer records what it observes; a resize of the labels line reaches only observers of that line.
    vi.stubGlobal('ResizeObserver',class{constructor(c){this.callback=c;this.targets=new Set();observers.push(this);}observe(e){this.targets.add(e);}unobserve(e){this.targets.delete(e);}disconnect(){this.targets.clear();}});
    const resizeLine=()=>{for(const o of observers) if([...o.targets].some(e=>e.getAttribute?.('role')==='group')) o.callback([]);};
    const records=await page('ReviewLabels','ReviewLabels.tsx')(()=>{observers=[];widths.line=1000;return {labels,truncated:false,t};},[
      ['narrow',async({dispatch})=>{widths.line=120;dispatch(resizeLine);}],
      ['chip',async({query,dispatch})=>dispatch(()=>query('[data-forge-label-more]').click())],
      ['wide',async({dispatch})=>{widths.line=1000;dispatch(resizeLine);}],
      ['truncated',async({update})=>update({truncated:true})],['other labels',async({update})=>update({labels:labels.slice(0,1)})],
      ['none',async({update})=>update({labels:[]})]]);
    expect(JSON.stringify(records[1])).toContain('data-hidden');
    expect(records.at(-1).root).toEqual([]);
  });
});

describe('ReviewStatus',()=>{
  const NOW=Date.parse('2026-10-09T02:00:00Z');
  const reviewer=(login,over={})=>({kind:'user',login,avatarUrl:null,requested:false,codeOwner:false,verdict:null,reviewedSha:null,...over});
  const status=(make,actions={},steps=[],coarse=false)=>page('ReviewStatus','ReviewStatus.tsx')((f,log)=>{
    const value=make();
    return {frame:rf.reviewed(7,value),snapshot:value,name:'#7',now:NOW,locale:'en',coarsePointer:coarse,t,
      actions:{openLink:u=>log.push(['link',u]),copyLink:u=>log.push(['copy',u]),retry:()=>log.push('retry'),...(typeof actions==='function'?actions(log):actions)}};
  },steps);
  const rerender=(make)=>async({update})=>{const value=make();update({frame:rf.reviewed(7,value),snapshot:value});};
  it('shows the blocks of an open change request, tints a conflict, and a finished one with its reviewers',async()=>{
    await status(()=>cf.snapshot(7,{closingIssues:[{repository:cf.snapshot(7).ref.repository,number:3,title:'Bug',url:'https://github.com/octo/demo/issues/3',state:'open'}]}));
    await status(()=>cf.snapshot(7,{mergeability:'conflicting'}));
    await status(()=>cf.snapshot(7,{state:'merged',closedAt:'2026-10-09T01:00:00Z',reviewers:[reviewer('ann',{verdict:'approved'})]}));
    await status(()=>cf.snapshot(7,{state:'closed',closedAt:null}));
  });
  it('lists checks needing attention, opens a page, lists all by group, folds after five, and says when there are none',async()=>{
    const checks=[cf.check('lint',{state:'failure',url:'https://ci.example/lint'}),cf.check('test',{state:'pending',startedAt:null}),cf.check('docs',{state:'success',url:null}),
      cf.check('a',{state:'failure'}),cf.check('b',{state:'cancelled'}),cf.check('c',{state:'failure'}),cf.check('d',{state:'failure'}),cf.check('skip',{state:'skipped'})];
    const records=await status(()=>cf.snapshot(7,{checks,checksRollup:'failure'}),{},[
      ['open',async({query,dispatch})=>dispatch(()=>query('[data-forge-check-item]').click())],
      ['all',async({query,dispatch})=>dispatch(()=>query('[data-forge-review-fold]').closest('button').click())],
      ['fold',async({query,dispatch})=>dispatch(()=>query('[data-forge-review-fold]').closest('button').click())],
      // A new head with the fold open starts the checks afresh, folded.
      ['all again',async({query,dispatch})=>dispatch(()=>query('[data-forge-review-fold]').closest('button').click())],
      ['new head',rerender(()=>cf.snapshot(7,{checks,checksRollup:'failure',headSha:'c'.repeat(40)}))]]);
    expect(JSON.stringify(records[2])).toContain('data-forge-check-group');
    expect(records.at(-1).log).toContainEqual(['link','https://ci.example/lint']);
    expect(JSON.stringify(records.at(-1).root)).not.toEqual(JSON.stringify(records.at(-2).root));
    await status(()=>cf.snapshot(7,{checks:[],checksRollup:'none'}));
    await status(()=>cf.snapshot(7,{checks:[cf.check('ok')],checksRollup:'success'}));
  });
  it('reruns failed checks one at a time, starts afresh for a new head, and completes a list read in part',async()=>{
    let release;
    const snap=()=>cf.snapshot(7,{checks:[cf.check('lint',{state:'failure',rerun:'r1'})],checksRollup:'failure',canRerunChecks:true});
    await status(snap,log=>({rerunChecks:(e,r)=>{log.push(['rerun',r]);return new Promise(resolve=>{release=resolve;});}}),[
      ['rerun',click('[data-forge-review-rerun]')],['again',click('[data-forge-review-rerun]')],
      ['done',async c=>{c.dispatch(()=>release());await wait()(c);}],['new head',rerender(()=>({...snap(),headSha:'c'.repeat(40)}))],
      // A head that moves while a rerun runs starts afresh: the new head's checks can be rerun at once.
      ['rerun 2',click('[data-forge-review-rerun]')],['moved',rerender(()=>({...snap(),headSha:'d'.repeat(40)}))],['rerun 3',click('[data-forge-review-rerun]')],
      ['done 2',async c=>{c.dispatch(()=>release());await wait()(c);}]]);
    const truncated=()=>cf.snapshot(7,{checks:[cf.check('lint',{state:'failure'})],checksTruncated:true});
    await status(truncated,log=>{let attempts=0;return {readChecks:async()=>{attempts++;log.push(['read',attempts]);await sleep(0);if(attempts%2===1) throw Error('rate limited');return {...truncated(),checksTruncated:false,checks:[cf.check('lint',{state:'failure'}),cf.check('ok')]};}};},[
      ['read',wait()],['retry',async c=>{await clickText('[role=status] button',en['change.checks.retry'])(c);await wait()(c);}]]);
  });
  it('shows each reviewer, folds after five, opens the host for a list read in part, and shows only the outcome without reviewers',async()=>{
    const many=['a','b','c','d','e','f'].map(l=>reviewer(l,{verdict:'commented',reviewedSha:'b'.repeat(40)}));
    await status(()=>cf.snapshot(7,{reviewers:many,reviewersTruncated:true,reviewDecision:'review-required'}),{},[
      ['all',async({queryAll,dispatch})=>dispatch(()=>queryAll('[data-forge-review-reviewers] [data-forge-review-fold]')[0].closest('button').click())],
      ['host',clickText('[data-forge-review-reviewers] button',en['reviewers.truncated'])]]);
    await status(()=>cf.snapshot(7,{reviewers:[]}));
  });
  it('asks a reviewer again or searches for someone else, one request at a time, and searches at once without anyone to ask again',async()=>{
    let release;
    const asked=[reviewer('ann',{verdict:'changes-requested',reviewedSha:'b'.repeat(40)})];
    const acts=log=>({requestReviews:(e,r)=>{log.push(['ask',r]);return new Promise(resolve=>{release=resolve;});},
      reviewerCandidates:async(u,q,s)=>{log.push(['candidates',q]);return [{login:'bea',name:'Bea',avatarUrl:null,suggested:true}];}});
    await status(()=>cf.snapshot(7,{reviewers:asked,canRequestReviews:true}),acts,[
      ['menu',click('[data-forge-review-request]')],['ask again',async c=>{c.dispatch(()=>c.queryAll('[role=menuitem]')[0].click());await wait()(c);}],
      ['busy',click('[data-forge-review-request]')],['done',async c=>{c.dispatch(()=>release());await wait()(c);}],
      ['menu 2',click('[data-forge-review-request]')],['search',async c=>{c.dispatch(()=>c.queryAll('[role=menuitem]').at(-1).click());await wait(200)(c);}]]);
    await status(()=>cf.snapshot(7,{reviewers:[],canRequestReviews:true}),acts,[['menu',async c=>{await click('[data-forge-review-request]')(c);await wait(200)(c);}]],true);
  });
});

describe('ReviewActivity',()=>{
  const NOW=Date.parse('2026-10-09T02:00:00Z');
  const MARKDOWN={code:{copyLabel:'Copy',copiedLabel:'Copied',toolbarLabels:{codeLabel:'Code',wrapLabel:'Wrap',unwrapLabel:'Unwrap'}},footnotes:'Footnotes'};
  const mona={login:'mona',avatarUrl:null,bot:false};
  const robot={login:'ci-bot',avatarUrl:null,bot:true};
  const at=(minutes=0)=>new Date(NOW-3_600_000+minutes*60_000).toISOString();
  const commit=(sha,title,minutes=0)=>({kind:'commit',at:at(minutes),actor:mona,sha:sha.repeat(40),title});
  const activity=(items,over={})=>({items,truncated:false,viewerCanComment:false,...over});
  const failedWith=(code,message)=>({ok:false,error:{code,message}});
  const URL7='https://github.com/octo/demo/pull/7';
  const view=(reads,extra={},steps=[])=>page('ReviewActivity','ReviewActivity.tsx')((f,log)=>{
    const queue=[...reads];
    const comments=[...(extra.comments ?? [])];
    return {url:URL7,revision:'r1',forge:'GitHub',now:NOW,markdown:MARKDOWN,t,
      read:async(u,signal)=>{log.push(['read',u]);const next=queue.length>1?queue.shift():queue[0];return typeof next==='function'?next():next;},
      comment:async(u,body)=>{log.push(['comment',body]);const next=comments.length>1?comments.shift():comments[0];return next===undefined?ok(undefined):next();},
      onOpenChanges:()=>log.push('changes'),onOpenCommit:s=>log.push(['commit',s]),openLink:u=>log.push(['link',u]),...extra.props};
  },[['read',wait()],...steps]);
  it('shows nothing without a provider, waits for the first read, and says when there is none',async()=>{
    await view([ok(null)]);
    // The first read answers only when the test says so: the loading state is recorded before it.
    let answer;
    const records=await view([()=>new Promise(resolve=>{answer=resolve;})],{},[
      ['answer',async c=>{c.dispatch(()=>answer(ok(activity([]))));await wait()(c);}]]);
    expect(JSON.stringify(records[1].root)).toContain('data-forge-review-skeleton');
    expect(JSON.stringify(records.at(-1).root)).not.toContain('data-forge-review-skeleton');
  });
  it('shows one commit and a run that unfolds, and opens a commit from its line',async()=>{
    await view([ok(activity([commit('a','Fix the parser'),{kind:'reopened',at:at(1),actor:mona},commit('b','Add a test',2),commit('c','Rename it',3)]))],{},[
      ['one',async({queryAll,dispatch})=>dispatch(()=>queryAll('[data-forge-review-line]')[0].click())],
      ['unfold',async({queryAll,dispatch})=>dispatch(()=>queryAll('[data-forge-review-line]')[2].click())],
      ['nested',async({queryAll,dispatch})=>dispatch(()=>queryAll('[data-forge-review-line]')[4].click())],
      ['fold',async({queryAll,dispatch})=>dispatch(()=>queryAll('[data-forge-review-line]')[2].click())]]);
  });
  it('shows review decisions, opens the changes tab from inline comments, and cards a review text',async()=>{
    const review=(verdict,comments,body='')=>({kind:'review',at:at(),actor:mona,verdict,body,comments,url:null});
    await view([ok(activity([review('approved',0),review('changes-requested',2),review('commented',0,'Please rename `x`'),review('dismissed',0,'  \n'),{...review('commented',1),actor:null}]))],{},[
      ['inline',async({queryAll,dispatch})=>dispatch(()=>queryAll('button[data-forge-review-line]')[0].click())]]);
  });
  it('cards comments, cutting a long one short until expanded',async()=>{
    const long=Array.from({length:14},(_v,i)=>`Line ${i+1}`).join('\n\n');
    await view([ok(activity([{kind:'comment',at:at(),actor:robot,body:'Coverage is **92%**',url:null},{kind:'comment',at:at(1),actor:null,body:long,url:null}]))],{},[
      ['expand',clickText('button',en['thread.expand'])],['collapse',clickText('button',en['thread.collapse'])]]);
  });
  it('words every change of state after its account',async()=>{
    const event=kind=>({kind,at:at(),actor:mona});
    await view([ok(activity([event('ready-for-review'),event('converted-to-draft'),event('force-pushed'),event('auto-merge-enabled'),event('auto-merge-disabled'),
      event('closed'),event('reopened'),event('merged'),{kind:'review-requested',at:at(),actor:mona,reviewer:'octo/core'},{kind:'review-requested',at:at(),actor:mona,reviewer:null},
      {kind:'renamed',at:at(),actor:mona,from:'Old',to:'New'},{kind:'other',at:at(),actor:mona,text:'changed the description'},{kind:'merged',at:'not a time',actor:null}]))]);
  });
  it('says earlier activity is not listed, reports a failed read, retries, keeps earlier rows, and reads again for a new revision',async()=>{
    await view([ok(activity([commit('a','One')],{truncated:true}))],{},[['open',async({queryAll,dispatch})=>dispatch(()=>queryAll('p button')[0].click())]]);
    await view([failedWith('forgePanel/activity-failed','down'),ok(activity([commit('a','One')])),failedWith('forgePanel/activity-failed','again')],{},[
      ['retry',async c=>{await clickText('button',en['retry'])(c);await wait()(c);}],
      ['revision',async c=>{c.update({revision:'r2'});await wait()(c);}]]);
  });
  it('adds a comment by button and by Command or Control with Enter, keeping the text of one the host did not save',async()=>{
    const field='textarea';
    const typeArea=value=>async({query,dispatch})=>{dispatch(()=>{const node=query(field);Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype,'value').set.call(node,value);node.dispatchEvent(new Event('input',{bubbles:true}));});};
    await view([ok(activity([],{viewerCanComment:true}))],{comments:[()=>failedWith('forgePanel/action-unknown','gone'),()=>failedWith('forgePanel/action-failed','denied'),()=>ok(undefined)]},[
      ['blank enter',key(field,{key:'Enter',metaKey:true})],['type',typeArea('Looks good')],['plain enter',key(field,{key:'Enter'})],
      ['composing',key(field,{key:'Enter',ctrlKey:true,isComposing:true})],
      ['unknown',async c=>{await clickText('button',en['reviewPage.activity.comment'])(c);await wait()(c);}],
      ['failed',async c=>{await key(field,{key:'Enter',ctrlKey:true})(c);await wait()(c);}],
      ['posted',async c=>{await key(field,{key:'Enter',metaKey:true})(c);await wait()(c);}]]);
    // The outcome names the provider the comment was sent to, though the provider changed while it was sent.
    let settle;
    const sent=await view([ok(activity([],{viewerCanComment:true}))],{comments:[()=>new Promise(resolve=>{settle=resolve;})]},[
      ['type',typeArea('Hi')],['send',clickText('button',en['reviewPage.activity.comment'])],['provider gone',async({update})=>update({forge:null})],
      ['unknown',async c=>{c.dispatch(()=>settle(failedWith('forgePanel/action-unknown','gone')));await wait()(c);}]]);
    expect(JSON.stringify(sent.at(-1).root)).toContain('GitHub');
    await view([ok(activity([],{viewerCanComment:true}))],{comments:[()=>failedWith('forgePanel/action-unknown','gone')],props:{forge:null}},[
      ['type',typeArea('Hi')],['send',async c=>{await clickText('button',en['reviewPage.activity.comment'])(c);await wait()(c);}]]);
  });
});

describe('ReviewList',()=>{
  const NOW=Date.parse('2026-10-09T00:05:00Z');
  const props=(over={})=>(f,log)=>({frame:undefined,stopped:null,selected:null,query:'',scope:null,repositories:[],directOnly:false,folded:{},refreshing:false,
    now:NOW,view:'detailed',onSelect:u=>log.push(['select',u]),onSearch:q=>log.push(['search',q]),onScope:s=>log.push(['scope',s]),onToggleDirect:()=>log.push('direct'),
    onView:v=>log.push(['view',v]),onFold:x=>log.push(['fold',x]),onRefresh:()=>log.push('refresh'),onRetry:()=>log.push('retry'),copyText:x=>log.push(['copy',x]),
    onOpenSettings:undefined,t,...(typeof over==='function'?over():over)});
  const reviewList=(over,steps=[])=>page('ReviewList','ReviewList.tsx')(props(over),steps);
  const inRepository=(number,owner,name,over={})=>rf.summary(number,{ref:{...cf.ref(number),repository:{...cf.ref(number).repository,owner,name}},...over});
  it('shows skeletons, a retry once stopped, no hosts, and refreshes',async()=>{
    await reviewList({});
    await reviewList({view:'compact'});
    await reviewList({stopped:{code:'x',message:'gone'}},[['retry',clickText('button',en['retry'])]]);
    await reviewList(()=>({frame:rf.frame()}),[['refresh',click('button[aria-label="'+en['reviewPage.refresh']+'"]')],['refreshing',async({update})=>update({refreshing:true})]]);
    await reviewList(()=>({frame:{...rf.frame(),reading:true}}));
  });
  it('shows each list with its total, folds it, marks the shown one, and tells an empty search from an empty list',async()=>{
    await reviewList(()=>({frame:rf.frame(rf.host({'review-requested':rf.list([rf.summary(1),rf.summary(2,{updatedAt:'2026-10-08T00:00:00Z'})],{total:1200}),
      'authored':rf.list([rf.summary(3)]),'involved':rf.list([])})),folded:{authored:true},selected:rf.prUrl(1)}),[
      ['select',click(`[data-forge-review-item="${'https://github.com/octo/demo/pull/2'}"]`)],
      ['fold',async({query,dispatch})=>dispatch(()=>query('[data-forge-review-section=authored] button').click())],
      ['search',async({update})=>update({query:'zzz'})],['compact',async({update})=>update({query:'',view:'compact'})]]);
  });
  it('shows skeleton rows for lists still read, and one under the rows of hosts that answered',async()=>{
    const slow={forge:'gitlab',host:'gitlab.com'};
    await reviewList(()=>({frame:{...rf.frame(rf.host({authored:rf.list(null),involved:rf.list([rf.summary(1)])})),reading:true}}));
    await reviewList(()=>({frame:{...rf.frame(rf.host({authored:rf.list([rf.summary(1)]),involved:rf.list([])}),rf.host({authored:rf.list(null),involved:rf.list(null)},slow)),reading:true}}));
    await reviewList(()=>({frame:{...rf.frame(rf.host({authored:rf.list([rf.summary(1)])}),rf.host({authored:rf.failedList('unavailable')},slow)),reading:true}}));
  });
  it('reports hosts that could not be read once, with the sign-in command and the settings, and narrows to one host',async()=>{
    await reviewList(()=>({onOpenSettings:()=>{},frame:rf.frame(
      rf.host({'authored':rf.list([rf.summary(1)]),'review-requested':rf.failedList('rate-limited'),'involved':rf.list([])}),
      rf.host({authored:rf.failedList('unauthenticated'),involved:rf.failedList('unauthenticated')},{host:'ghe.example',signIn:'gh auth login --hostname ghe.example'}),
      rf.host({involved:rf.failedList('unauthenticated')},{forge:'gitlab',host:'gitlab.example'}),
      rf.host({involved:rf.failedList('unavailable','glab could not start')},{forge:'gitlab',host:'gitlab.com'}))}),[
      ['copy',async({queryAll,dispatch})=>dispatch(()=>queryAll('[data-forge-review-failure="ghe.example"] button')[0].click())]]);
    await reviewList(()=>({frame:rf.frame(rf.host({'authored':rf.failedList('unauthenticated'),'review-requested':rf.failedList('unauthenticated')},{signIn:'gh auth login --hostname github.com'}),
      rf.host({involved:rf.failedList('unavailable','down')},{forge:'gitlab',host:'gitlab.com'}))}));
    await reviewList(()=>({scope:{host:'github.com'},frame:rf.frame(rf.host({authored:rf.list([rf.summary(1)])}),rf.host({involved:rf.failedList('unauthenticated')},{forge:'gitlab',host:'gitlab.com'}))}));
  });
  it('names items with hints, qualifies repositories across several, and shows compact items with a hover card',async()=>{
    const items=[rf.summary(1,{viewerReview:{verdict:'changes-requested',reviewedSha:null},viewerRequest:{team:null}}),rf.summary(2,{author:null,updatedAt:'not a time',checksRollup:'none'}),
      rf.summary(3,{viewerReview:{verdict:'approved',reviewedSha:'a'.repeat(40)}}),rf.summary(4,{viewerRequest:{team:'octo/core'},checksRollup:'failure'})];
    await reviewList(()=>({frame:rf.frame(rf.host({'review-requested':rf.list(items)}))}));
    await reviewList(()=>({frame:rf.frame(rf.host({authored:rf.list([inRepository(1,'octo','demo'),inRepository(2,'octo','tools')])}),rf.host({authored:rf.list([inRepository(3,'grp','lib')])},{forge:'gitlab',host:'gitlab.com'}))}));
    vi.useFakeTimers();
    await reviewList(()=>({view:'compact',selected:rf.prUrl(1),frame:rf.frame(rf.host({'review-requested':rf.list(items)}),rf.host({authored:rf.list([inRepository(5,'grp','lib')])},{forge:'gitlab',host:'gitlab.com'}))}),[
      // A pointer entering from outside the page enters the item and each of its ancestors (pointerenter does not bubble);
      // React derives its enter from pointerover, Svelte listens to the native events.
      ['hover',async({query,dispatch})=>{dispatch(()=>{const node=query('[data-forge-review-item]');node.dispatchEvent(new PointerEvent('pointerover',{bubbles:true}));
        for(let at=node;at!==null && at!==document.body;at=at.parentElement) at.dispatchEvent(new PointerEvent('pointerenter'));});dispatch(()=>vi.advanceTimersByTime(900));}]]);
  });
  it('reports typed text, clears it with Escape, and opens a pasted link from its row or with Enter',async()=>{
    const pasted='https://github.com/octo/demo/pull/42';
    await reviewList(()=>({frame:rf.frame(rf.host({authored:rf.list([rf.summary(1)])}))}),[
      ['type',type('input','fix')],['query',async({update})=>update({query:'fix'})],['escape',key('input','Escape')],
      ['paste',async({update})=>update({query:pasted})],['row',clickText('button',t('reviewPage.openUrl',{url:pasted}))],['enter',key('input','Enter')]]);
  });
  it('lays out the view menu, chooses views, repositories, hosts and team requests, and says when lists are still read',async()=>{
    const trigger='button[aria-label="'+en['reviewPage.filter']+'"]';
    const lists=()=>rf.frame(rf.host({authored:rf.list([inRepository(1,'octo','demo'),inRepository(2,'octo','tools')])}),rf.host({authored:rf.list([inRepository(3,'grp','lib')])},{forge:'gitlab',host:'gitlab.com'}));
    const item=text=>async({queryAll,dispatch})=>dispatch(()=>queryAll('[role=menuitem],[role=menuitemcheckbox],[role=menuitemradio]').find(n=>n.textContent.includes(text)).click());
    await reviewList(()=>({frame:lists()}),[['open',click(trigger)],['compact',item(en['reviewPage.filter.compact'])],
      ['open 2',click(trigger)],['direct',item(en['reviewPage.filter.directOnly'])],['open 3',click(trigger)],['all',item(en['reviewPage.filter.teamRequests'])]]);
    await reviewList(()=>({frame:lists(),scope:{host:'github.com',owner:'octo',name:'gone'},directOnly:true,view:'compact'}),[['open',click(trigger)]]);
  });
  // The repository submenu: a host, a repository, and the reading notice, each replayed on its own.
  const listTrigger='button[aria-label="'+en['reviewPage.filter']+'"]';
  const twoHosts=()=>rf.frame(rf.host({authored:rf.list([inRepository(1,'octo','demo'),inRepository(2,'octo','tools')])}),rf.host({authored:rf.list([inRepository(3,'grp','lib')])},{forge:'gitlab',host:'gitlab.com'}));
  const menuItem=text=>async({queryAll,dispatch})=>dispatch(()=>{const node=queryAll('[role=menuitem],[role=menuitemcheckbox],[role=menuitemradio]').find(n=>n.textContent.includes(text));if(!node)throw Error('no menu item '+text);node.click();});
  const scopes=records=>records.at(-1).log.filter(entry=>entry[0]==='scope').map(entry=>entry[1]);
  it('chooses a host from the repository submenu',async()=>{
    const expected=await reviewList(()=>({frame:twoHosts()}),[['open',click(listTrigger)],['repository',menuItem(en['reviewPage.filter.repository'])],['host',menuItem('gitlab.com')]]);
    expect(scopes(expected)).toEqual([{host:'gitlab.com'}]);
  });
  it('chooses a repository from the repository submenu, keeping a chosen one whose lists are empty',async()=>{
    const expected=await reviewList(()=>({frame:twoHosts(),scope:{host:'github.com',owner:'octo',name:'gone'}}),[['open',click(listTrigger)],['repository',menuItem(en['reviewPage.filter.repository'])],['repo',menuItem('octo/tools')]]);
    expect(scopes(expected)).toEqual([expect.objectContaining({host:'github.com',owner:'octo',name:'tools'})]);
  });
  it('says in the repository submenu that the lists are still read',async()=>{
    const expected=await reviewList(()=>({frame:{...rf.frame(),reading:true}}),[['open',click(listTrigger)],['repository',menuItem(en['reviewPage.filter.repository'])]]);
    expect(JSON.stringify(expected.at(-1).portals)).toContain(en['reviewPage.loading']);
  });
});

describe('ReviewDetail',()=>{
  const NOW=Date.parse('2026-10-09T02:00:00Z');
  const URL7='https://github.com/octo/demo/pull/7';
  // The tab contents: an element per frame for the original, stable snippets taking the frame for the port.
  const tabs=(framework,React)=>framework==='react'
    ? {renderChanges:frame=>React.createElement('p',null,`changes body ${frame.snapshot?.title ?? ''}`),renderChat:frame=>React.createElement('p',null,`chat body ${frame.snapshot?.title ?? ''}`)}
    : {renderChanges:detailTabs.changes,renderChat:detailTabs.chat};
  /**
   * Description reads answered from `answers` in order (the last repeats). An answer 'deferred' waits until a step
   * settles it with `answer(index, result)`; others settle on the next microtask. Each read is logged with its URL.
   */
  const R={};
  const reader=(answers,framework,log)=>{
    const reads=R[framework]={signals:[],pending:[]};
    let index=0;
    return (url,signal)=>{
      const answer=answers[Math.min(index++,answers.length-1)];
      log.push(['description',url]);
      reads.signals.push(signal);
      if(answer==='deferred') return new Promise(resolve=>{reads.pending.push(resolve);});
      return Promise.resolve(typeof answer==='function'?answer():answer);
    };
  };
  const answer=(index,result)=>async({framework,dispatch,React})=>{
    if(framework==='react') await React.act(async()=>{R[framework].pending[index](result);await microtasks();});
    else {R[framework].pending[index](result);await microtasks();dispatch(()=>{});}
  };
  const settled=async({framework,dispatch,React})=>{
    if(framework==='react') await React.act(async()=>{await microtasks();});
    else {await microtasks();dispatch(()=>{});}
  };
  const stream=(frame,stopped,log)=>({frame,stopped,retry:()=>log.push('stream retry')});
  const props=(over={},answers=[ok(rf.description('Body'))],clock)=>(framework,log,React)=>{
    // Under fake timers, each framework starts at the same time, as a fresh render does.
    if(clock) vi.setSystemTime(clock);
    const o=typeof over==='function'?over(log):over;
    return {url:URL7,read:stream(rf.reviewed(7),null,log),tab:'summary',onTab:v=>log.push(['tab',v]),onOpenCommit:v=>log.push(['commit',v]),
      listHidden:false,onToggleList:()=>log.push('toggle'),onBack:()=>log.push('back'),now:NOW,locale:'en',
      actions:{openLink:u=>log.push(['open',u]),copyLink:u=>log.push(['copy',u]),retry:()=>log.push('retry'),markReady:async()=>{log.push('ready');}},
      readDescription:reader(answers,framework,log),readActivity:async()=>ok(null),addComment:async()=>ok(undefined),onAddHost:undefined,
      ...tabs(framework,React),unseenQuotes:0,coarsePointer:false,t,...o};
  };
  const detail=(over,steps=[],answers,clock)=>page('ReviewDetail','ReviewDetail.tsx')(props(over,answers,clock),[['read',settled],...steps]);
  const polled=(over)=>({read:{frame:rf.reviewed(7,cf.snapshot(7,over)),stopped:null,retry:()=>{}}});
  it('draws a skeleton until the first status, with the list toggle and link actions working',async()=>{
    const records=await detail(log=>({read:stream(undefined,null,log)}),[['back',click('button[aria-label="'+en['reviewPage.back']+'"]')],
      ['toggle',click('button[aria-pressed]')],['copy',click('button[aria-label="'+en['reviewPage.copyLink']+'"]')]]);
    expect(records.at(-1).log).toEqual(expect.arrayContaining(['back','toggle',['copy',URL7]]));
    await detail(log=>({read:stream(rf.reviewed(7,null),null,log)}));
  });
  it('explains an unrecognized link, a stopped stream, and a failed poll, and retries each',async()=>{
    const stopped=code=>log=>({read:stream(undefined,{code,message:'x'},log)});
    await detail(stopped('forgePanel/unrecognized-url'));
    await detail(log=>({...stopped('forgePanel/unrecognized-url')(log),onAddHost:()=>log.push('add host')}),[['add',clickText('button',en['reviewPage.addHost'])]]);
    const records=await detail(stopped('gateway/closed'),[['retry',clickText('button',en['retry'])]]);
    expect(records.at(-1).log).toContain('stream retry');
    const poll=await detail(log=>({read:stream(rf.reviewed(7,{code:'rate-limited',message:'slow down'}),null,log)}),[['retry',clickText('button',en['retry'])]]);
    expect(poll.at(-1).log).toContain('retry');
  });
  it('shows the header and the tabs, switches the shown tab, and counts unseen quotes',async()=>{
    const records=await detail({},[['tab',clickText('[role=tab]',en['reviewPage.tab.summary'])],['changes',async({update})=>update({tab:'changes'})],
      ['chat',async({update})=>update({tab:'chat',unseenQuotes:2})]]);
    expect(JSON.stringify(records.at(-1).root)).toContain('chat body');
  });
  it('keeps the mounted Changes and Chat contents across a status poll',async()=>{
    // A poll delivers a fresh frame for the same change request; the tab's nodes stay, and show the new frame.
    const changes=await detail({tab:'changes'},[['mark',mark('[role=tabpanel] > div > p','changes')],
      ['poll',async({update})=>update(polled({title:'Polled'}))]]);
    expect(JSON.stringify(changes.at(-1).root)).toContain('"changes body Polled"');
    expect(JSON.stringify(changes.at(-1).root)).toContain('":mark":"changes"');
    const chat=await detail({tab:'chat'},[['mark',mark('[role=tabpanel] > p','chat')],['poll',async({update})=>update(polled({title:'Polled'}))]]);
    expect(JSON.stringify(chat.at(-1).root)).toContain('":mark":"chat"');
  });
  it('leaves out a hidden author and an unparsable time, and offers ready for a draft',async()=>{
    await detail(log=>({read:stream(rf.reviewed(7,cf.snapshot(7,{author:null,updatedAt:'not a time'})),null,log)}));
    await detail(log=>({read:stream(rf.reviewed(7,cf.snapshot(7,{draft:true})),null,log)}),[['ready',clickSettled('button',en['change.markReady'])]]);
  });
  it('waits for the description, renders its Markdown, and names an empty one',async()=>{
    const records=await detail({},[['answer',answer(0,ok(rf.description('Hello **world** <img alt="shot" src="https://example.test/a.png">')))]],['deferred']);
    expect(JSON.stringify(records[1].root)).toContain('data-forge-review-skeleton');
    expect(JSON.stringify(records.at(-1).root)).toContain('"strong"');
    await detail({},[],[ok(rf.description('  \n'))]);
  });
  it('reports a failed read with a retry, and keeps the description read earlier when a later read fails',async()=>{
    const failure=message=>({ok:false,error:new RemoteError('forgePanel/description-failed',message,{})});
    const records=await detail({},[['retry',async c=>{await clickText('section [role=status] button',en['retry'])(c);await settled(c);}],
      ['updated',async c=>{c.update(polled({updatedAt:'2026-10-09T01:30:00Z'}));await settled(c);}]],[failure('GitHub is down'),ok(rf.description('First')),failure('still down')]);
    expect(records.at(-1).log.filter(entry=>entry[0]==='description')).toHaveLength(3);
    expect(JSON.stringify(records.at(-1).root)).toContain('First');
  });
  it('drops a read that settles after the change request moved on, and shows no description of another change request',async()=>{
    const records=await detail({},[
      ['updated',async({update})=>update(polled({updatedAt:'2026-10-09T01:30:00Z'}))],
      ['aborted',async({framework,log})=>{log.push(['aborted',R[framework].signals.map(signal=>signal.aborted)]);}],
      ['stale',answer(0,ok(rf.description('Stale')))],['current',answer(1,ok(rf.description('Seven')))],
      ['other',async c=>{c.update({url:'https://github.com/octo/demo/pull/8',...polled({updatedAt:'2026-10-09T01:30:00Z'})});}],['read 8',settled],
      ['eight',answer(2,ok(rf.description('Eight')))]],
      ['deferred','deferred','deferred']);
    expect(records.at(-1).log).toContainEqual(['aborted',[true,false]]);
    const at=step=>JSON.stringify(records.find(record=>record.step===step).root);
    expect(at('current')).toContain('Seven');
    // PR 8's read has started and not answered: nothing of PR 7 shows meanwhile.
    expect(records.find(record=>record.step==='read 8').log.at(-1)).toEqual(['description','https://github.com/octo/demo/pull/8']);
    expect(at('other')).not.toContain('Seven');
    expect(at('read 8')).not.toContain('Seven');
    expect(at('read 8')).not.toContain('Eight');
    expect(at('eight')).toContain('Eight');
  });
  it('reads the description again 30 seconds before its signed images expire, and stops once the detail closes',async()=>{
    vi.useFakeTimers({now:NOW,toFake:['setTimeout','clearTimeout','Date']});
    // Advance the clock, then let what the due timers started settle: three rounds of 1 ms (a 0 ms timeout is due 1 ms
    // later under the fake clock) and a flush, the same in both frameworks.
    const tick=ms=>async({framework,React,dispatch})=>{
      if(framework==='react') {
        await React.act(async()=>{await vi.advanceTimersByTimeAsync(ms);});
        for(let round=0;round<3;round++) await React.act(async()=>{await vi.advanceTimersByTimeAsync(1);});
      } else {
        await vi.advanceTimersByTimeAsync(ms);dispatch(()=>{});
        for(let round=0;round<3;round++) {await vi.advanceTimersByTimeAsync(1);dispatch(()=>{});}
      }
    };
    const reads=records=>records.at(-1).log.filter(entry=>entry[0]==='description').length;
    const records=await detail({},[['start',tick(0)],['59 s',tick(59_000)],['60 s',tick(1_000)],['later',tick(600_000)]],
      [()=>ok(rf.description('Signed',{imagesExpireAt:new Date(NOW+90_000).toISOString()})),()=>ok(rf.description('Expired',{imagesExpireAt:new Date(NOW-1).toISOString()})),
        ok(rf.description('Unsigned',{imagesExpireAt:'never'}))],NOW);
    expect(records.map(record=>record.log.filter(entry=>entry[0]==='description').length)).toEqual([1,1,1,1,3,3]);
    expect(reads(records)).toBe(3);
    // Closing the detail ends the wait: the renewal timer no longer reads.
    let count=0;
    const closed=await detail(()=>({readDescription:async()=>{count++;return ok(rf.description('Signed',{imagesExpireAt:new Date(Date.now()+90_000).toISOString()}));}}),
      [['start',tick(0)]],undefined,NOW);
    expect(closed.length).toBe(3);
    const before=count;
    await vi.advanceTimersByTimeAsync(120_000);
    expect(count).toBe(before);
  });
});
