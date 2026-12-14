import './timing-source.test.mjs';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {existsSync, readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {test} from 'node:test';
import {compile} from 'svelte/compiler';
import ts from 'typescript';
import {firstPassTimedButtons} from '../../../tools/tsx-projections-timed-buttons.mjs';
import {slotCorePath} from '../../../tools/root-slots.mjs';
import {dataView} from '../../../tools/tsx-projections-guarded-views.mjs';
import {namedFunction,popupTree} from '../../../tools/popup-hooks.mjs';
import {trajectoryCellFiles, trajectoryRecordTypes, trajectoryTokenRowsFiles, trajectoryRequestNumbersFiles, trajectoryUsageViewSource,
  trajectoryCellSource, trajectoryRecordSource, trajectoryTableSource} from './source.mjs';

const root = fileURLToPath(new URL('../../../',import.meta.url));
const read = name => readFileSync(resolve(root,name),'utf8');
const hash = value => createHash('sha1').update('blob ' + Buffer.byteLength(value) + '\0').update(value).digest('hex');
function source(file) {
  const candidates = ['upstream/adapters','upstream/client'];
  if (process.env.DSH_PINNED_SOURCE_ROOT) candidates.push(process.env.DSH_PINNED_SOURCE_ROOT);
  return read(candidates.map(folder => resolve(root,folder,file)).find(existsSync));
}

test('all standalone cell exports, record types and table token rows replay from pinned sources', () => {
  for (const [file, pin, lower, size] of [
    [trajectoryCellSource,'a0309217748a4c95d9eb3f42ef6645c7e69bffc5',trajectoryCellFiles,4],
    [trajectoryRecordSource,'36f0f20c1bcea18a232c9f2643059d50cd4477f3',trajectoryRecordTypes,1],
    [trajectoryTableSource,'b3a97ab814d6ca1f60f344a36bbbd07dbb407eaf',trajectoryTokenRowsFiles,5],
    [trajectoryUsageViewSource,'a181062c62563e50325ed7d931ee8e1ce9c483ce',trajectoryRequestNumbersFiles,1],
  ]) {
    const input = source(file);
    assert.equal(hash(input),pin);
    const outputs = lower(input);
    assert.equal(outputs.size,size);
    for (const [target,text] of outputs) {
      assert.equal(read(target),text,target);
      if (target.endsWith('.svelte'))
        for (const generate of ['client','server']) assert.deepEqual(compile(text,{filename:target,generate}).warnings,[]);
    }
  }
  const cell = source(trajectoryCellSource);
  assert.throws(() => trajectoryCellFiles(cell + '\ninitialize();'), /module initialization/);
  assert.throws(() => trajectoryCellFiles(cell.replace('...rest}', '...other}')), /root prop spread/);
  const table = source(trajectoryTableSource);
  assert.throws(() => trajectoryTokenRowsFiles(table.replace("selected.cell.kind === 'message' && (\n                    <TokenRows", "true && (\n                    <TokenRows")), /caller/);
  assert.equal(hash(read('app/src/ported/packages/client/ui-trajectory/src/client/TrajectoryCell.module.css')),'473c35f7ee405c315976fd176da5249f8e59b0f1');
  const ledger = read('app/src/transcript-feedback/TrajectoryLedger.svelte');
  assert.match(ledger,/\{#if selected.kind === 'message'\}\s*<dl class=\{tableCss.overview\}><TokenRows cell=\{selected\} \{t\}/);
  assert.doesNotMatch(ledger,/<TrajectoryCell\b/);
  const request = read('app/src/transcript-feedback/RequestInspection.svelte');
  assert.match(request,/item.value === 'usage'\}\s*<RequestUsagePanel usage=\{selectedUsage\}/);
  assert.match(request,/completeHistory \? trajectoryRequestNumbers\(trajectory,t\)/);
  assert.throws(() => trajectoryTokenRowsFiles(table.replace('const totalInput = inputTotal(usage)','const totalInput = report(usage)')), /local/);
  assert.throws(() => trajectoryTokenRowsFiles(table.replace('const totalInput = inputTotal(usage)','const totalInput = usage.untrackedField')), /local/);
  assert.throws(() => trajectoryTokenRowsFiles(table.replace('t={t} />\n      </section>', 't={x} />\n      </section>')), /child argument/);
});

test('Svelte component, original record types and formatter retain a single public type owner', () => {
  const file = fileURLToPath(new URL('./probe.ts',import.meta.url));
  const code = `
import {TrajectoryCell, formatElapsedSeconds, type AssistantMetricDetail, type TrajectoryCellKind, type TrajectoryCellProps} from './index.js';
import View from './TrajectoryCell.svelte';
import type {ComponentProps} from 'svelte';
import type {TrajectoryCellProps as RecordProps, AssistantMetricDetail as Timing} from '../client-modules/packages/client/ui-trajectory/src/client/trajectory-record.js';
type Equal<A,B> = (<T>() => T extends A ? 1 : 2) extends (<T>() => T extends B ? 1 : 2) ? true : false;
type Assert<T extends true> = T;
type SameCell = Assert<Equal<typeof TrajectoryCell,typeof View>>;
type SameRecord = Assert<Equal<RecordProps,TrajectoryCellProps>>;
type SameMetrics = Assert<Equal<Timing,AssistantMetricDetail>>;
declare const props: ComponentProps<typeof TrajectoryCell>;
const kind: TrajectoryCellKind = props.kind;
const label: string = formatElapsedSeconds(props.timeSeconds, props.t);
const record: RecordProps = {...props,onClick:event => event.currentTarget.focus(),title:'Record',className:'picked'};
props.t('kind.message');
// @ts-expect-error invalid trajectory locale key
props.t('foo.unknown');
// @ts-expect-error invalid record kind
const invalid: RecordProps = {...record,kind:'notice'};
`;
  const opts = {module:ts.ModuleKind.NodeNext,moduleResolution:ts.ModuleResolutionKind.NodeNext,
    target:ts.ScriptTarget.ES2022,lib:['lib.es2022.d.ts','lib.esnext.disposable.d.ts','lib.dom.d.ts','lib.dom.iterable.d.ts'],allowImportingTsExtensions:true,noEmit:true,strict:true,types:[],skipLibCheck:false};
  const host = ts.createCompilerHost(opts), get = host.getSourceFile.bind(host);
  host.getSourceFile = (path,...args) => path === file ? ts.createSourceFile(file,code,opts.target,true) : get(path,...args);
  const diagnostics = ts.getPreEmitDiagnostics(ts.createProgram([file],opts,host));
  assert.deepEqual(diagnostics.map(d => [d.file?.fileName,ts.flattenDiagnosticMessageText(d.messageText,'\n')]),[]);
});


test('guarded data views preserve branch-local calculations for an independent source and reject lifecycle changes', () => {
  const lower = code => {
    const tree=popupTree('reading.tsx',code);
    return dataView(namedFunction(tree,'Reading'),{records:new Map([['data',['count']]]),translate:'text',css:{name:'sheet',path:'./sheet.module.css'}});
  };
  const fragment=`function Reading({data,text}) {
    if (data === undefined) return <p>{text('empty')}</p>;
    const total=data.count ?? 0;
    return <section><h4>{text('total',{value:total})}</h4></section>;
  }`;
  const output=lower(fragment);
  assert.match(output,/\{:else\}\s*\{@const total = data.count \?\? 0\}/);
  assert.doesNotMatch(output,/\$derived\(data.count/);
  assert.throws(()=>lower(fragment.replace('<section>','<p>').replace('</section>','</p>')),/root identity/);
  assert.throws(()=>lower(fragment.replace('data.count ?? 0','other()')),/local/);
  assert.throws(()=>lower(fragment.replace('data.count ?? 0','useState(0)')),/local/);
  assert.throws(()=>lower(fragment.replace("<h4>","<h4 onClick={text}>")),/DOM attribute/);
  assert.throws(()=>lower(fragment.replace("text('total',{value:total})","false")),/text expression/);
});


test('timer feedback requires an owned reset, duration and exact original Clipboard method', () => {
  const table=source(trajectoryTableSource);
  for(const [from,to,reason] of [
    ["clearTimeout(timer)","clearTimeout(other)","timer cleanup"],
    ["}, [state])\n  const title", "}, [])\n  const title","effect dependencies"],
    ["void writeClipboard(text).then","void writeClipboard(label).then","write argument"],
    ["setState(ok ? 'copied' : 'failed')","setState(ok ? translate() : 'failed')","write result"],
  ]){
    const changed=table.replace(from,to);
    assert.notEqual(changed,table);
    assert.throws(()=>trajectoryTokenRowsFiles(changed),new RegExp(reason));
  }
  assert.throws(()=>trajectoryTokenRowsFiles(table+'\nfunction clearTimeout() {}'),/timer owner/);
  const stats='packages/experimental/client-ui-stats/src/client/',file=stats+'StatsTable.tsx',locale=stats+'locales.ts';
  const bytes=read('upstream/tsx-projections/'+file);
  assert.equal(hash(bytes),'7798ca91bfba4a990fac3598e84f8a6b9726e428');
  const env={styles:new Set([stats+'stats.module.css']),sources:new Map([[locale,read('upstream/client/'+locale)]]),
    resolvePath:(p,s)=>s==='./locales.ts'?locale:s==='@deepseek-ai/dsh-client-ui-slots/client'?slotCorePath:undefined};
  const project=(s,opts=env)=>firstPassTimedButtons(file,s,['CopyButton: render lifetime or control flow'],opts);
  const projected=project(bytes).get('CopyButton');
  assert.match(projected.code,/const COPY_FEEDBACK_MS = 1_200;/);
  assert.match(projected.code,/clipboard.writeText\(clipboardValue\)/);
  for(const generate of ['client','server'])assert.deepEqual(compile(projected.code,{filename:projected.target,generate}).warnings,[]);
  assert.equal(project(bytes,{...env,styles:new Set()}).size,0);
  assert.equal(project(bytes,{...env,resolvePath:()=>undefined}).size,0);
  assert.equal(project(bytes.replace('readonly clipboard: Clipboard','readonly clipboard: any')).size,0);
  assert.equal(project(bytes.replace('clearTimeout(timer)','clearTimeout(other)')).size,0);
  const ledger=read('app/src/transcript-feedback/TrajectoryLedger.svelte');
  assert.match(ledger,/\{#if selectedProgram\}<ProgramOutputActions record=\{\{cell:selected\}\} \{t\}/);
  assert.doesNotMatch(read('app/src/transcript-feedback/TrajectoryResult.svelte'),/ProgramOutputActions|InspectorCopyButton/);
});
