// Parity of the client-ui-forge Svelte ports against the original React components: identical props, normalized DOM
// compared after render and after replaying the interactions of the original package's own client tests.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-forge.test.js
import {ORIGINAL_ROOT} from '../../sibling-repos.mjs';
import {afterEach,describe,expect,it,vi} from 'vitest';
import {both,createSnapshotStore,observe,translator} from './parity.js';
import {en} from '../../../app/src/client-modules/packages/experimental/client-ui-forge/src/client/locales.js';
import {createNoticeSource} from '../../../app/src/client-modules/packages/experimental/client-ui-forge/src/client/source.js';
import {changesAddress} from '../../../app/src/client-modules/packages/experimental/client-ui-forge/src/client/changes-address.js';

const O='../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/';
const originals=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/{src/client,tests}/**/*.{ts,tsx}');
const original=async(path,name)=>{
  const load=originals[O+path];
  if(!load) throw Error('no original '+path);
  const value=(await load())[name];
  if(!value) throw Error('no export '+name+' in '+path);
  return value;
};
const port=name=>import(`../../../app/src/experimental/client-ui-forge/${name}.svelte`).then(m=>m.default);
const t=translator(en);
afterEach(()=>{vi.useRealTimers();document.body.replaceChildren();});

async function compare(name,file,props,steps,options) {
  const [expected,actual]=await both(await original('src/client/'+file,name),await port(name),props,steps,options);
  // A case that expects the original to render nothing says so; every other case must render something, at some step,
  // so the comparison has content.
  const size=Math.max(...expected.map(record=>record.root.length+record.portals.length));
  if(options?.empty) expect(size,'original rendered something').toBe(0);
  else expect(size,'original rendered nothing at any step').toBeGreaterThan(0);
  expect(actual).toEqual(expected);
  return expected;
}
// React emulates pointer enter/leave from pointerover/pointerout; Svelte listens to the native events. Send both.
const pointer=(selector,type)=>async({query,dispatch})=>{
  const pair={pointerover:'pointerenter',pointerout:'pointerleave'}[type];
  dispatch(()=>{const node=query(selector);node.dispatchEvent(new Event(type,{bubbles:true}));if(pair)node.dispatchEvent(new Event(pair));});
};
const click=selector=>async({query,dispatch})=>{dispatch(()=>query(selector).click());};
const advance=ms=>async({dispatch})=>{dispatch(()=>vi.advanceTimersByTime(ms));};

describe('FileLabel',()=>{
  const cases=[
    ['packages/core/agent-controller/README.md'],['package.json'],
    ['.agents/notes/implemented/feature/2026-10-09-session-change-request-bindings.i18n.yaml'],
    ['docs/'+'a'.repeat(10)+'😀'+'b'.repeat(8)+'.md'],['lib/b.txt','lib/a.txt → lib/b.txt'],['dir\\win\\file.ts'],
  ];
  for(const [path,tooltip] of cases) it('renders '+path+' and its hover tooltip like the original',async()=>{
    vi.useFakeTimers();
    const expected=await compare('FileLabel','FileLabel.tsx',()=>({path,tooltip,className:'outer'}),[
      ['hover 499',async(c)=>{await pointer('[data-forge-file-label]','pointerover')(c);await advance(499)(c);}],
      ['hover 500',advance(1)],
    ]);
    expect(JSON.stringify(expected.at(-1).portals)).toContain('tooltip');
  });
});

describe('RefreshGlyph',()=>{
  it('turns while busy and finishes the turn under way',async()=>{
    // jsdom lacks AnimationEvent; React DOM listens for the WebKit names there, Svelte for the standard ones.
    const animation=phase=>async({target,dispatch,framework})=>{
      const name=framework==='react'?'webkitAnimation'+phase:'animation'+phase.toLowerCase();
      dispatch(()=>target.firstElementChild.dispatchEvent(new Event(name,{bubbles:true})));
    };
    await compare('RefreshGlyph','RefreshGlyph.tsx',()=>({busy:false,size:14}),[
      ['busy',async({update})=>update({busy:true})],['start',animation('Start')],['iteration',animation('Iteration')],
      ['idle',async({update})=>update({busy:false})],['boundary',animation('Iteration')],
    ]);
  });
});

