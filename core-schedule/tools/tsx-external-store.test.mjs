import assert from 'node:assert/strict';
import test from 'node:test';
import {execFileSync} from 'node:child_process';
import {readFileSync,writeFileSync,mkdirSync,mkdtempSync,symlinkSync,rmSync,copyFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import ts from 'typescript';
import {compile,compileModule} from 'svelte/compiler';
import {externalStoreCalls,externalStoreRead} from './tsx-external-store.mjs';
import {markdownView,primitiveBase} from './markdown-views.mjs';

test('external snapshots require the pinned hook binding and a supported server reader',()=>{
  const source=`import {useSyncExternalStore as read} from 'react';
    function a(sub,get,ssr){return read(sub,get,ssr)}
    function b(read,sub,get){return read(sub,get,get)}
    function c(sub,get){return read(sub,get,get)}`;
  const ast=ts.createSourceFile('test.tsx',source,ts.ScriptTarget.Latest,true);
  const matches=externalStoreCalls(ast);
  const [different,shadowed,same]=ast.statements.slice(1).map(f=>f.body.statements[0].expression);
  assert.equal(matches(different),true);
  assert.equal(matches(shadowed),false);
  assert.throws(()=>externalStoreRead(different,ast,'cell','frame'),/hydration snapshot/);
  assert.equal(externalStoreRead(same,ast,'cell','frame'),'cell.read(frame, sub, get, get)');
});

test('original external-store snapshots, subscriptions and disposal match in independently mounted clients and on the server',()=>{
  const source=`import {useSyncExternalStore as observe} from 'react';
    export function Fixture({subscribe,snapshot,format}){
      const value=observe(subscribe,snapshot,snapshot);
      return <p>{format(value)}</p>
    }
    export function ClientOnly({subscribe,snapshot,format}){
      const value=observe(subscribe,snapshot);
      return <p>{format(value)}</p>
    }`;
  const generated=markdownView(primitiveBase+'ReadBlock.tsx',source,s=>s);
  assert.match(generated,/\.read\(subscriptionFrame, subscribe, snapshot, snapshot\)/);
  const root=mkdtempSync(join(tmpdir(),'tsx-snapshot-'));
  const write=(p,s)=>{const dest=join(root,p);mkdirSync(dirname(dest),{recursive:true});writeFileSync(dest,s);};
  const read=p=>readFileSync(new URL(p,import.meta.url),'utf8');
  try{
    symlinkSync(fileURLToPath(new URL('../node_modules',import.meta.url)),join(root,'node_modules'),'junction');
    write('package.json','{"type":"module"}');
    write('original.js',ts.transpileModule(source,{fileName:'view.tsx',compilerOptions:{target:ts.ScriptTarget.ES2022,
      module:ts.ModuleKind.ESNext,jsx:ts.JsxEmit.ReactJSX}}).outputText);
    for(const generate of ['client','server']){
      const dir=generate+'/',runtime='external-snapshot.svelte.js',elements='markdown/elements.svelte.js';
      for(const p of [runtime,elements])write(dir+p,compileModule(read('../app/src/'+p),{filename:p,generate}).js.code);
      write(dir+'primitives/control-dom.js',read('../app/src/primitives/control-dom.js'));
      write(dir+'markdown/generated/Fixture.js',generated);
      // The exact generated render function and real commit manager produce
      // the observed scalar. The product's full tree renderer has its own DOM comparison.
      const wrapper=`<script>
        import {untrack} from 'svelte';
        import {renderSubscriptions} from './external-snapshot.svelte.js';
        let {factory,...props}=$props();
        const read=untrack(()=>factory.initialize(props));
        const frame=renderSubscriptions(queue=>read(props,queue));
      </script><p>{frame().props.children}</p>`;
      write(dir+'View.js',compile(wrapper,{filename:'View.svelte',generate}).js.code);
    }
    write('client/mount.js',compileModule(read('./ui-test/mount.svelte.js'),{filename:'mount.svelte.js',generate:'client'}).js.code);
    copyFileSync(fileURLToPath(new URL('./tsx-external-store.fixture.mjs',import.meta.url)),join(root,'probe.mjs'));
    execFileSync(process.execPath,[join(root,'probe.mjs'),'server'],{cwd:root,stdio:'inherit'});
    execFileSync(process.execPath,['--conditions=browser',join(root,'probe.mjs'),'client'],{cwd:root,stdio:'inherit'});
  }finally{rmSync(root,{recursive:true,force:true});}
});
