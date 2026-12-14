// Parity: original ui-skill components (React) vs the Svelte port in app/src/skill.
// Replays the cases of the original's skill-row.client.spec.tsx (7), which renders React through @testing-library and
// therefore cannot run against the port in place: each case runs on both frameworks with the same props and steps;
// normalized DOM and the recorded calls must be equal after every step, and the spec's own assertions are checked on
// the port. Also compares SkillReference (no spec of its own renders it) in its interactive and preview forms.
import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {both} from './experimental-ui-kit.js';
import {stubBrowserApis} from './client-ui-voice-input-helpers.js';
import {allByRole,byRole,byText,clickOn,keyOn,run,sameRecords} from './permission-presets-kit.js';
import {SkillRow as OriginalRow} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-skill/src/client/SkillRow.tsx';
import {SkillReference as OriginalReference} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-skill/src/client/SkillReference.tsx';
import {zh as commonZh} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/locale/src/locales/zh.ts';
import {PartialArguments} from '../../../../dsh-rust-port-checks/original-841f76d/packages/util/values/src/index.ts';
import {zh} from '../../../app/src/ported/packages/client/ui-skill/src/client/locales.ts';
import SkillRow from '../../../app/src/skill/SkillRow.svelte';
import SkillReference from '../../../app/src/skill/SkillReference.svelte';

beforeEach(()=>{stubBrowserApis(vi);});
afterEach(()=>{document.body.replaceChildren();vi.unstubAllGlobals();});
const same=records=>sameRecords(expect,records);
const t=(key,params)=>{
  const template=zh[key] ?? commonZh[key] ?? key;
  return params ? template.replace(/\{(\w+)\}/g,(m,name)=>name in params?String(params[name]):m) : template;
};

function settled(over={}) {
  const call=over.call===undefined ? {name:'skill',argsRaw:'{"name":"dsh-manage-issues"}'} : over.call;
  return {
    kind:'tool-result',seq:3,time:3_000,callId:'call-skill',
    name:call?.name ?? '',args:call===null ? PartialArguments.EMPTY : PartialArguments.fromText(call.argsRaw),
    call,callTime:2_000,
    content:[{type:'text',text:'Follow the issue workflow.\nKeep project fields in sync.'}],
    isError:false,subCalls:[],...over,
  };
}
const running=(argsRaw='{"name":"dsh-manage-issues"}')=>({phase:'start',args:PartialArguments.fromText(argsRaw),callId:'call-skill',
  name:'skill',argsRaw,turn:1,step:1,time:2_000,subCalls:[]});
/** The spec's props(); `inspect` (when wanted) logs its calls. */
function props(block,withInspect=false) {
  return (framework,log)=>({
    callId:block.callId,toolName:'skill',
    ...('kind' in block ? {phase:'result',block} : block.phase==='preparing' ? {phase:'preparing',block} : {phase:'start',block}),
    useDisclosure:()=>({expanded:false,setExpanded(){},toggle(){}}),loadImage(){},openFile(){},
    inspect:withInspect ? ()=>{log.push('inspect');} : undefined,t,
  });
}
const text=()=>document.body.textContent;
const tool=()=>document.body.querySelector('[data-tool="skill"]');

it('SkillRow shows preparation without arguments, instructions, or disclosure',async()=>{
  const seen=[];
  same(await both(OriginalRow,SkillRow,props({phase:'preparing',args:PartialArguments.EMPTY,callId:'call-skill',name:'skill',turn:1,step:1,time:1,subCalls:[]}),[
    ['query',run(()=>{seen.push(byText('准备加载技能')!==undefined,tool().querySelector('svg')!==null,allByRole('button').length,document.body.querySelector('pre'));})]]));
  expect(seen).toEqual([true,true,0,null,true,true,0,null]);
});

it('SkillRow renders a compact Bash-shaped summary and discloses the exact instructions',async()=>{
  const row=()=>byRole('button','加载技能dsh-manage-issues');
  const seen=[];
  const [,actual]=same(await both(OriginalRow,SkillRow,props(settled(),true),[
    ['collapsed',run(()=>{seen.push(row().getAttribute('aria-expanded'),tool().getAttribute('data-state'),tool().querySelector('svg').getAttribute('width'),
      document.body.querySelector('[aria-label="说明"]'));})],
    ['expand',clickOn(row)],
    ['expanded',run(()=>{seen.push(row().getAttribute('aria-expanded'),document.body.querySelector('[aria-label="说明"]').textContent,
      text().includes('{"name":"dsh-manage-issues"}'),byRole('button','查看').closest('[data-inspect-scope]')!==null);})],
    ['inspect',clickOn(()=>byRole('button','查看'))],
    ['collapse',clickOn(row)],
    ['collapsed again',run(()=>{seen.push(row().getAttribute('aria-expanded'));})],
  ]));
  expect(seen.slice(seen.length/2)).toEqual(['false','ok','14',null,'true','说明Follow the issue workflow.\nKeep project fields in sync.',false,true,'false']);
  expect(actual.at(-1).log).toEqual(['inspect']);
});