describe('AttentionIndicator',()=>{
  it('marks change requests that need attention and clears the mark',async()=>{
    const fixtures=await originals[O+'tests/client-fixtures.client.ts']();const {entry,ready,snapshot}=fixtures;
    let panel;
    await compare('AttentionIndicator','AttentionIndicator.tsx',(framework,log,React)=>{
      panel=createSnapshotStore({state:null,disconnected:false});
      return {usePanel:observe(panel,framework,React),t};
    },[
      ['fine',async({dispatch})=>dispatch(()=>panel.set({state:ready({changeRequests:[entry(1,snapshot(1))]}),disconnected:false}))],
      ['failing',async({dispatch})=>dispatch(()=>panel.set({state:ready({changeRequests:[entry(1,snapshot(1)),entry(2,snapshot(2,{checksRollup:'failure'}))]}),disconnected:false}))],
      ['cleared',async({dispatch})=>dispatch(()=>panel.set({state:ready({changeRequests:[entry(1,snapshot(1))]}),disconnected:false}))],
    ]);
  });
});

describe('ChangesTabTitle',()=>{
  const info=contentId=>({sidebar:{expanded:true,fullscreen:false},panel:{id:'pane-1',isFloating:false},
    tab:{id:'tab-1',kind:'forge-changes',contentId,title:'Captured',visible:true}});
  for(const contentId of [changesAddress({sessionId:'s1',source:{kind:'change',url:'https://github.com/octo/demo/pull/7'}}),
    changesAddress({sessionId:'s1',source:{kind:'local'}}),'dsh-resource://forge-changes/s1/remote'])
    it('titles '+contentId,async()=>{await compare('ChangesTabTitle','ChangesTabTitle.tsx',()=>({useTabInfo:()=>info(contentId),t}));});
});

describe('ReasonButton',()=>{
  it('shows the reason on press',async()=>{
    await compare('ReasonButton','ReasonButton.tsx',()=>({reason:'boom',label:'Why'}),[['press',click('[data-forge-reason]')]]);
  });
});

describe('ActionToast',()=>{
  async function toast(steps) {
    vi.useFakeTimers();
    let notices;
    return compare('ActionToast','ActionToast.tsx',(framework,log,React)=>{
      notices=createNoticeSource();
      const dismiss=()=>{log.push('dismiss');notices.dismiss();};
      return {useNotice:observe(notices.hooks.notice,framework,React),dismiss,t};
    },steps.map(([label,step])=>[label,c=>step(c,notices)]));
  }
  it('warns about a failure until it fades',async()=>{
    await toast([['report',async({dispatch},n)=>dispatch(()=>n.report('toast.refreshFailed'))],
      ['3999',advance(3999)],['4000',advance(1)]]);
  });
  it('confirms a success with its values',async()=>{
    await toast([['report',async({dispatch},n)=>dispatch(()=>n.report('toast.removed',{tone:'success',params:{name:'#7'}}))],['fade',advance(4000)]]);
  });
  it('holds an undoable notice and dismisses before undoing',async()=>{
    await toast([['report',async({dispatch,log},n)=>dispatch(()=>n.report('toast.removed',{tone:'success',params:{name:'#7'},undo:()=>log.push('undo')}))],
      ['6999',advance(6999)],['undo',async({query,dispatch})=>dispatch(()=>query('[role=alert] button').click())]]);
  });
  it('restarts the hold for a repeated notice',async()=>{
    await toast([['a',async({dispatch},n)=>dispatch(()=>n.report('toast.copyFailed'))],['3000',advance(3000)],
      ['b',async({dispatch},n)=>dispatch(()=>n.report('toast.copyFailed'))],['3000b',advance(3000)],['1000',advance(1000)]]);
  });
});

const fixtures=()=>originals[O+'tests/client-fixtures.client.ts']();
const glyphs=name=>original('src/client/glyphs.tsx',name);
const compareGlyph=async(name,props)=>{
  const [expected,actual]=await both(await glyphs(name),await port(name),()=>props);
  expect(actual).toEqual(expected);
};
describe('glyphs',()=>{
  for(const tone of ['open','unknown','blocked','draft','merged','closed']) {
    it('ChangeRequestGlyph '+tone,async()=>{
      await compareGlyph('ChangeRequestGlyph',{tone});
      await compareGlyph('ChangeRequestGlyph',{tone,tinted:false,size:12,label:'State',checks:'failure'});
    });
  }
  for(const state of ['success','failure','pending','neutral','skipped','cancelled'])
    it('CheckGlyph '+state,async()=>{await compareGlyph('CheckGlyph',{state});await compareGlyph('CheckGlyph',{state,size:12});});
  for(const mark of ['unstage','restore','unviewed']) it('FileMarkGlyph '+mark,async()=>{await compareGlyph('FileMarkGlyph',{mark});});
});

