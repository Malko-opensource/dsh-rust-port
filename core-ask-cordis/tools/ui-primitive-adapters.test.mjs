// Checks tools/ui-primitive-adapters.json against the pinned original and the Svelte targets:
// - the table is what tools/ui-primitive-adapters.mjs generates from the TypeScript checker (no hand edits);
// - every declared prop of every component (all union branches) has a mapping, every renderable prop and nested
//   renderable path has a snippet entry, and each Svelte target accepts every declared prop;
// - every Svelte target exists and its named export is present;
// - a consumer generated from each component entry (all props, a snippet per renderable prop) compiles, and so do
//   both Tooltip anchor forms (use:attach on a DOM anchor, attach={attach} on a component anchor).
// Run: node --test tools/ui-primitive-adapters.test.mjs
import assert from 'node:assert/strict';
import {existsSync,readFileSync} from 'node:fs';
import {basename,dirname,join} from 'node:path';
import {test} from 'node:test';
import {fileURLToPath} from 'node:url';
import {compile} from 'svelte/compiler';
import {ORIGINAL,build,extract} from './ui-primitive-adapters.mjs';
import ts from '../node_modules/typescript/lib/typescript.js';

const root=fileURLToPath(new URL('../',import.meta.url));
const tablePath=join(root,'tools/ui-primitive-adapters.json');
const available=existsSync(ORIGINAL+'packages/client/ui-primitives/src/client/index.ts');
const table=JSON.parse(readFileSync(tablePath,'utf8'));
const byName=new Map(table.exports.map(entry=>[entry.export,entry]));
let extracted;
const original=()=>extracted??=extract();

test('the table is generated, not hand-edited',{skip:!available && 'original install missing'},async()=>{
  const fresh=await build({previous:table});
  assert.equal(JSON.stringify(fresh,null,1)+'\n',readFileSync(tablePath,'utf8'),'run node tools/ui-primitive-adapters.mjs');
});

