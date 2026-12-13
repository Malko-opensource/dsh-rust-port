// ui-tool parity: the keyed atomic Tool views. The ORIGINAL React BashRow, DetailsRow, FileMutationRow, OfficeRow,
// ReadRow, ReadImageRow, SearchRow, SourceCodeRow, TodoRow, WebRow and AskQuestionRow
// (packages/client/ui-tool/src/client/tool/toolviews/*.tsx @841f76d) and the Svelte ports (app/src/tool/toolviews/*.svelte)
// get the same toolview owner props (ToolCallOwnerProps + Session share + locale seat + their injected props); the
// normalized DOM is compared after the first render and after each interaction. The read_image gallery slot has a
// probe occupant (ui2-core-kit.js slotFixture).
import {afterEach,expect,it} from 'vitest';
import {both,click,fixed,keydown,translator} from './experimental-ui-kit.js';
import {en} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-conversation/src/client/locales.ts';
import {en as commonEn} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/locale/src/locales/en.ts';
import {slotFixture} from './ui2-core-kit.js';
import {bashSettled,editSettled,globSettled,grepSettled,owner,preparing,readImageSettled,readSettled,result,started,text,webFetchSettled,
  webSearchSettled} from './ui-tool/kit.js';
import {BashRow as OBash} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/toolviews/bash-sample.tsx';
import {DetailsRow as ODetails} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/toolviews/details-row.tsx';
import {FileMutationRow as OFile} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/toolviews/file-mutation-row.tsx';
import {OfficeRow as OOffice} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/toolviews/office-row.tsx';
import {ReadRow as ORead} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/toolviews/read-row.tsx';
import {ReadImageRow as OReadImage} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/toolviews/read-image-row.tsx';
import {SearchRow as OSearch} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/toolviews/search-row.tsx';
import {SourceCodeRow as OSource} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/toolviews/source-code-row.tsx';
import {TodoRow as OTodo} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/toolviews/todo-row.tsx';
import {WebRow as OWeb} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/toolviews/web-row.tsx';
import {AskQuestionRow as OAsk} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/toolviews/ask-question-row.tsx';
import {BashRow} from '../../../app/src/tool/toolviews/bash-sample.js';
import {DetailsRow} from '../../../app/src/tool/toolviews/details-row.js';
import {FileMutationRow} from '../../../app/src/tool/toolviews/file-mutation-row.js';
import {OfficeRow} from '../../../app/src/tool/toolviews/office-row.js';
import {ReadRow} from '../../../app/src/tool/toolviews/read-row.js';
import {ReadImageRow} from '../../../app/src/tool/toolviews/read-image-row.js';
import {SearchRow} from '../../../app/src/tool/toolviews/search-row.js';
import {SourceCodeRow} from '../../../app/src/tool/toolviews/source-code-row.js';
import {TodoRow} from '../../../app/src/tool/toolviews/todo-row.js';
import {WebRow} from '../../../app/src/tool/toolviews/web-row.js';
import {AskQuestionRow} from '../../../app/src/tool/toolviews/ask-question-row.js';

afterEach(()=>{document.body.replaceChildren();});
const same=([expected,actual])=>expect(actual).toEqual(expected);
const row=click('[data-disclosure-row]');
const props=(block,extra={})=>(framework,log,React)=>({...owner(block,framework,log),...(typeof extra==='function'?extra(framework,log,React):extra)});
const settle=(Original,Port,block,steps=[[ 'open',row ]],extra)=>both(Original,Port,props(block,extra),steps);

