// ui-tool parity: the shared Tool row components. The ORIGINAL React ToolRow, GenericToolCard, ProgramCallRow,
// QuestionToolRow, AskQuestionCard, ToolDetails and ExitCodeBadge (packages/client/ui-tool/src/client/tool/** @841f76d)
// and the Svelte ports (app/src/tool/components/*.svelte, app/src/tool/toolviews/GenericToolCard.svelte) get the same
// props; normalized DOM is compared after the first render and after each interaction (expand, link click, keyboard,
// collapse). The models under both are the same product client-modules JS (checked equal to the original).
import {afterEach,expect,it} from 'vitest';
import {both,click,keydown} from './experimental-ui-kit.js';
import {SID,bashSettled,editSettled,globSettled,grepSettled,hooks,markup,owner,preparing,readSettled,result,started,t,text,webSearchSettled} from './ui-tool/kit.js';
import {ToolRow as OriginalToolRow} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/components/ToolRow.tsx';
import {GenericToolCard as OriginalGeneric} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/toolviews/GenericToolCard.tsx';
import {ProgramCallRow as OriginalProgram} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/components/ProgramCallRow.tsx';
import {QuestionToolRow as OriginalQuestion} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/components/QuestionToolRow.tsx';
import {AskQuestionCard as OriginalAskCard} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/components/AskQuestionCard.tsx';
import {ToolDetails as OriginalDetails} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/components/ToolDetails.tsx';
import {ExitCodeBadge as OriginalBadge} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-tool/src/client/tool/components/ExitCodeBadge.tsx';
import ToolRow from '../../../app/src/tool/components/ToolRow.svelte';
import GenericToolCard from '../../../app/src/tool/toolviews/GenericToolCard.svelte';
import ProgramCallRow from '../../../app/src/tool/components/ProgramCallRow.svelte';
import QuestionToolRow from '../../../app/src/tool/components/QuestionToolRow.svelte';
import AskQuestionCard from '../../../app/src/tool/components/AskQuestionCard.svelte';
import ToolDetails from '../../../app/src/tool/components/ToolDetails.svelte';
import ExitCodeBadge from '../../../app/src/tool/components/ExitCodeBadge.svelte';
import {diffCardModel} from '../../../app/src/client-modules/packages/client/ui-tool/src/client/tool/models/diff-card-model.js';
import {searchCardModel} from '../../../app/src/client-modules/packages/client/ui-tool/src/client/tool/models/search-card-model.js';
import {readCardModel} from '../../../app/src/client-modules/packages/client/ui-tool/src/client/tool/models/read-card-model.js';
import {webCardModel} from '../../../app/src/client-modules/packages/client/ui-tool/src/client/tool/models/web-card-model.js';
import {terminalCardModel} from '../../../app/src/client-modules/packages/client/ui-tool/src/client/tool/models/terminal-card-model.js';

afterEach(()=>{document.body.replaceChildren();});
const same=([expected,actual])=>expect(actual).toEqual(expected);
const row=click('[data-disclosure-row]');
const rowKey=key=>keydown('[data-disclosure-row]',key);
const iconProp=(framework,React)=>markup(framework,React,'i',{'data-icon':''});

function rowProps(extra) {
  return (framework,log,React)=>({...hooks(framework,log),t,variant:'others',icon:iconProp(framework,React),title:'Title',summary:'Summary',
    state:'ok',...(typeof extra==='function'?extra(framework,log,React):extra)});
}

it('ToolRow: input/output card, preparing, running, error and stopped states',async()=>{
  same(await both(OriginalToolRow,ToolRow,rowProps({bodyRaw:'{"a":1,"b":"x"}',output:'done'}),
    [['open',row],['close',row],['keyboard open',rowKey('Enter')],['state error',async({update})=>update({state:'error',errorSummary:'boom'})],
      ['state stopped',async({update})=>update({state:'stopped'})],['running',async({update})=>update({state:'running'})],
      ['preparing',async({update})=>update({state:'preparing'})]]));
  same(await both(OriginalToolRow,ToolRow,rowProps({summary:'',bodyRaw:null,output:null}),[['click',row]]));
});

it('ToolRow: code variant renders the program through CodeBlock with its output card, and an Inspect action',async()=>{
  same(await both(OriginalToolRow,ToolRow,rowProps((framework,log)=>({variant:'code',bodyRaw:'{"code":"const a = 1"}',output:'1',inspect:()=>log.push(['inspect'])})),
    [['open',row],['inspect',click('[class*="_button_"]')]]));
  same(await both(OriginalToolRow,ToolRow,rowProps(framework=>({bodyRaw:'{"q":1}',inspect:()=>{}})),[['open',row]]));
});

