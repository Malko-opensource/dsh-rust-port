import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {existsSync,readFileSync} from 'node:fs';
import test from 'node:test';
import {compile} from 'svelte/compiler';
import ts from 'typescript';
import {fileURLToPath} from 'node:url';
import {feedbackSources,feedbackTargets,renderClosure,transcriptFeedbackFiles} from './transcript-feedback.mjs';

const read=p=>readFileSync(new URL('../'+p,import.meta.url),'utf8');
const folders=['adapters','client','client','gateway-declarations','client'];
const blobs=['270933a528c0d374d487cce139bb69c5cfe71ec2','4ca63d537566e7f53dbeec3614919c83fab0f327',
  '56c1adc54bca2673d563da9d4313b5fed2ec6d21','0723593d70439cd03f4969d18bc434569ef52bd7',
  '64275e30cfad0e1ce661a98cfca8665aa30c35fc'];
function pinned(){
  return new Map(feedbackSources.map((path,i)=>{
    const adapter='upstream/adapters/'+path;
    const staged=existsSync(new URL('../'+adapter,import.meta.url))?adapter:'upstream/'+folders[i]+'/'+path;
    const raw=read(staged);
    assert.equal(createHash('sha1').update('blob '+Buffer.byteLength(raw)+'\0').update(raw).digest('hex'),blobs[i]);
    return [path,raw];
  }));
}

test('replay both turn status renderers, their assistant anchor and usage dependencies from the pinned source',()=>{
  const outputs=transcriptFeedbackFiles(pinned());
  assert.deepEqual([...outputs.keys()].sort(),feedbackSources.flatMap(feedbackTargets).sort());
  for(const [file,bytes] of outputs)assert.equal(bytes,read(file),file);
  for(const file of ['app/src/SessionTranscript.svelte','app/src/markdown/Nodes.svelte'])
    for(const generate of ['client','server'])compile(read(file),{filename:file,generate});
});
test('pure render closure follows a named helper and rejects new unowned values, effects, hooks and memo comparers',()=>{
  const path='pkg/demo.tsx';
  const code=`import {memo} from 'react';import css from './demo.module.css';
    import {unavailable} from './other.js';
    function name(v){return v.label;}
    function Row({v}){return <div className={css.row}>{name(v)}</div>;}
    export const View=memo(function View({node}){return <Row v={node.data}/>;});
    function Other(){return unavailable();}`;
  assert.match(renderClosure(path,code,['View']),/function name\(v\)/);
  for(const changed of [code.replace('return v.label;', 'return unavailable(v);'),
    code.replace('return v.label;','onRender(v);return v.label;'),
    code.replace('return v.label;','return useFresh(v);'),
    code.replace('function Other()', 'name = unavailable;function Other()'),
    code.replace('<div className=', '<div onClick={name} className='),
    code.replace('}/>;});','}/>;}, equal);'),
    code.replace('={node.data}', '={name(node)}')]){
    assert.notEqual(changed,code);
    assert.throws(()=>renderClosure(path,changed,['View']),/render closure|memo child props/);
  }
});

test('token-meter client has the same single runtime export and the public declaration owners type-check',()=>{
  const barrel='packages/llm/token-meter/src/client.ts';
  const js=ts.transpileModule(read('upstream/client/'+barrel),{compilerOptions:{
    target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,removeComments:true,
  }}).outputText.trim();
  assert.equal(js,"export { deriveTurnTokenUsage } from './turn-usage.ts';");
  const file=fileURLToPath(new URL('../app/src/transcript-feedback/type-proof.mts',import.meta.url));
  const source=`import {deriveTurnTokenUsage,type TurnTokenUsage} from './turn-usage.js';
    import {lastAssistantStreamChunk} from './stream-usage.js';
    import {turnTailDefinition,registerTurnTailConversationNode} from './turn-tail.js';
    declare const events:Parameters<typeof deriveTurnTokenUsage>[0];
    const usage:TurnTokenUsage|undefined=deriveTurnTokenUsage(events);
    const item=lastAssistantStreamChunk([], 'usage');
    const tokens:number|undefined=item?.usage.outputTokens;
    registerTurnTailConversationNode({} as Parameters<typeof registerTurnTailConversationNode>[0]);
    declare const event:Parameters<typeof turnTailDefinition.match>[0];
    const match=turnTailDefinition.match(event);`;
  const options={noEmit:true,skipLibCheck:true,strict:true,types:['node'],allowImportingTsExtensions:true,
    target:ts.ScriptTarget.ESNext,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler};
  const host=ts.createCompilerHost(options),getSource=host.getSourceFile.bind(host);
  host.getSourceFile=(name,...args)=>name.replaceAll('\\','/')===file.replaceAll('\\','/')
    ?ts.createSourceFile(name,source,options.target,true):getSource(name,...args);
  const errors=ts.getPreEmitDiagnostics(ts.createProgram([file],options,host));
  assert.deepEqual(errors.map(e=>ts.flattenDiagnosticMessageText(e.messageText,' ')),[]);
});