it('BashRow: settled terminal card, running, preparing, failing exit, stopped and background generic body',async()=>{
  const bashRow=click('[data-sample="bash"]');
  same(await settle(OBash,BashRow,bashSettled(),[['open',bashRow],['keyboard close',keydown('[data-sample="bash"]','Enter')],['inspect open',bashRow],
    ['inspect',click('[class*="_button_"]')]]));
  same(await settle(OBash,BashRow,started('bash','{"command":"ls","description":"List"}'),[['click',bashRow]]));
  same(await settle(OBash,BashRow,preparing('bash','{"command":"ls","descrip'),[['click',bashRow]]));
  same(await settle(OBash,BashRow,bashSettled({content:text('boom\n[exit code: 2]')}),[['open',bashRow]]));
  same(await settle(OBash,BashRow,bashSettled({isError:true,error:{name:'E',code:'interrupted'},content:text('stopped output')}),[['open',bashRow]]));
  same(await settle(OBash,BashRow,result('bash',{command:'sleep 9',description:'Wait',run_in_background:true},{content:text('Started job 3')}),[['open',bashRow]]));
  same(await settle(OBash,BashRow,result('bash',{command:'boom'},{isError:true,content:text('crashed')}),[['open',bashRow]]));
  same(await settle(OBash,BashRow,result('bash',{command:'sleep 9',description:'Wait',run_in_background:true},{isError:true,
    error:{name:'E',code:'interrupted'},content:text('launch interrupted')}),[['open',bashRow]]));
});

it('DetailsRow: subagent task summary, LSP and cordis_inspect titles, wait_agent, job and schedule rows',async()=>{
  same(await settle(ODetails,DetailsRow,result('subagent',{description:'Survey the repo\nsecond line',prompt:'p'},{content:text('done')})));
  same(await settle(ODetails,DetailsRow,preparing('subagent','{"prompt":"Only a prompt')),[['click',row]]);
  same(await settle(ODetails,DetailsRow,result('lsp',{operation:'hover',filePath:'a.ts',line:1,character:2},{content:text('hover text')})));
  same(await settle(ODetails,DetailsRow,result('cordis_inspect',{query:'x'},{content:text('{}')})));
  same(await settle(ODetails,DetailsRow,result('wait_agent',{agent:'a1'},{content:text('waited')})));
  same(await settle(ODetails,DetailsRow,result('wait_agent',{timeout_ms:1000},{content:text(JSON.stringify({timedOut:true}))})));
  same(await settle(ODetails,DetailsRow,started('wait_agent','{"timeout_ms":30000}')));
  same(await settle(ODetails,DetailsRow,result('job_list',{},{content:text('No jobs.')})));
  same(await settle(ODetails,DetailsRow,result('schedule_list',{},{isError:true,content:text('Schedules unavailable\nmore')})));
  same(await settle(ODetails,DetailsRow,started('terminal_open',{command:'top'})));
});

it('DetailsRow: two inspection fields translating to the same label both render (positional identity, not the label)',async()=>{
  // ownerId and Owner both read "Owner" in English; the pinned React row keys by label (warns) and still renders both values.
  const data={provider:'cordis',method:'query',data:{name:'X',ownerId:'A',Owner:'B'}};
  const block=result('cordis_inspect_query',{provider:'cordis',method:'query'},{content:text(JSON.stringify(data))});
  const [expected,actual]=await settle(ODetails,DetailsRow,block);
  const values=[];
  const walk=node=>{if(Array.isArray(node)) node.forEach(walk); else if(node&&typeof node==='object'){if(node.tag==='dd') values.push(node.children.join(''));
    Object.values(node).forEach(walk);}};
  walk(expected.at(-1).root);
  expect(values).toEqual(expect.arrayContaining(['A','B']));
  same([expected,actual]);
});

it('DetailsRow: a mounted schedule row reformats its date when the document language and translator change',async()=>{
  const value={id:'sch1',title:'Report',status:'active',scheduledAt:'2026-03-04T05:06:00.000Z',kind:'at'};
  const block=result('schedule_view',{id:'sch1'},{content:text(JSON.stringify(value))});
  const relocale=async({update})=>{document.documentElement.lang='de';update({t:translator({...commonEn,...en})});};
  const initial=document.documentElement.lang;
  // Each framework's run starts in English (props are built at the start of a run).
  const english=()=>{document.documentElement.lang='en';return {};};
  try {
    const [expected,actual]=await settle(ODetails,DetailsRow,block,[['open',row],['german',relocale]],english);
    expect(JSON.stringify(expected.at(-1).root)).not.toEqual(JSON.stringify(expected.at(-2).root));
    same([expected,actual]);
  } finally { document.documentElement.lang=initial; }
});

