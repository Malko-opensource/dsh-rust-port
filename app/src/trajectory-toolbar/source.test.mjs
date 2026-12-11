import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
import {test} from 'node:test';
import ts from 'typescript';
import {compile} from 'svelte/compiler';
import {trajectoryToolbarFiles, trajectoryToolbarSource} from './source.mjs';

const root = new URL('../../../',import.meta.url);
const read = path => readFileSync(new URL(path,root),'utf8');
const hash = source => createHash('sha1').update('blob ' + Buffer.byteLength(source) + '\0').update(source).digest('hex');
const source = read('upstream/adapters/' + trajectoryToolbarSource);

test('the complete trajectory toolbar and its public entries replay from the pinned TSX', () => {
  assert.equal(hash(source), '2c6a6a8b78b6421d57ed27a5a1fad40aa64671e0');
  assert.equal(hash(read('app/src/ported/packages/client/ui-trajectory/src/client/TrajectoryToolbar.module.css')),
    'ca3465659b952ac36c2f58c7df752348bffa46bb');
  const generated = trajectoryToolbarFiles(source);
  assert.equal(generated.size,4);
  for (const [path, text] of generated) {
    assert.equal(read(path),text);
    if (path.endsWith('.svelte')) {
      for (const generate of ['client','server']) assert.deepEqual(compile(text,{filename:path,generate}).warnings,[]);
    }
  }
  assert.throws(() => trajectoryToolbarFiles(source + '\ninitialize();'),/module initialization/);
  assert.throws(() => trajectoryToolbarFiles(source.replace('type="search"', 'type="checkbox"')),/controlled search/);
  assert.throws(() => trajectoryToolbarFiles(source.replace('import css', 'import "./extra.js";\nimport css')),/import/);
  assert.match(read('app/src/transcript-feedback/TrajectoryLedger.svelte'), /import \{TrajectoryToolbar\} from '..\/trajectory-toolbar\/index.js'/);
});

test('Svelte named and default exports retain the source props and namespace key identity', () => {
  const file = fileURLToPath(new URL('./toolbar-contract.ts',import.meta.url));
  const code = `
import {TrajectoryToolbar, type TrajectoryToolbarProps} from './index.js';
import View from './TrajectoryToolbar.svelte';
import type {ComponentProps} from 'svelte';
type Equal<A,B> = (<T>() => T extends A ? 1 : 2) extends (<T>() => T extends B ? 1 : 2) ? true : false;
type Assert<T extends true> = T;
type Identity = Assert<Equal<typeof View, typeof TrajectoryToolbar>>;
type Public = Assert<Equal<ComponentProps<typeof View>, TrajectoryToolbarProps>>;
declare const props: TrajectoryToolbarProps;
props.t('toolbar.search');
props.onSearchQueryChange('a');
props.onActualDurationChange(false);
// @ts-expect-error Unknown toolbar namespace key
props.t('unregistered.key');
// @ts-expect-error Search takes a string
props.onSearchQueryChange(1);
// @ts-expect-error The action is required
const omitted: TrajectoryToolbarProps = {...props, onToggleAllTurns:undefined};
`;
  const options = {module:ts.ModuleKind.NodeNext, moduleResolution:ts.ModuleResolutionKind.NodeNext,
    target:ts.ScriptTarget.ES2022,allowImportingTsExtensions:true,noEmit:true,strict:true,types:[],skipLibCheck:false};
  const host = ts.createCompilerHost(options), getFile = host.getSourceFile.bind(host);
  host.getSourceFile = (path,...args) => path === file ? ts.createSourceFile(file,code, options.target,true) : getFile(path,...args);
  const diagnostics = ts.getPreEmitDiagnostics(ts.createProgram([file],options,host));
  assert.deepEqual(diagnostics.map(d => ts.flattenDiagnosticMessageText(d.messageText,'\n')),[]);
});