it('ToolRow: openable file summary (line), URL summary, and summary suffix',async()=>{
  const file=rowProps((framework,log)=>({filePath:'src/a.ts',filePathLine:4,onOpenFile:(path,options)=>log.push(['open',path,options]),
    fileContextMenuProps:hooks(framework,log).useContextMenu().getTriggerProps({kind:'file',value:{sessionId:SID,path:'/w/src/a.ts'}}),
    summarySuffix:'2 KB',output:'x'}));
  same(await both(OriginalToolRow,ToolRow,file,[['open file',click('[class*="_fileLink_"]')],['enter on link',keydown('[class*="_fileLink_"]','Enter')],
    ['context menu',keydown('[class*="_fileLink_"]','ContextMenu')],['error hides link',async({update})=>update({state:'error'})]]));
  const url=rowProps((framework,log)=>({href:'https://example.com/a',urlContextMenuProps:hooks(framework,log).useContextMenu().getTriggerProps({kind:'url',value:{sessionId:SID,url:'https://example.com/a'}})}));
  same(await both(OriginalToolRow,ToolRow,url,[['click link',click('a')],['stopped',async({update})=>update({state:'stopped'})]]));
});

it('ToolRow: multi-file targets render per-file links only on a successful result',async()=>{
  const targets=[{id:'0',label:'a.ts',filePath:'a.ts'},{id:'1',label:'b.ts',from:'old.ts',filePath:'b.ts'},{id:'2',label:'c.ts'}];
  const props=rowProps((framework,log)=>({fileTargets:targets,onOpenFile:path=>log.push(['open',path]),
    fileTargetContextMenuProps:path=>hooks(framework,log).useContextMenu().getTriggerProps({kind:'file',value:{path}}),output:'ok'}));
  same(await both(OriginalToolRow,ToolRow,props,[['open b',click('[class*="_fileTargetLink_"]:nth-of-type(2)')],['running',async({update})=>update({state:'running'})]]));
});

it('ToolRow: diff card with totals and error output; read, search (with recovery), web and terminal cards',async()=>{
  const diff=diffCardModel(editSettled());
  same(await both(OriginalToolRow,ToolRow,rowProps({variant:'edit',diff,output:'fail'}),[['open',row],['error',async({update})=>update({state:'error'})]]));
  const read=readCardModel(readSettled(),'/work','/home/me');
  same(await both(OriginalToolRow,ToolRow,rowProps({variant:'read',read}),[['open',row]]));
  const search=searchCardModel(grepSettled());
  same(await both(OriginalToolRow,ToolRow,rowProps({variant:'search',search:{...search,recovery:'recover via spill'}}),[['open',row]]));
  const paths=searchCardModel(globSettled());
  same(await both(OriginalToolRow,ToolRow,rowProps({variant:'search',search:paths}),[['open',row]]));
  const web=webCardModel(webSearchSettled());
  same(await both(OriginalToolRow,ToolRow,rowProps({variant:'search',web}),[['open',row]]));
  const terminal=terminalCardModel(bashSettled({content:text('boom\n[exit code: 2]')}),'/work');
  same(await both(OriginalToolRow,ToolRow,rowProps({variant:'bash',terminal,state:'error'}),[['open',row]]));
  expect([diff,read,search,paths,web,terminal].every(value=>value!==null)).toBe(true);
});

it('ToolRow: details card, ask-question card and image card through the tool.call.images slot',async()=>{
  const details={items:[{title:'Item',fields:[{label:'k',value:'v'}],status:{value:'completed',label:'Done'}}],summary:'One',expandedSummary:'One open'};
  same(await both(OriginalToolRow,ToolRow,rowProps({details,inspect:()=>{}}),[['open',row]]));
  const askQuestion={kind:'answered',questions:[{id:'q',question:'Why?',answers:['Because']},{id:'r',question:'Skip?',answers:[]}],skippedLabel:'Skipped'};
  same(await both(OriginalToolRow,ToolRow,rowProps({askQuestion}),[['open',row]]));
  const image={path:'/work/a.png',images:[{attachment:{width:10,height:20,bytes:300}},{attachment:{width:5,height:5,bytes:9,originalDimensions:{width:50,height:50}}}],extraText:'note'};
  // Without the slot dispatcher the image card is no card (ToolRow.tsx:229-231).
  same(await both(OriginalToolRow,ToolRow,rowProps({image,output:'raw'}),[['open',row]]));
});