it('FileMutationRow: settled edit diff with path link, content size while running, failed edit, apply_patch targets',async()=>{
  same(await settle(OFile,FileMutationRow,editSettled(),[['open file',click('[class*="_fileLink_"]')],['context',keydown('[class*="_fileLink_"]','ContextMenu')],['open',row]]));
  same(await settle(OFile,FileMutationRow,started('write',{file_path:'big.txt',content:'x'.repeat(3000)})));
  same(await settle(OFile,FileMutationRow,preparing('write','{"file_path":"big.txt","content":"'+'y'.repeat(2100))),[['click',row]]);
  same(await settle(OFile,FileMutationRow,editSettled({isError:true,content:text('old_string not found')})));
  const patch='*** Begin Patch\n*** Update File: a.ts\n@@\n-a\n+b\n*** Add File: c.ts\n+c\n*** Update File: old.ts\n*** Move to: moved.ts\n@@\n-x\n+y\n*** End Patch';
  same(await settle(OFile,FileMutationRow,result('apply_patch',{input:patch},{content:text('Done'),meta:{diffs:[{path:'a.ts',oldText:'a',newText:'b'}]}}),
    [['open target',click('[class*="_fileTargetLink_"]')],['open',row]]));
});

it('OfficeRow, ReadRow and ReadImageRow: path links (at the read line), result text, image gallery slot and refusals',async()=>{
  same(await settle(OOffice,OfficeRow,result('document_render',{input:'/work/docs/a.docx'},{content:[{type:'text',text:'page one'},{type:'image',attachment:{}}],meta:{path:'/work/docs/a.docx'}}),
    [['open file',click('[class*="_fileLink_"]')],['open',row]]));
  same(await settle(OOffice,OfficeRow,started('office_convert',{input:'/work/b.xlsx',format:'pdf'})));
  same(await settle(ORead,ReadRow,readSettled(),[['open file',click('[class*="_fileLink_"]')],['context',keydown('[class*="_fileLink_"]','ContextMenu')],['open',row]]));
  same(await settle(ORead,ReadRow,started('read','{"file_path":"src/a.ts"}')));
  const fixture=slotFixture('@deepseek-ai/dsh-client-ui-tool',{'tool.call.images':{kind:'single',scope:'session'}},
    {'tool.call.images':[{label:'gallery',keys:['align']}]});
  // The gallery receives the attachment references and the owner's own loader (ToolRow.tsx:373-376): record the last
  // payload each framework hands to the slot and compare it with the original's, not only the probed `align` key.
  const loader=()=>Promise.reject(new Error('not used'));
  const payloads={};
  const slot=(framework,log,React)=>{
    const {renderSlot}=framework==='react'?fixture.react(React):fixture.svelte();
    return {loadImage:loader,renderSlot:(key,owner,opts)=>{
      payloads[framework]={key,images:JSON.parse(JSON.stringify(owner.images ?? null)),sameLoader:owner.loadImage===loader,align:owner.align};
      return renderSlot(key,owner,opts);
    }};
  };
  same(await both(OReadImage,ReadImageRow,props(readImageSettled(),slot),[['open',row]],{svelte:{context:fixture.context()}}));
  expect(payloads.react.sameLoader).toBe(true);
  expect(payloads.react.images.length).toBeGreaterThan(0);
  expect(payloads.react.images.every(image=>image.attachment!==undefined)).toBe(true);
  expect(payloads.svelte).toEqual(payloads.react);
  same(await both(OReadImage,ReadImageRow,props(readImageSettled({content:text('Unsupported image type'),isError:true}),slot),[['open',row]],
    {svelte:{context:fixture.context()}}));
});

it('SearchRow, SourceCodeRow and WebRow: grep/glob cards, program source, web search/fetch cards and transport failures',async()=>{
  same(await settle(OSearch,SearchRow,grepSettled()));
  same(await settle(OSearch,SearchRow,globSettled()));
  same(await settle(OSearch,SearchRow,started('grep','{"pattern":"foo"}')));
  same(await settle(OSource,SourceCodeRow,result('run_code',{description:'Sum',code:'return 1+1'},{content:text('2')})));
  same(await settle(OWeb,WebRow,webSearchSettled()));
  same(await settle(OWeb,WebRow,webFetchSettled(),[['click link',click('a')],['context',keydown('a','ContextMenu')],['open',row]]));
  same(await settle(OWeb,WebRow,webFetchSettled({isError:true,content:text('dns failed'),error:{name:'E',code:'WEB_FETCH_DNS_FAILED'}})));
  same(await settle(OWeb,WebRow,started('web_fetch','{"url":"javascript:alert(1)"}')));
});

