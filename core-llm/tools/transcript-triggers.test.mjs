import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {existsSync,readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import test from 'node:test';
import {compile} from 'svelte/compiler';
import ts from 'typescript';
import {triggerProofs,triggerSources,triggerTargets,transcriptTriggerFiles} from './transcript-triggers.mjs';

const url=p=>new URL('../'+p,import.meta.url);
const read=p=>readFileSync(url(p),'utf8');
function sources(){
  return new Map([...triggerSources,...triggerProofs].map((p,i)=>{
    const paths=['adapters','client','style-types'].map(f=>'upstream/'+f+'/'+p);
    const text=read(paths.find(f=>existsSync(url(f))));
    if(i<2)assert.equal(createHash('sha1').update('blob '+Buffer.byteLength(text)+'\0').update(text).digest('hex'),
      ['604b312800144ad093911d7d906df143c57df92c','91208121971073b5cdd728a96386924c3bf6d40e'][i]);
    return [p,text];
  }));
}
test('replays the complete trigger view, named public slot and original durable classification',()=>{
  const outputs=transcriptTriggerFiles(sources());
  assert.deepEqual([...outputs.keys()].sort(),triggerSources.flatMap(triggerTargets).sort());
  for(const [p,bytes] of outputs)assert.equal(bytes,read(p),p);
  for(const file of [...outputs.keys(),'app/src/markdown/Mounted.svelte','app/src/markdown/Nodes.svelte','app/src/SessionTranscript.svelte'])
    if(file.endsWith('.svelte'))for(const generate of ['client','server'])compile(read(file),{filename:file,generate});
  const name=fileURLToPath(url('app/src/transcript-triggers/consumer-proof.mts'));
  const text=`import type {ComponentProps} from 'svelte';
    import {TurnTriggerNodeView} from './index.js';import {messageDefinition} from './message.js';
    type P=ComponentProps<typeof TurnTriggerNodeView>;declare const p:P;
    type Check<T extends true>=T; type IsNode=Check<0 extends 1 & P['node']?false:[P['node']] extends [never]?false:true>;
    const content:readonly unknown[]=p.node.data.content;
    const label:string=p.t('message.trigger.goal');
    const d=messageDefinition.buildViewNode;`;
  const options={noEmit:true,skipLibCheck:true,strict:true,types:['node'],allowImportingTsExtensions:true,
    target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler};
  const host=ts.createCompilerHost(options),get=host.getSourceFile.bind(host);
  host.getSourceFile=(p,...rest)=>p.replaceAll('\\','/')===name.replaceAll('\\','/')?ts.createSourceFile(p,text,options.target,true):get(p,...rest);
  const errors=ts.getPreEmitDiagnostics(ts.createProgram([name],options,host));
  assert.deepEqual(errors.map(e=>ts.flattenDiagnosticMessageText(e.messageText,' ')),[]);
});
test('rejects nonopaque ids, unsupported control owners and new initializer side effects',()=>{
  const src=sources(),path=triggerSources[0],text=src.get(path);
  for(const [from,to,pattern] of [['id={bodyId}','id={bodyId.toString()}',/Nonopaque/],
    ['aria-controls={bodyId}','aria-controls="fixed"',/Unpaired/],
    ['const bodyId = useId()','const bodyId = useId()\n  const other = useId()',/Unsupported mounted useId/],
    ['IconChevronDownOutlineRegular','UnknownRuntimeControl',/Unproven Svelte control/],
    ['continue: IconPlayOutlineRegular','continue: makeIcon()',/trigger icon map/],
    ['const TRIGGER_ICONS:', 'touch();const TRIGGER_ICONS:',/module initialization/]]){
    assert.notEqual(text.replace(from,to),text);
    assert.throws(()=>transcriptTriggerFiles(new Map(src).set(path,text.replace(from,to))),pattern);
  }
});