it('GenericToolCard: unclaimed tool at each stage, single-file path link and Auto-denied result',async()=>{
  const props=block=>(framework,log)=>({...owner(block,framework,log),getFileTriggerProps:path=>hooks(framework,log).useContextMenu().getTriggerProps({kind:'file',value:{path}})});
  same(await both(OriginalGeneric,GenericToolCard,props(result('custom_tool',{a:1},{content:text('result text')})),[['open',row],['inspect',click('[class*="_button_"]')]]));
  same(await both(OriginalGeneric,GenericToolCard,props(started('custom_tool',{a:1})),[['open',row]]));
  same(await both(OriginalGeneric,GenericToolCard,props(preparing('custom_tool','{"a":')),[['click',row]]));
  same(await both(OriginalGeneric,GenericToolCard,props(result('write',{path:'src/x.ts',content:'abc'},{content:text('wrote')})),
    [['open file',click('[class*="_fileLink_"]')],['open',row]]));
  same(await both(OriginalGeneric,GenericToolCard,props(result('bash',{command:'exit 2',description:'Exit'},{content:text('Exit code: 2'),meta:{cwd:'/work',exitCode:2}})),[['open',row]]));
  same(await both(OriginalGeneric,GenericToolCard,props(result('custom_tool',{a:1},{isError:true,content:text('denied'),error:{name:'AutoReviewDeniedError',code:'AUTO_REVIEW_DENIED',reason:'Risky'}})),[['open',row]]));
});

it('ProgramCallRow: description, sub-call count, failure and the nested rows while open',async()=>{
  const sub=result('read',{path:'a'},{callId:'s1'});
  const props=block=>(framework,log,React)=>({t,toolName:'run_code',block,expanded:false,onToggle:()=>log.push(['toggle']),
    children:markup(framework,React,'b',{'data-nested':''},'nested')});
  same(await both(OriginalProgram,ProgramCallRow,props(started('run_code',{description:'Crunch',code:'1'},{subCalls:[sub]})),
    [['toggle',row],['expanded',async({update})=>update({expanded:true})]]));
  same(await both(OriginalProgram,ProgramCallRow,props(result('run_code',{description:'Crunch',code:'1'},{subCalls:[sub,{...sub,callId:'s2'}]})),[]));
  same(await both(OriginalProgram,ProgramCallRow,props(result('run_code',{code:'1'},{isError:true,content:text('bad')})),[]));
  same(await both(OriginalProgram,ProgramCallRow,props(result('run_code',{code:'1'},{isError:true,error:{name:'E',code:'interrupted'}})),[]));
  same(await both(OriginalProgram,ProgramCallRow,props(preparing('run_code','{"descr')),[['click',row]]));
});

it('QuestionToolRow: panel button opens the panel or toggles the record; AskQuestionCard; ExitCodeBadge',async()=>{
  const card={kind:'unanswered',questions:[{id:'q',question:'Pick?'}],verdict:'Cancelled'};
  const props=opened=>(framework,log)=>({...hooks(framework,log),t,summary:'Waiting',bodyRaw:'{"questions":[]}',output:null,askQuestion:null,
    state:'running',inspect:()=>log.push(['inspect']),openPanel:()=>{log.push(['panel']);return opened;},panelLabel:'Answer'});
  same(await both(OriginalQuestion,QuestionToolRow,props(true),[['panel',click('button[class*="_panelButton_"]')],['leading',click('[class*="_leading_"]')]]));
  same(await both(OriginalQuestion,QuestionToolRow,props(false),[['panel toggles',click('button[class*="_panelButton_"]')],['ok',async({update})=>update({state:'ok',askQuestion:card})]]));
  same(await both(OriginalAskCard,AskQuestionCard,()=>({card}),[]));
  same(await both(OriginalBadge,ExitCodeBadge,()=>({label:'Exit 3'}),[]));
});

it('ToolDetails: caption, empty, compact list, groups, locations, Markdown, code and unchanged items',async()=>{
  const model={caption:'Cap',compact:true,items:[
    {title:'Open me',location:{path:'a.ts',line:3},fields:[],badge:{label:'B',tone:'info'},subtitle:'sub',description:'desc'},
    {title:'Changed',fields:[{label:'f',value:'v'}],status:{value:'in_progress',label:'Doing'},previousStatus:'Todo',change:{value:'updated',label:'Updated'},
      lines:['l1','l2'],markdown:'**bold**',groups:[{label:'G',items:[{title:'child',fields:[],status:{value:'pending',label:'Wait'},change:{value:'added',label:'Added'}}]}]},
    {title:'Upd',fields:[],status:{value:'completed',label:'Done'},change:{value:'updated',label:'Updated'}},
    {fields:[],code:{text:'let a = 1',language:'js'}},
  ],unchanged:{label:'Unchanged',items:[{title:'same',fields:[],status:{value:'completed',label:'Done'},change:{value:'removed',label:'Removed'}}]}};
  const props=(framework,log)=>({model,hasInspect:true,t,onOpenFile:(path,options)=>log.push(['open',path,options])});
  same(await both(OriginalDetails,ToolDetails,props,[['open location',click('button[class*="_path_"]')],['toggle group',click('details summary')]]));
  same(await both(OriginalDetails,ToolDetails,()=>({model:{items:[],empty:'Nothing'},t}),[]));
});