describe('Session row forge',()=>{
  const url=n=>'https://github.com/octo/demo/pull/'+n;
  const binding=(n,dismissed=false)=>({url:url(n),origin:'referenced',dismissed});
  const listed=values=>({ids:['s1'],byId:{s1:{id:'s1',displayTitle:'S1',running:false,blank:false,updatedAt:0,retainedBy:{},
    ...(values===undefined?{}:{projectionValues:values})}},phase:'ready',projectionsBySession:{}});
  async function cases() {
    const {created,listState:state}=await fixtures();
    const statesOf=(...values)=>new Map(values.map(value=>[value.url,value]));
    return [
      [undefined,new Map()],
      [{forgeWorktree:created(),forgeChangeRequests:[]},new Map()],
      [{forgeWorktree:created({from:null}),forgeChangeRequests:[]},new Map()],
      [{forgeWorktree:null,forgeChangeRequests:[binding(1,true)]},statesOf(state(1))],
      [{forgeWorktree:created(),forgeChangeRequests:[1,2,3,4,5,6,7,8].map(n=>binding(n,n===8))},statesOf(state(1,{state:'merged'}),state(2),
        state(4,{checksRollup:'failure'}),state(5,{draft:true}),state(6,{state:'closed'}),state(7,{checksRollup:'pending'}),state(8))],
      [{forgeWorktree:null,forgeChangeRequests:[binding(2)]},statesOf(state(2,{checksRollup:'success'}))],
      [{forgeWorktree:null,forgeChangeRequests:[binding(6)]},statesOf(state(6,{state:'closed'}))],
      [{forgeWorktree:null,forgeChangeRequests:[binding(3)]},new Map()],
    ];
  }
  for(const name of ['SessionRowForge','SessionHoverForge']) it(name+' over every fixture, then live store changes',async()=>{
    const all=await cases();
    for(const [values,states] of all) {
      let sessions,changeRequests;
      await compare(name,name+'.tsx',(framework,log,React)=>{
        sessions=createSnapshotStore(listed(values));
        changeRequests=createSnapshotStore({state:states,disconnected:false});
        return {sessionId:'s1',useSessions:observe(sessions,framework,React),useStates:observe(changeRequests,framework,React),t};
      },[['next values',async({dispatch})=>dispatch(()=>sessions.set(listed(all[4][0])))],
        ['next states',async({dispatch})=>dispatch(()=>changeRequests.set({state:all[4][1],disconnected:false}))]]);
    }
  });
});

describe('ChangesLoading',()=>{
  for(const split of [false,true]) it('split '+split,async()=>{await compare('ChangesLoading','ChangesLoading.tsx',()=>({split,t}));});
});

describe('WorktreeSettings',()=>{
  const stub=()=>import(/* @vite-ignore */ORIGINAL_ROOT+'/packages/test-support/client-runtime/src/index.ts');
  async function settings(publish,view,steps=[]) {
    const {stubConfigForm}=await stub();
    const {WorktreeSettingsForm}=await originals[O+'src/client/worktree-settings-form.ts']();
    let form;
    return compare('WorktreeSettings','WorktreeSettings.tsx',(framework,log,React)=>{
      const scope=stubConfigForm();
      if(publish) scope.publish(publish);
      form=new WorktreeSettingsForm(scope.scope);
      const {hooks,...actions}=form.inject();
      return {view,...actions,useWorktreeForm:observe(hooks.worktreeForm,framework,React),t};
    },steps.map(([l,s])=>[l,c=>s(c,form)]));
  }
  it('names the switch in the summary view',async()=>{await settings(undefined,'summary');});
  it('stages toggles until save',async()=>{
    await settings({status:'ready',value:{retainOnArchive:true},base:{retainOnArchive:false},user:{retainOnArchive:true},writable:true,revision:2},'page',[
      ['toggle',click('[role=switch]')],['toggle again',click('[role=switch]')],['toggle 3',click('[role=switch]')],
      ['bogus',async({dispatch},form)=>dispatch(()=>form.inject().edit('retainOnArchive','bogus'))]]);
  });
  it('disables the switch while read-only',async()=>{await settings({status:'ready',value:{retainOnArchive:false}},'page');});
});