test('every declared prop, renderable prop and nested renderable path is mapped',{skip:!available && 'original install missing'},()=>{
  const {values,types}=original();
  assert.equal(table.exports.length,values.length);
  assert.equal(table.types.length,types.length);
  let props=0,paths=0;
  for(const value of values.filter(v=>v.kind==='component')) {
    const entry=byName.get(value.name);
    assert.ok(entry,value.name);
    const declared=new Set([...Object.keys(value.props),...(value.variants ?? []).flatMap(v=>[...v.required,...v.optional])]);
    for(const name of declared) {
      assert.ok(entry.props?.[name],`${value.name}.${name} has no mapping`);
      assert.equal(typeof entry.props[name].svelte,'string',`${value.name}.${name} has no Svelte name`);
      props++;
      const prop=value.props[name];
      if(prop.renderable) { assert.ok(entry.snippets?.[name],`${value.name}.${name} is renderable but has no snippet entry`); paths++; }
      for(const path of Object.keys(prop.nestedRenderable ?? {})) { assert.ok(entry.snippets?.[path],`${value.name} ${path} has no snippet entry`); paths++; }
    }
    // Props the original declares that are not renderable must not be listed as snippets (an accessible name stays a string).
    for(const path of Object.keys(entry.snippets ?? {})) {
      const head=path.split(/[.[]/)[0];
      const prop=value.props[head];
      if(path===head && prop) assert.ok(prop.renderable || value.name==='Tooltip',`${value.name}.${path} is not renderable in the original`);
    }
    assert.equal(entry.unsupportedProps,undefined,`${value.name}: the Svelte target does not accept ${entry.unsupportedProps}`);
  }
  assert.ok(props>800 && paths>30,`checked ${props} props, ${paths} renderable paths`);
  // Spot checks the review named.
  assert.deepEqual(Object.keys(byName.get('SettingsForm').props).sort(),['children','labels','onDiscard','onSave','state']);
  assert.equal(byName.get('LinkIconRegular').defaults.size,'14');
  assert.equal(byName.get('LinkIconRegular').props.kind.optional,false);
  assert.equal(byName.get('SegmentedTabs').snippets.label,undefined);
  assert.ok(byName.get('SegmentedTabs').snippets['items[].label']);
  assert.ok(byName.get('Menu').snippets['items[].label'] && byName.get('Menu').snippets['items[].icon']);
  assert.ok(byName.get('SettingsValueField').snippets['help.content']);
  assert.deepEqual(byName.get('MarkdownDelegateProvider').snippets.renderCode.params,['fence']);
  assert.deepEqual(byName.get('SearchBlock').variants.map(v=>v.discriminants.kind).sort(),['"matches"','"paths"']);
  // Requiredness per union branch (FileTypeIcon: path required with context optional, or kind required).
  const fileType=byName.get('FileTypeIcon').variants;
  assert.deepEqual(fileType.map(v=>v.required),[['path'],['kind']]);
  assert.ok(fileType[0].optional.includes('context') && !fileType[1].optional.includes('context'));
  for(const value of values.filter(v=>v.variants)) {
    for(const [index,variant] of value.variants.entries()) {
      assert.deepEqual(byName.get(value.name).variants[index].required,variant.required,`${value.name} branch ${index}`);
      assert.deepEqual(byName.get(value.name).variants[index].optional,variant.optional,`${value.name} branch ${index}`);
    }
  }
  // Recursive entries: Menu submenus follow the item rules.
  assert.equal(byName.get('Menu').snippets['items[].submenu'].sameAs,'items');
  // Classes are constructed, not rendered.
  assert.equal(byName.get('SettingsFormModel').kind,'class');
  assert.ok(!table.exports.some(e=>e.kind==='component' && e.props===undefined));
  // ZoomControls' ref is its imperative handle only; ref/key are not advertised as DOM attributes.
  assert.ok(!table.exports.some(e=>e.restProps?.from.some(name=>name==='RefAttributes' || name==='Attributes')));
  assert.match(byName.get('ZoomControls').ref,/imperative/);
});

test('every Svelte target exists and exports the mapped name',()=>{
  for(const entry of [...table.exports,...table.internal]) {
    if(!entry.svelte) continue;
    const file=join(root,entry.svelte.path);
    assert.ok(existsSync(file),entry.svelte.path);
    if(entry.svelte.import==='named' && entry.svelte.name) {
      const source=readFileSync(file,'utf8');
      assert.match(source,new RegExp(`export[^;]*\\b${entry.svelte.name}\\b`),`${entry.svelte.path} does not export ${entry.svelte.name}`);
    }
  }
});

function consumer(entry) {
  const name=entry.export;
  const attributes=[], blocks=[];
  for(const prop of Object.keys(entry.props ?? {})) {
    const snippet=entry.snippets?.[prop];
    if(!snippet) { attributes.push(`${prop}={p[${JSON.stringify(prop)}]}`); continue; }
    if(snippet.kind==='anchor-snippet') blocks.push(`{#snippet ${prop}(${snippet.params.join(', ')})}${snippet.dom}{/snippet}`);
    else blocks.push(`{#snippet ${prop}(${snippet.params.join(', ')})}<span>${prop}</span>{/snippet}`);
  }
  const imported=entry.svelte.import==='default'?`import ${name} from '${entry.svelte.path}';`:`import {${entry.svelte.name} as ${name}} from '${entry.svelte.path}';`;
  return `<script>${imported} let p=$props(); const label='x', ownClick=()=>{}, ownRef={current:null};</script>\n<${name} ${attributes.join(' ')}>${blocks.join('')}</${name}>`;
}

test('consumers generated from the table compile',()=>{
  let compiled=0;
  for(const entry of table.exports) {
    if(entry.kind!=='component' || !entry.svelte) continue;
    const source=consumer(entry);
    assert.doesNotThrow(()=>compile(source,{filename:entry.export+'Consumer.svelte',generate:'client'}),`${entry.export}:\n${source}`);
    compiled++;
  }
  assert.ok(compiled>250,`compiled ${compiled}`);
  const anchor=byName.get('Tooltip').snippets.children;
  // Every ui-primitives component the pinned sources put directly under a Tooltip accepts attach.
  assert.ok(Object.keys(anchor.componentAnchors).includes('MarqueeText'));
  for(const [name,info] of Object.entries(anchor.componentAnchors)) {
    if(info.svelte) assert.equal(info.acceptsAttach,true,`${name} is a Tooltip anchor in ${info.sites[0]} but its port does not accept attach`);
  }
  // A port with a .svelte.d.ts must also declare attach there, or a typed caller cannot pass it.
  const declared=Object.values(anchor.componentAnchors).filter(info=>info.svelte && existsSync(join(root,info.svelte+'.d.ts')));
  assert.ok(declared.some(info=>info.svelte.endsWith('/MarqueeText.svelte')),'MarqueeText.svelte.d.ts is checked');
  for(const info of declared) assert.deepEqual(typecheckAttach(info.svelte),[],info.svelte+'.d.ts must declare attach');
  for(const form of [anchor.dom,anchor.component]) {
    const source=`<script>import Tooltip from 'app/src/primitives/Tooltip.svelte'; import Button from 'app/src/primitives/Button.svelte'; const label='x', ownClick=()=>{}, ownRef={current:null};</script>\n<Tooltip label="Tip">{#snippet children(attach, anchorEvents)}${form}{/snippet}</Tooltip>`;
    assert.doesNotThrow(()=>compile(source,{filename:'TooltipAnchor.svelte',generate:'client'}),source);
  }
  // The review's failure mode: a directive on a component anchor does not compile.
  assert.throws(()=>compile(`<script>import Button from 'x';</script>{#snippet a(attach)}<Button use:attach>x</Button>{/snippet}`,{filename:'Bad.svelte'}),/directive/i);
});

// Type-check a caller that passes a Tooltip anchor action as attach to the port's declared props.
function typecheckAttach(path) {
  const probe=join(root,dirname(path),'__attach_probe.ts');
  const source=`import type {ComponentProps} from 'svelte'; import type {Action} from 'svelte/action';
import Anchor from './${basename(path)}';
declare const attach: Action<HTMLElement>;
export const props: ComponentProps<typeof Anchor> = {attach};`;
  const options={strict:true,noEmit:true,skipLibCheck:true,target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,
    moduleResolution:ts.ModuleResolutionKind.Bundler,lib:['lib.es2022.d.ts','lib.dom.d.ts'],types:[]};
  const host=ts.createCompilerHost(options);
  const {getSourceFile,fileExists,readFile}=host;
  host.fileExists=file=>file===probe || fileExists.call(host,file);
  host.readFile=file=>file===probe?source:readFile.call(host,file);
  host.getSourceFile=(file,language,...rest)=>file===probe?ts.createSourceFile(file,source,language):getSourceFile.call(host,file,language,...rest);
  const program=ts.createProgram([probe],options,host);
  return ts.getPreEmitDiagnostics(program).map(diagnostic=>ts.flattenDiagnosticMessageText(diagnostic.messageText,'\n'));
}
