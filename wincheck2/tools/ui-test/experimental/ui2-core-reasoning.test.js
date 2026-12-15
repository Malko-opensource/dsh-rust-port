// ui2-core step 2: parity of the ui-chat reasoning row, reasoning content and turn tail. The ORIGINAL React
// ReasoningRow, ReasoningContent and TurnTailNodeView (packages/client/ui-chat/src/client/chat/*.tsx @ 841f76d) and
// the ports (app/src/transcript-reasoning/ReasoningRow.svelte, ReasoningContent.svelte, TurnTailNode.svelte over TurnTail.svelte) get the same
// props. Child slots (`conversation.chat.reasoning.body`, `conversation.chat.turnTail`,
// `conversation.chat.assistant-actions`) have probe occupants (ui2-core-kit.js). The original reads its turn facts
// through `useChat` over a Chat snapshot; the port takes the same facts as props, computed by the transcript.
import {afterEach,expect,it} from 'vitest';
import {both,click,fixed,observe,store,translator} from './experimental-ui-kit.js';
import {slotFixture} from './ui2-core-kit.js';
import {ReasoningRow as OriginalRow} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-chat/src/client/chat/ReasoningRow.tsx';
import {ReasoningContent as OriginalContent} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-chat/src/client/chat/ReasoningContent.tsx';
import {TurnTailNodeView as OriginalTail} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-chat/src/client/chat/TurnTailNodeView.tsx';
import ReasoningRow from '../../../app/src/transcript-reasoning/ReasoningRow.svelte';
import ReasoningContent from '../../../app/src/transcript-reasoning/ReasoningContent.svelte';
import TurnTailNode from '../../../app/src/transcript-reasoning/TurnTailNode.svelte';
import {presentationPolicyFor} from '../../../app/src/client-modules/packages/client/ui-chat/src/client/presentation-policy.js';
import {en} from '../../../app/src/ported/packages/client/ui-chat/src/client/locale.ts';
import {markdownLabels} from '../../../app/src/client-modules/packages/client/ui-chat/src/client/markdown-labels.js';

const MODULE='@deepseek-ai/dsh-client-ui-chat';
const t=translator(en);
afterEach(()=>{document.body.replaceChildren();});
const same=([expected,actual])=>expect(actual).toEqual(expected);

// ---- ReasoningRow -------------------------------------------------------------------------------------------------
function rowScenario({text='**Plan** the change\nthen check it',running=false,mode='detailed',body=true}={}) {
  const fixture=slotFixture(MODULE,{'conversation.chat.reasoning.body':{kind:'single',scope:'session'}},
    body?{'conversation.chat.reasoning.body':[{label:'body',keys:['rawText','text','running']}]}:{});
  const props=(framework,log,React)=>{
    const kit=framework==='react'?fixture.react(React):fixture.svelte();
    const base={text,running,t,renderSlot:kit.renderSlot,usePresentation:observe(store(presentationPolicyFor(mode)),framework,React)};
    if(framework==='svelte') return base;
    return {...base,useDisclosure:()=>{const [expanded,set]=React.useState(false);return {expanded,toggle:()=>set(v=>!v)};}};
  };
  return {props,context:fixture.context()};
}
const toggleRow=click('[data-disclosure-row]');

it('ReasoningRow collapses to the first line without markers and opens the reasoning body slot',async()=>{
  const s=rowScenario();
  same(await both(OriginalRow,ReasoningRow,s.props,[['open',toggleRow],['close',toggleRow]],{svelte:{context:s.context}}));
});

it('ReasoningRow previews the latest completed paragraph while streaming and hides signature-only text',async()=>{
  const s=rowScenario({text:'First idea\n\nSecond paragraph head\nmore',running:true});
  same(await both(OriginalRow,ReasoningRow,s.props,[['open',toggleRow],['grow',async({update})=>update({text:'First idea\n\nSecond paragraph head\nmore\n\nThird'})]],{svelte:{context:s.context}}));
  const hidden=rowScenario({text:'<signature>abc</signature>\n'});
  same(await both(OriginalRow,ReasoningRow,hidden.props,[],{svelte:{context:hidden.context}}));
});

it('ReasoningRow follows the compact presentation (no settled preview) and an empty body slot',async()=>{
  const s=rowScenario({mode:'compact',body:false});
  same(await both(OriginalRow,ReasoningRow,s.props,[['open',toggleRow]],{svelte:{context:s.context}}));
});

// ---- ReasoningContent ---------------------------------------------------------------------------------------------
it('ReasoningContent renders compact Markdown with Chat labels or the caller labels',async()=>{
  const props=()=>({text:'Check **this** and `code`\n\n- item',running:false,t});
  same(await both(OriginalContent,ReasoningContent,props,[['streaming',async({update})=>update({running:true,text:'Check **this** and `co'})]]));
  const labelled=()=>({text:'```js\nlet a=1\n```',running:false,t,labels:{...markdownLabels(t),copyLabel:'Copy snippet',copiedLabel:'Snippet copied'}});
  same(await both(OriginalContent,ReasoningContent,labelled));
});

