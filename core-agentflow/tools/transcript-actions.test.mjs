import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {existsSync,readFileSync} from 'node:fs';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import test from 'node:test';
import ts from 'typescript';
import {compile,compileModule} from 'svelte/compiler';
import {actionSources,actionTargets,transcriptActionFiles} from './transcript-actions.mjs';

const url=p=>new URL('../'+p,import.meta.url),read=p=>readFileSync(url(p),'utf8');
const hashes=['d6e58e2604f6edf515ef2a187480a72bac3e3af2','29e5311383fa5d6cba826b6b607d60cb1cc95d1b','8dc2f8331dd4a80c3a7ef5e11f6e55c5ef3bb3e1'];
function originals(){
  return new Map(actionSources.map((p,i)=>{
    const staged=url('upstream/adapters/'+p);
    const bytes=readFileSync(existsSync(staged)||!process.env.DSH_ACTIONS_REFERENCE?staged:join(process.env.DSH_ACTIONS_REFERENCE,p),'utf8');
    assert.equal(createHash('sha1').update('blob '+Buffer.byteLength(bytes)+'\0').update(bytes).digest('hex'),hashes[i]);
    return [p,bytes];
  }));
}
test('replays message actions and both mounted hooks, compiles their Svelte owners, and checks the consumer signature',()=>{
  const output=transcriptActionFiles(originals());
  assert.deepEqual([...output.keys()].sort(),actionSources.flatMap(actionTargets).sort());
  for(const [p,code] of output){
    assert.equal(code,read(p),p);
    for(const generate of ['client','server']){
      if(p.endsWith('.svelte.js'))compileModule(code,{generate,filename:p});
      if(p.endsWith('.svelte'))compile(code,{generate,filename:p});
    }
  }
  compile(read('app/src/SessionTranscript.svelte'),{generate:'client',filename:'SessionTranscript.svelte'});
  const name=fileURLToPath(url('app/src/transcript-actions/type-proof.mts'));
  const text=`import {MessageIconActions,type MessageIconActionsProps} from './index.js';
    import {useCalendarDay} from './use-calendar-day.svelte.js';
    import {useClipboardCopy,type ClipboardCopyState} from './use-clipboard-copy.svelte.js';
    import type {Snippet,ComponentProps} from 'svelte';declare const extra:Snippet;
    declare const t:MessageIconActionsProps['t'];
    const props:ComponentProps<typeof MessageIconActions>={text:'x',time:0,clock:'end',onBranch(){},extraActions:extra,usageAction:extra,t};
    const day:number=useCalendarDay()();const copy:ClipboardCopyState=useClipboardCopy(()=>props.text);copy.onCopy();`;
  const options={noEmit:true,skipLibCheck:true,strict:true,types:['node'],allowImportingTsExtensions:true,
    target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler};
  const host=ts.createCompilerHost(options),get=host.getSourceFile.bind(host);
  host.getSourceFile=(p,...rest)=>p.replaceAll('\\','/')===name.replaceAll('\\','/')?ts.createSourceFile(p,text,options.target,true):get(p,...rest);
  assert.deepEqual(ts.getPreEmitDiagnostics(ts.createProgram([name],options,host)).map(e=>ts.flattenDiagnosticMessageText(e.messageText,' ')),[]);
});
test('rejects replaced hook owners, changed effect lifetimes and untracked callback inputs',()=>{
  const inputs=originals();
  for(const [i,from,to,diagnostic] of [[0,'const day = useCalendarDay()','const day = useCalendarDay(text)',/calendar call/],
    [1,'}, [])','}, [day])',/mount effect/],
    [2,'copyEpoch.current += 1','if (copied) return;copyEpoch.current += 1',/snapshot read/],
    [2,'[copied, text]','[copied]',/missing callback dependency/],
    [2,"from './clipboard.ts'","from './foreign.ts'",/import/]]){
    const path=actionSources[i],bytes=inputs.get(path),changed=bytes.replace(from,to);
    assert.notEqual(bytes,changed);assert.throws(()=>transcriptActionFiles(new Map(inputs).set(path,changed)),diagnostic);
  }
});