it('TodoRow: plan summary with the parallel-active suffix, diff against the prior plan, malformed args',async()=>{
  const todos=[{content:'A',status:'completed'},{content:'B',status:'in_progress'},{content:'C',status:'in_progress'},{content:'D',status:'pending'}];
  const hooksOf=baseline=>()=>({useTodoHistory:select=>select(baseline),useSession:fixed({hasMore:false})});
  same(await settle(OTodo,TodoRow,result('todo_write',{todos},{content:text('ok')}),[['open',row]],hooksOf(undefined)));
  const prior={todos:[{content:'A',status:'in_progress'},{content:'B',status:'pending'}]};
  same(await settle(OTodo,TodoRow,result('todo_write',{todos},{content:text('ok')}),[['open',row]],hooksOf(new Map([['c1',prior]]))));
  same(await settle(OTodo,TodoRow,started('todo_write','{"todos":[{"content":"A","stat'),[['click',row]],hooksOf(undefined)));
});

it('AskQuestionRow: waiting with the answer panel, answered, cancelled, interrupted, pending and closed timed questions',async()=>{
  const questions=[{id:'q1',question:'Color?',options:[{label:'Red'},{label:'Blue'}]},{id:'q2',question:'Size?'}];
  const answers={answers:[{id:'q1',selected:['Red']},{id:'q2',selected:[],custom:'XL'}]};
  const views=(view)=>(framework,log)=>({useProjection:(key,select)=>select(view[key]),
    revealPanel:callId=>{log.push(['reveal',callId]);return false;},reviewPanel:(callId,record)=>{log.push(['review',callId,JSON.parse(JSON.stringify(record))]);return true;}});
  const call=(extra)=>result('ask_user_question',{questions},extra);
  const panel=click('button[class*="_panelButton_"]');
  same(await settle(OAsk,AskQuestionRow,started('ask_user_question',{questions}),[['panel',panel]],views({userQuestions:{active:[{callId:'c1'}],settled:[]}})));
  same(await settle(OAsk,AskQuestionRow,call({content:text(JSON.stringify(answers))}),[['open',row]],views({})));
  const reviewed=await settle(OAsk,AskQuestionRow,call({content:text(JSON.stringify(answers))}),[['review',panel]],
    views({userQuestions:{active:[],settled:[{callId:'c1',answers:answers.answers}]}}));
  // The review panel receives the whole record: the questions and the selected answers (ask-question-row.tsx).
  const review=reviewed[0].at(-1).log.find(entry=>entry[0]==='review');
  expect(review[2].answers).toEqual(answers.answers);
  expect(JSON.stringify(review[2])).toContain('Color?');
  same(reviewed);
  same(await settle(OAsk,AskQuestionRow,call({isError:true,error:{name:'E',code:'ASK_CANCELLED'}}),[['open',row]],views({})));
  same(await settle(OAsk,AskQuestionRow,call({isError:true,error:{name:'E',code:'ASK_ABORTED'}}),[['open',row]],views({})));
  const pending=text(JSON.stringify({pending:true,callId:'c1'}));
  same(await settle(OAsk,AskQuestionRow,call({content:pending}),[['panel',panel],['open',row]],views({userQuestions:{active:[{callId:'c1'}],settled:[]}})));
  same(await settle(OAsk,AskQuestionRow,call({content:pending}),[['open',row]],views({userQuestions:{active:[],settled:[]}})));
  const queued={'next-step':[{source:{kind:'user-question-reply',callId:'c1'},content:[{type:'text',text:JSON.stringify({kind:'answer_to_pending_question',callId:'c1',...answers})}]}],'next-turn':[]};
  same(await settle(OAsk,AskQuestionRow,call({content:pending}),[['panel',panel]],views({userQuestions:{active:[{callId:'c1'}],settled:[]},inbox:queued})));
  same(await settle(OAsk,AskQuestionRow,call({isError:true,error:{name:'E',code:'TOOL_OUTCOME_UNKNOWN'}}),[['open',row]],
    views({userQuestions:{active:[],settled:[{callId:'c1',answers:[]}]}})));
});
