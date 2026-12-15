// Parity cases for the tool-card blocks (TerminalBlock, CommandText, DiffBlock, SearchBlock, WebBlock); same shape
// as primitives-parity-cases.js. Labels mirror the original suite's tests/labels.client.ts.
import {ORIGINAL_ROOT} from '../sibling-repos.mjs';
import {el,port} from './primitives-parity-helpers.js';

const markdownLabels={code:{copyLabel:'复制',copiedLabel:'复制成功'},footnotes:'Footnotes'};
const diffBlockLabels={codeLabel:'代码块',wrapLabel:'自动换行',unwrapLabel:'取消自动换行',copy:'复制',copied:'复制成功',
  collapseAria:'收起差异',expandAria:h=>`展开其余 ${h} 行差异`,collapse:'收起',expand:h=>`… 其余 ${h} 行`};
const searchBlockLabels={
  pathsSummary:(s,t,tr)=>tr?`显示 ${s} / 共 ${t} 个路径`:`${s} 个路径`,
  matchesSummary:(s,t,f,tr)=>tr?`显示 ${s} / 共 ${t} 处匹配 · ${f} 个文件`:`${s} 处匹配 · ${f} 个文件`,
  copy:'复制',copied:'复制成功',noResults:'无结果',collapseAria:'收起结果',expandAria:h=>`展开其余 ${h} 行结果`,
  collapse:'收起',expand:h=>`… 其余 ${h} 行`};
const terminalBlockLabels={commandLine:l=>`命令第 ${l} 行`,signal:s=>`信号 ${s}`,exitCode:c=>`退出码 ${c}`,noExitCode:'未正常退出',
  running:'运行中',failed:'失败',done:'已完成',copy:'复制',copied:'复制成功',noOutput:'无输出',collapseAria:'收起输出',collapse:'收起',
  expandAria:h=>`展开其余 ${h} 行输出`,expand:h=>`… 其余 ${h} 行`};
const webBlockLabels={noResults:'未找到结果',sourcesTruncated:'来源列表已截断',http:'HTTP',contentTruncated:'内容已截断',markdown:markdownLabels};

const tick=()=>new Promise(resolve=>setTimeout(resolve,0));
const settle=async({framework,dispatch})=>{
  if(framework==='react') { const {act}=(await import(/* @vite-ignore */ORIGINAL_ROOT+'/packages/client/ui-primitives/node_modules/react/index.js')).default; await act(async()=>{await tick();}); }
  else { await tick(); dispatch(()=>{}); }
};
// Clicks the selector with an accepting clipboard that records the written text.
const copyClick=selector=>async(context)=>{
  Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:async text=>{context.log.push('clipboard:'+text);}}});
  try {
    context.dispatch(()=>context.query(selector).click());
    await settle(context);
  } finally { delete navigator.clipboard; }
};
const clickAt=(selector,index=0)=>async({dispatch})=>{dispatch(()=>document.body.querySelectorAll(selector)[index].click());};
const secondaryClickAt=(selector,index=0)=>async({dispatch})=>{
  dispatch(()=>document.body.querySelectorAll(selector)[index].dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true,button:2})));};

const E='\u001b';
const longOutput=Array.from({length:30},(_,i)=>i%5===0?`${E}[3${i%8}mline ${i}${E}[0m`:`line ${i}`).join('\n')+'\n';
const terminal=(label,extra,steps=[])=>({name:'TerminalBlock '+label,original:'TerminalBlock.tsx',port:port('TerminalBlock'),
  props:()=>({command:'npm test',labels:terminalBlockLabels,...extra}),steps});

const oldText=Array.from({length:40},(_,i)=>`row ${i}`).join('\n')+'\n';
const newText=oldText.replace('row 3\n','row three\n').replace('row 30\n','row thirty\nrow 30b\n');
const files=[
  {path:'src/a.ts',matches:Array.from({length:8},(_,i)=>({lineNumber:i+1,line:`match ${i}`}))},
  {path:'src/b.ts',matches:Array.from({length:14},(_,i)=>({lineNumber:i*3+2,line:`hit ${i}`}))},
];