// ---- TurnTailNodeView ---------------------------------------------------------------------------------------------
const closing={blocks:[{kind:'reasoning',text:'think'},{kind:'text',text:'Answer '},{kind:'text',text:'text'}],time:Date.UTC(2026,0,2,3,4),
  finalNode:{seq:8,messageId:'msg-1'}};
function tailScenario({data={turn:1,seq:10,time:Date.UTC(2026,0,2,3,5),closing,branchUnavailable:false},endsWithResponse=true,
  hasLaterChatNode=false,fork=true,tails=true}={}) {
  const fixture=slotFixture(MODULE,{
    'conversation.chat.turnTail':{kind:'list',scope:'session'},
    'conversation.chat.assistant-actions':{kind:'list',scope:'session'},
  },{
    ...(tails?{'conversation.chat.turnTail':[{label:'tail',keys:['turn','seq']}]}:{}),
    'conversation.chat.assistant-actions':[{label:'read-aloud',keys:['messageId']}],
  });
  // The Chat snapshot both read the turn facts from.
  const finalSeq=data.closing?.finalNode.seq ?? data.seq;
  const nodes=new Map([
    ['a',{kind:'assistant-step',anchorSeq:finalSeq,data:{blocks:endsWithResponse?[{kind:'text',text:'Answer'}]:[{kind:'reasoning',text:'x'}]}}],
    ...(hasLaterChatNode?[['b',{kind:'tool',anchorSeq:finalSeq+1,data:{}}]]:[]),
    ['tail',{kind:'turn-tail'}],
  ]);
  const chat={locations:{getTurn:()=>[...nodes.keys()]},nodes,timeline:{turnOrder:[data.turn]}};
  const props=(framework,log,React)=>{
    const kit=framework==='react'?fixture.react(React):fixture.svelte();
    const base={t,renderSlot:kit.renderSlot,openFile:()=>{},forkAt:seq=>log.push(['forkAt',seq]),
      useAccess:action=>action==='session/fork'?fork:undefined,usePerformanceUsage:fixed('summary')};
    // Both read the same projected node (its location is a TurnLocation) and Chat snapshot.
    return {...base,node:{kind:'turn-tail',location:{kind:'turn',turn:{turn:data.turn,status:'closed',end:{seq:data.seq}}},data},
      useChat:select=>select(chat)};
  };
  return {props,context:fixture.context()};
}

it('TurnTailNodeView renders the tail list and the closing reply actions with the assistant-actions slot',async()=>{
  const s=tailScenario();
  const result=await both(OriginalTail,TurnTailNode,s.props,[['branch',click('[data-turn-tail] button[aria-label="'+en['message.branch']+'"]')]],{svelte:{context:s.context}});
  same(result);
  expect(JSON.stringify(result[0][0].root)).toContain('"data-entry":"read-aloud"');
  expect(result[0].at(-1).log).toEqual([['forkAt',10]]);
});

it('TurnTailNodeView reveals on hover, locks branching after later rows, and omits actions without a message id or fork access',async()=>{
  for(const options of [{endsWithResponse:false},{hasLaterChatNode:true},{fork:false},
    {data:{turn:2,seq:12,time:0,closing:{...closing,finalNode:{seq:11}},branchUnavailable:true}}]) {
    const s=tailScenario(options);
    same(await both(OriginalTail,TurnTailNode,s.props,[],{svelte:{context:s.context}}));
  }
});

it('TurnTailNodeView keeps only the tail list for a Turn without a closing reply',async()=>{
  const s=tailScenario({data:{turn:3,seq:20,time:0,closing:null,branchUnavailable:true}});
  same(await both(OriginalTail,TurnTailNode,s.props,[],{svelte:{context:s.context}}));
});

it('useDisclosure offers setExpanded and collapses when the reset generation advances (use-disclosure.ts)',async()=>{
  const {bindDisclosure}=await import('../../../app/src/transcript-reasoning/disclosure.svelte.js');
  const {Observable}=await import('../../../app/src/composer/conversation-session.js');
  const reset=new Observable(0);
  const use=bindDisclosure(reset);
  const first=use(),second=use();
  expect(first.expanded).toBe(false);
  first.setExpanded(true);
  expect([first.expanded,second.expanded]).toEqual([true,false]);
  second.toggle();
  expect(second.expanded).toBe(true);
  first.setExpanded(false);
  expect(first.expanded).toBe(false);
  first.toggle();
  reset.set(1);
  expect([first.expanded,second.expanded]).toEqual([false,false]);
  first.toggle();
  expect(first.expanded).toBe(true);
});
