// ui-tool parity: the `tool-call` Chat node. The ORIGINAL React ToolCallTree (packages/client/ui-tool/src/client/tool/
// ToolCallTree.tsx @841f76d) and the port (app/src/tool/ToolCallTree.svelte over app/src/tool/tree/*.svelte) get the same
// Chat node owner props. The keyed `tool.call.toolview` slot has a probe occupant for `read` (ui2-core-kit.js
// slotFixture: React emits the product dispatcher's DOM, Svelte renders through the product dispatcher), so a claimed
// call shows the probe with the owner props it received and an unclaimed or Auto-denied call renders GenericToolCard.
// Interactions: expanding rows, the program call's own disclosure and its current sub-call row, the sub-call omission row
// (click and keyboard), and a live update of the root block.
import {afterEach,expect,it} from 'vitest';
import {both,click,fixed,keydown} from './experimental-ui-kit.js';
import {slotFixture} from './ui2-core-kit.js';
import {SID,hooks,preparing,readSettled,result,started,t,text} from './ui-tool/kit.js';
import {ToolCallTree as OriginalTree} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/ToolCallTree.tsx';
import ToolCallTree from '../../../app/src/tool/ToolCallTree.svelte';

afterEach(()=>{document.body.replaceChildren();});
const same=([expected,actual])=>expect(actual).toEqual(expected);
/** Same DOM on both sides, and the original's DOM contains each marker. */
const sameWith=(pair,...markers)=>{same(pair);const json=JSON.stringify(pair[0]);for(const marker of markers) expect(json).toContain(marker);};
const MODULE='@deepseek-ai/dsh-client-ui-tool';

function scenario(root) {
  const fixture=slotFixture(MODULE,{'tool.call.toolview':{kind:'keyed',scope:'session'}},
    {'tool.call.toolview':[{label:'read-view',entryKey:'read',keys:['callId','toolName','phase','cwd','home']}]});
  const props=(framework,log,React)=>({...hooks(framework,log),node:{key:'tool:'+root.callId,kind:'tool-call',data:{root}},cwd:'/work',
    openFile:(path,options)=>log.push(['open',path,options]),inspectCall:callId=>log.push(['inspect',callId]),
    loadImage:()=>Promise.reject(new Error('unused')),useHostInfo:fixed({home:'/home/me',isLoopback:true}),t,sessionId:SID,
    resolveFilePath:path=>'/resolved/'+path,renderSlot:(framework==='react'?fixture.react(React):fixture.svelte()).renderSlot});
  return {props,options:{svelte:{context:fixture.context()}},fixture};
}
const run=async(root,steps=[])=>{const s=scenario(root);return both(OriginalTree,ToolCallTree,s.props,steps,s.options);};
const row=click('[data-disclosure-row]');

it('an unclaimed root call renders GenericToolCard; a claimed one its keyed view with the owner props',async()=>{
  same(await run(result('custom_tool',{a:1},{content:text('out')}),[['open',row],['inspect',click('[class*="_button_"]')]]));
  sameWith(await run(readSettled()),'"data-entry":"read-view"','\\"home\\":\\"/home/me\\"');
  same(await run(started('read','{"file_path":"x.ts"}')));
});

it('an Auto-denied settled call renders the fallback even when its name is claimed',async()=>{
  sameWith(await run(readSettled({isError:true,content:[],error:{name:'AutoReviewDeniedError',code:'AUTO_REVIEW_DENIED',reason:'Too broad'}}),[['open',row]]),'Too broad');
});

it('sub-calls of an ordinary call nest under it; preparing sub-calls use their stage',async()=>{
  const subs=[readSettled({callId:'s1'}),result('custom_tool',{b:2},{callId:'s2',content:text('two')}),preparing('grep','{"pat',{callId:'s3'})];
  same(await run(result('custom_parent',{},{content:text('parent'),subCalls:subs}),[['open first',row]]));
});

it('a running program call shows its current sub-call under the closed row and its nested rows when opened',async()=>{
  const subs=[readSettled({callId:'s1'}),started('custom_tool',{b:2},{callId:'s2'})];
  const program=started('run_code',{description:'Crunch numbers',code:'return 1'},{subCalls:subs});
  sameWith(await run(program,[['open program',row],['close program',row]]),'"data-current-subcall":"s2"','"data-program-call":"run_code"');
  const settled=result('run_code',{description:'Crunch numbers',code:'return 1'},{content:text('1'),subCalls:[readSettled({callId:'s1'})]});
  same(await run(settled,[['open program',row],['open source',async({queryAll,dispatch})=>dispatch(()=>queryAll('[data-disclosure-row]')[1].click())]]));
  same(await run(preparing('run_code','{"descr'),[['click',row]]));
});

it('more than 24 sub-calls list the first 20 and an omission row that doubles the listed count',async()=>{
  const subs=Array.from({length:45},(_,index)=>result('custom_tool',{i:index},{callId:'s'+index,content:text('r'+index)}));
  const omission='[data-subcalls-omitted]';
  sameWith(await run(result('custom_parent',{},{content:text('p'),subCalls:subs}),[['ignored key',keydown(omission,'a')],['reveal',click(omission)],
    ['reveal by key',keydown(omission,'Enter')]]),'"data-subcalls-omitted":"25"','"data-subcalls-omitted":"5"');
});

it('the tree follows a live root block update (start -> result)',async()=>{
  const s=scenario(started('custom_tool',{a:1}));
  const settledRoot=result('custom_tool',{a:1},{content:text('done')});
  same(await both(OriginalTree,ToolCallTree,s.props,[['settle',async({update})=>update({node:{key:'tool:c1',kind:'tool-call',data:{root:settledRoot}}})],
    ['open',row]],s.options));
});
