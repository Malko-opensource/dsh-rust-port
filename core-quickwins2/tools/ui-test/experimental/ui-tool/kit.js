// Shared fixtures of the ui-tool parity tests (tools/ui-test/experimental/ui-tool-*.test.js): Tool call blocks in the
// shapes the Chat projection produces (StartedToolCall / PreparingToolCall / ToolResultNode, ui-chat contract), the
// conversation translator over the ORIGINAL dictionaries (ui-conversation locales + common), and owner props for either
// framework (the ORIGINAL React `useDisclosure` hook vs the product Svelte hook; one context-menu binding set over the
// product trigger factory, logging each opened target).
import {useDisclosure as reactDisclosure} from '../../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-chat/src/client/chat/use-disclosure.ts';
import {en} from '../../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-conversation/src/client/locales.ts';
import {en as commonEn} from '../../../../../dsh-rust-port-checks/original-841f76d/packages/client/locale/src/locales/en.ts';
import {useDisclosure as svelteDisclosure} from '../../../../app/src/transcript-reasoning/disclosure.svelte.js';
import {PartialArguments} from '../../../../app/src/client-modules/packages/util/values/src/partial-json.js';
import {createContextMenuBindings} from '../../../../app/src/client-modules/packages/client/ui-context-menu/src/client/trigger.js';
import {createRawSnippet} from 'svelte';
import {fixed,translator} from '../experimental-ui-kit.js';

export const t=translator({...commonEn,...en});
export const SID='s1';

/** A settled call. */
export function result(name,args,{callId='c1',content=[],isError=false,error,meta,subCalls=[]}={}) {
  const argsRaw=typeof args==='string'?args:JSON.stringify(args);
  return {kind:'tool-result',seq:2,time:2000,callId,name,args:PartialArguments.fromText(argsRaw),call:{name,argsRaw},callTime:1000,
    content,isError,...(error===undefined?{}:{error}),...(meta===undefined?{}:{meta}),subCalls};
}
/** A dispatched, running call. */
export function started(name,args,{callId='c1',subCalls=[]}={}) {
  const argsRaw=typeof args==='string'?args:JSON.stringify(args);
  return {phase:'start',args:PartialArguments.fromText(argsRaw),callId,name,argsRaw,turn:1,step:1,time:1000,subCalls};
}
/** A call whose arguments are still streaming. */
export function preparing(name,argsText,{callId='c1'}={}) {
  return {phase:'preparing',args:PartialArguments.fromText(argsText),callId,name,turn:1,step:1,time:1000,subCalls:[]};
}
export const text=value=>[{type:'text',text:value}];

/** The owner phase share of a block. */
export const phaseOf=block=>'kind' in block?{phase:'result',block}:{phase:block.phase,block};

/** Framework-specific owner hooks: disclosure, context menu (logging opened targets), Session list. */
export function hooks(framework,log,{cwd='/work'}={}) {
  const bindings=createContextMenuBindings(target=>log.push(['menu',target]),()=>true);
  return {
    useDisclosure:framework==='react'?reactDisclosure:svelteDisclosure,
    useContextMenu:()=>bindings,
    useSessions:fixed({byId:{[SID]:{id:SID,cwd}}}),
    sessionId:SID,
  };
}

/** Toolview owner props for one block (ToolCallOwnerProps plus the Session share and the locale seat). */
export function owner(block,framework,log,extra={}) {
  return {
    ...hooks(framework,log,extra),
    callId:block.callId,toolName:'kind' in block?block.call?.name??'':block.name,...phaseOf(block),
    cwd:'/work',home:'/home/me',openFile:(path,options)=>log.push(['open',path,options]),
    loadImage:()=>Promise.reject(new Error('not used')),resolveFilePath:path=>'/resolved/'+path,
    inspect:()=>log.push(['inspect']),t,
  };
}

/** Selectors shared by the scenarios. */
export const ROW='[data-disclosure-row]';

/** One element as a React element or a Svelte snippet (an icon or children prop). */
export function markup(framework,React,tag,attributes={},content='') {
  if(framework==='react') return React.createElement(tag,attributes,content||undefined);
  const attrs=Object.entries(attributes).map(([k,v])=>' '+k+'="'+v+'"').join('');
  return createRawSnippet(()=>({render:()=>'<'+tag+attrs+'>'+content+'</'+tag+'>'}));
}

// Result fixtures of the original specs (read-card, search-card, terminal-card, web-card, diff-card .client.spec.tsx).
const sampleLines=[{number:41,text:'export const a = 1'},{number:42,text:'export const b = 2'},{number:43,text:'export const c = 3'}];
export const readSettled=(over={})=>result('read','{"file_path":"src/a.ts","offset":41}',{
  content:text('<path>src/a.ts</path>\n<type>file</type>\n<content>\nexport const a = 1\n</content>'),
  meta:{path:'src/a.ts',offset:41,lines:sampleLines,totalLines:180,lang:'ts'},...over});
export const grepSettled=(over={})=>result('grep','{"pattern":"foo","path":"src"}',{content:text('a.ts\n  Line 12: const foo = 1'),
  meta:{shape:'matches',files:[{path:'a.ts',matches:[{lineNumber:12,line:'const foo = 1'},{lineNumber:40,line:'return foo'}]},
    {path:'b.ts',matches:[{lineNumber:7,line:'foo()'}]}],truncated:false,total:3},...over});
export const globSettled=(over={})=>result('glob','{"pattern":"**/*.ts","path":"src"}',{content:text('src/a.ts\nsrc/b.ts'),
  meta:{shape:'paths',paths:['src/a.ts','src/b.ts'],truncated:false,total:2},...over});
export const bashSettled=(over={})=>result('bash','{"command":"ls -la","description":"List files"}',{content:text('a.ts  b.ts\nc.ts  d.ts\n'),...over});
export const webSearchSettled=(over={})=>result('web_search','{"queries":["deepseek harness"]}',{content:text('search text'),
  meta:{truncated:false,answer:'A short answer.',sources:[{url:'https://example.com/a',title:'Titled',snippet:'excerpt',publishedAt:'2026-07-01'},
    {url:'https://plain.example.org/b'}]},...over});
export const webFetchSettled=(over={})=>result('web_fetch','{"url":"https://example.com/page"}',{content:text('fetch body'),
  meta:{url:'https://example.com/page',statusCode:200,truncated:false},...over});
export const editSettled=(over={})=>result('edit','{"file_path":"notes/demo.txt","old_string":"hello","new_string":"hello fixture"}',{
  content:text('The file notes/demo.txt has been updated successfully.'),meta:{diffs:[{path:'notes/demo.txt',oldText:'hello',newText:'hello fixture'}]},...over});
export const IMAGE_ENVELOPE='<path>shots/card.png</path>\n<type>image</type>\n<content>\nimage/png image, 1496x260 px, 24588 bytes\n</content>';
export const sampleImage={attachmentId:'sha256:fe6d588c8d5a8e93c743d80524b9376634ca1cc262db9e1d21c9e4c18fc856cc',mediaType:'image/png',
  bytes:24588,width:1496,height:260,name:'card.png'};
export const readImageSettled=(over={})=>result('read_image','{"file_path":"shots/card.png"}',{
  content:[{type:'text',text:IMAGE_ENVELOPE},{type:'image',attachment:sampleImage}],meta:{path:'shots/card.png'},...over});