it('SkillRow supports Enter and Space while ignoring unrelated keys',async()=>{
  const seen=[];
  const expanded=()=>seen.push(byRole('button').getAttribute('aria-expanded'));
  same(await both(OriginalRow,SkillRow,props(settled()),[
    ['escape',keyOn('Escape',()=>byRole('button'))],['after escape',run(expanded)],
    ['enter',keyOn('Enter',()=>byRole('button'))],['after enter',run(expanded)],
    ['space',keyOn(' ',()=>byRole('button'))],['after space',run(expanded)],
  ]));
  expect(seen.slice(3)).toEqual(['false','true','false']);
});

it('SkillRow keeps a running call compact and announces its state',async()=>{
  const seen=[];
  same(await both(OriginalRow,SkillRow,props(running()),[['query',run(()=>{
    seen.push(document.body.querySelector('[data-tool="skill"] > div').getAttribute('role'),text().includes('正在加载 skill'),
      text().includes('dsh-manage-issues'),document.body.querySelector('svg[data-icon="dsw-icon-skill-outline-regular"]')!==null);
  })]]));
  expect(seen.slice(4)).toEqual([null,true,true,true]);
});

it('SkillRow uses the first failure line in the summary and exposes the full error',async()=>{
  const row=()=>byRole('button','skill 加载失败加载技能SkillError: missing resource');
  const seen=[];
  same(await both(OriginalRow,SkillRow,props(settled({content:[{type:'text',text:'SkillError: missing resource\nCheck SKILL.md.'}],isError:true,error:{name:'SkillError',code:'missing'}})),[
    ['collapsed',run(()=>{seen.push(tool().getAttribute('data-state'),tool().querySelector('[role="button"] svg')!==null,tool().querySelector('[data-state]'),
      row().textContent.includes('Check SKILL.md.'));})],
    ['expand',clickOn(row)],
    ['output',run(()=>{const output=document.body.querySelector('pre');seen.push(output.textContent,output.getAttribute('data-error'));})],
  ]));
  expect(seen.slice(6)).toEqual(['error',true,null,false,'SkillError: missing resource\nCheck SKILL.md.','true']);
});

it('SkillRow renders stopped, structured, and structured-error durable outcomes',async()=>{
  const seen=[];
  same(await both(OriginalRow,SkillRow,props(settled({error:{name:'InterruptedError',code:'interrupted'}})),[['query',run(()=>{
    seen.push(byText('skill 加载已中止').parentElement.className.includes('stoppedSummary'),tool().querySelector('[role="button"] svg')!==null,tool().querySelector('[data-state]'));
  })]]));
  same(await both(OriginalRow,SkillRow,props(settled({content:[{type:'reasoning',text:'structured instruction note'}]})),[
    ['expand',clickOn(()=>byRole('button'))],['query',run(()=>{seen.push(text().includes('"type": "reasoning"'));})]]));
  same(await both(OriginalRow,SkillRow,props(settled({content:[],isError:true,error:{name:'SkillError',code:'missing'}})),[
    ['expand',clickOn(()=>byRole('button','skill 加载失败加载技能SkillError: missing'))],
    ['query',run(()=>{seen.push([...document.body.querySelectorAll('*')].filter(node=>[...node.childNodes].some(child=>child.nodeType===3&&child.data==='SkillError: missing')).length);})]]));
  expect(seen).toEqual([true,true,null,true,true,null,true,true,2,2]);
});

it('SkillRow falls back to durable args or call id when the skill name is unavailable',async()=>{
  const seen=[];
  for(const [block,expected] of [[running('{"name":\n'),'{"name":'],[running('"raw-name"'),'"raw-name"'],[running('{"name":""}'),'{"name":""}']]) {
    same(await both(OriginalRow,SkillRow,props(block),[['query',run(()=>{seen.push(text().includes(expected));})]]));
  }
  same(await both(OriginalRow,SkillRow,props(settled({call:null,content:[]})),[['query',run(()=>{
    seen.push(text().includes('call-skill'),document.body.querySelector('[role="button"]'),text().includes('正在加载 skill'));})]]));
  expect(seen).toEqual([true,true,true,true,true,true,true,null,false,true,null,false]);
});

it('SkillReference renders an interactive chip that previews its skill, and an inert preview',async()=>{
  const node={id:'skill',start:0,end:17,data:{name:'dsh-manage-issues'}};
  const reference=interactive=>(framework,log)=>({node,raw:'/dsh-manage-issues',interactive,openSkill:name=>{log.push(['openSkill',name]);}});
  const [,actual]=same(await both(OriginalReference,SkillReference,reference(true),[['activate',clickOn(()=>byRole('button','/dsh-manage-issues'))]]));
  expect(actual.at(-1).log).toEqual([['openSkill','dsh-manage-issues']]);
  const [,inert]=same(await both(OriginalReference,SkillReference,reference(false),[['buttons',run(()=>{})]]));
  expect(inert.at(-1).root.length).toBeGreaterThan(0);
});