// Text-length layout for [data-command-text] spans: 10px per character in a 100px box.
function commandTextLayout() {
  if(HTMLElement.prototype.__commandTextLayout) return;
  const scroll=Object.getOwnPropertyDescriptor(Element.prototype,'scrollWidth');
  const client=Object.getOwnPropertyDescriptor(Element.prototype,'clientWidth');
  Object.defineProperty(HTMLElement.prototype,'__commandTextLayout',{value:true});
  Object.defineProperty(HTMLElement.prototype,'scrollWidth',{configurable:true,get(){return this.hasAttribute('data-command-text')?this.textContent.length*10:scroll.get.call(this);}});
  Object.defineProperty(HTMLElement.prototype,'clientWidth',{configurable:true,get(){return this.hasAttribute('data-command-text')?100:client.get.call(this);}});
}
export const blockCases=[
  // CommandText
  {name:'CommandText fits',original:'CommandText.tsx',port:port('CommandText'),props:()=>({text:'ls -la',label:'command',className:'own'})},
  // Overflow is measured after the new text is in the DOM: a short command replaced by a long one becomes a
  // focusable, labelled scrollport in the same update (jsdom has no layout: widths come from the text length).
  {name:'CommandText grows',original:'CommandText.tsx',port:port('CommandText'),
    props:()=>{commandTextLayout();return {text:'ls',label:'command'};},
    steps:[['long text',async({update})=>{update({text:'find . -name "*.ts" -exec grep -n TODO {} +'});}],['short again',async({update})=>{update({text:'pwd'});}]]},
  // TerminalBlock
  terminal('clean exit with cwd and home',{cwd:'/home/u',home:'/home/u/',output:'ok\n',exitCode:0},[['copy',copyClick('button')]]),
  terminal('cwd segment and non-zero exit',{cwd:'C:\\work\\repo\\',output:`${E}[1;31merror${E}[0m: failed\n\nmore`,exitCode:2,className:'own'}),
  terminal('signal and multi-line command',{command:'cd x\nmake\n',signal:'SIGKILL',output:''}),
  terminal('null exit code without dot',{exitCode:null,output:'x',runStateDot:false}),
  terminal('running banner only',{running:true}),
  terminal('running with output',{running:true,output:'progress 10%\r50%\n'}),
  terminal('background launch with copyText',{background:true,running:false,output:'started',copyText:'npm test &'}),
  terminal('background running',{background:true,running:true}),
  terminal('escape-only output is empty',{output:`${E}[0m${E}]0;title\u0007\n`,exitCode:0}),
  terminal('capped output expand and collapse',{output:longOutput,exitCode:0,maxLines:6},
    [['expand',clickAt('button[aria-expanded]')],['collapse',clickAt('button[aria-expanded]')]]),
  terminal('uncapped Infinity',{output:longOutput,maxLines:Infinity}),
  // DiffBlock
  // An empty diffs list renders nothing in both; the harness requires a rendered original, so it is not a case.
  {name:'DiffBlock create, edit, same-path fragments and fold',original:'DiffBlock.tsx',port:port('DiffBlock'),
    props:()=>({diffs:[{path:'new.ts',oldText:null,newText:'a\nb\n'},{path:'src/x.ts',oldText,newText},{path:'src/x.ts',oldText:'q\n',newText:''}],
      labels:diffBlockLabels,maxLines:10,className:'own'}),
    steps:[['expand',clickAt('[data-diff] button[aria-expanded]')],['wrap',clickAt('button[aria-pressed]')],['copy',copyClick('button[aria-label="复制"]')],
      ['collapse',clickAt('[data-diff] button[aria-expanded]')]]},
  // A secondary click on the fold toggle (FoldToggle) expands nothing; a primary click still does.
  {name:'DiffBlock fold secondary click',original:'DiffBlock.tsx',port:port('DiffBlock'),
    props:()=>({diffs:[{path:'src/x.ts',oldText,newText}],labels:diffBlockLabels,maxLines:10}),
    steps:[['secondary click',secondaryClickAt('[data-diff] button[aria-expanded]')],['primary click',clickAt('[data-diff] button[aria-expanded]')]]},
  {name:'DiffBlock mixed languages, default cap',original:'DiffBlock.tsx',port:port('DiffBlock'),
    props:()=>({diffs:[{path:'a.py',oldText:'x = 1\n',newText:'x = 2\n'},{path:'b.rs',oldText:'',newText:'fn main() {}'}],labels:diffBlockLabels})},
  // SearchBlock
  {name:'SearchBlock matches capped with tail header',original:'SearchBlock.tsx',port:port('SearchBlock'),
    props:()=>({kind:'matches',files,truncated:true,total:40,labels:searchBlockLabels,maxLines:8,className:'own'}),
    steps:[['collapse file',clickAt('button[aria-expanded="true"]',0)],['expand',clickAt('button[aria-label^="展开其余"]')],
      ['reopen file',clickAt('button[aria-expanded="false"]',0)],['copy',copyClick('button:not([aria-expanded])')]]},
  {name:'SearchBlock paths',original:'SearchBlock.tsx',port:port('SearchBlock'),
    props:()=>({kind:'paths',paths:['a','b/c','d'],truncated:false,total:3,labels:searchBlockLabels})},
  {name:'SearchBlock empty',original:'SearchBlock.tsx',port:port('SearchBlock'),
    props:()=>({kind:'paths',paths:[],truncated:false,total:0,labels:searchBlockLabels})},
  // WebBlock
  {name:'WebBlock search with answer and sources',original:'WebBlock.tsx',port:port('WebBlock'),
    props:()=>({kind:'search',answer:'The **answer** is `here`.\n\n- one\n- two',labels:webBlockLabels,truncated:true,className:'own',
      sources:[{url:'https://example.com/a',title:'Example A',snippet:'snip',publishedAt:'2024-01-01'},{url:'http://plain.test/x'},
        {url:'javascript:alert(1)',title:''},{url:'not a url',snippet:''}]})},
  {name:'WebBlock search empty',original:'WebBlock.tsx',port:port('WebBlock'),
    props:()=>({kind:'search',labels:webBlockLabels,sources:[],truncated:false})},
  {name:'WebBlock fetch',original:'WebBlock.tsx',port:port('WebBlock'),
    props:()=>({kind:'fetch',labels:webBlockLabels,url:'https://github.com/x/y',statusCode:200,truncated:true})},
  {name:'WebBlock fetch unsafe url',original:'WebBlock.tsx',port:port('WebBlock'),
    props:()=>({kind:'fetch',labels:webBlockLabels,url:'file:///etc/passwd',statusCode:404,truncated:false})},
];
