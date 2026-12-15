import assert from 'node:assert/strict';
import test from 'node:test';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {compile} from 'svelte/compiler';
import ts from 'typescript';
import {fileURLToPath} from 'node:url';
import {markdownTarget,markdownView} from './markdown-views.mjs';
import {transcriptPromptFiles,promptInspectionPath,promptTextPath,promptRowPath} from './transcript-prompt.mjs';

const blobs=new Map([
  [promptInspectionPath,'3a632d1c40cedf82c065fb60340b7c8d4c2e374a'],
  [promptTextPath,'f43cb09c778c258c4f792834340ca61643e3edd3'],
  [promptRowPath,'86cce1df5b0d107a080e415acd36047a34221c86'],
]);
const read=p=>readFileSync(new URL('../'+p,import.meta.url),'utf8');
const original=()=>new Map([...blobs].map(([p,sha])=>{
  const code=read('upstream/adapters/'+p);
  assert.equal(createHash('sha1').update('blob '+Buffer.byteLength(code)+'\0').update(code).digest('hex'),sha,p);
  return [p,code];
}));
const noPackage=id=>{throw Error('Unexpected package '+id);};

test('replay the entire prompt inspector and both exported Svelte prompt views from the pinned sources',()=>{
  const sources=original(),outputs=transcriptPromptFiles(sources);
  outputs.set(markdownTarget(promptRowPath),markdownView(promptRowPath,sources.get(promptRowPath),noPackage));
  for(const [target,bytes] of outputs){
    assert.equal(bytes,read(target),target);
    if(target.endsWith('.svelte'))for(const generate of ['client','server'])compile(bytes,{filename:target,generate});
  }
});
test('memo projection only unwraps direct component forwarding without a comparer or additional work',()=>{
  const source=original().get(promptRowPath);
  for(const invalid of [source.replace('memo(function SystemPromptNodeView','memo(function Changed'),
    source.replace('return <SystemPromptRow text=', 'effect();return <SystemPromptRow text='),
    source.replace('text={node.data.text}','text={touch(node)}'),
    source.replace(/\}\)\s*$/, '}, customCompare)')]){
    assert.throws(()=>markdownView(promptRowPath,invalid,noPackage),/Unproven memo/);
  }
});


test('the public Svelte prompt consumers keep the registered Chat node and source section types',()=>{
  const probe=fileURLToPath(new URL('../app/src/transcript-prompts/type-proof.mts',import.meta.url));
  const code=`import type {ComponentProps} from 'svelte';
import {SystemPromptRow,SystemPromptNodeView,type SystemPromptRowProps} from './index.js';
import {inspectSystemPrompt,type SystemPromptState} from './inspection.js';
import {extractTextContent} from './text.js';
type Check<T extends true> = T;
type Node = ComponentProps<typeof SystemPromptNodeView>['node'];
type Known = Check<0 extends (1 & Node) ? false : [Node] extends [never] ? false : true>;
declare const view:ComponentProps<typeof SystemPromptNodeView>;
const title:string=view.node.data.text;
const valid:SystemPromptRowProps={text:title,t:view.t,message:view.node.data.message};
const row:ComponentProps<typeof SystemPromptRow>=valid;
const state:SystemPromptState=inspectSystemPrompt(undefined,{} as Parameters<typeof inspectSystemPrompt>[1]);
const text:string=extractTextContent([{type:'text',text:title}]);`;
  const options={noEmit:true,skipLibCheck:true,strict:true,types:['node'],allowImportingTsExtensions:true,
    target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler};
  const host=ts.createCompilerHost(options),read=host.getSourceFile.bind(host);
  const normalized=ts.sys.resolvePath(probe);
  host.getSourceFile=(path,...args)=>ts.sys.resolvePath(path)===normalized?
    ts.createSourceFile(path,code,options.target,true):read(path,...args);
  const diagnostics=ts.getPreEmitDiagnostics(ts.createProgram([probe],options,host));
  assert.deepEqual(diagnostics.map(d=>ts.flattenDiagnosticMessageText(d.messageText,' ')),[]);
});
