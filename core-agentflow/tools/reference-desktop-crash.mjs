import assert from 'node:assert/strict';
import * as files from 'node:fs/promises';
import * as path from 'node:path';
import {tmpdir} from 'node:os';
import * as util from 'node:util';
import {pinnedCommonJs} from './reference-ts.mjs';
import {crashReportPath} from './crash-report.mjs';

export async function compareDesktopCrash(manifest, run) {
  const imports = new Map([['node:fs/promises',()=>files],['node:path',()=>path],['node:util',()=>util]]);
  const original = pinnedCommonJs(manifest, new Map(), imports)(crashReportPath);
  const root = await files.mkdtemp(path.join(tmpdir(),'desktop-crash-'));
  const cases = [], expected = [], checks = [];
  function add(input, result) { cases.push(input); expected.push(result); }
  try {
    for (const limit of [0,8,20,64*1024]) {
      const lines = ['', '가나다', '🖥 a', 'e'.repeat(32), '', 'last'];
      const tail = new original.RendererConsoleTail(limit);
      add({kind:'console',limit,lines},lines.map(line => {tail.push(line); return tail.snapshot();}));
    }
    const time = new Date('2026-09-22T10:30:00.123Z');
    const app = { name:'Atlas', version:'1.2.3', platform:'win32', arch:'x64', electron:'Tauri fixture',node:'Rust fixture',locale:'ko' };
    for (const source of ['host','web-boot','renderer','main']) {
      const targetDir = path.join(root,'native',source), referenceDir = path.join(root,'original',source);
      const cause = Object.assign(new Error('open failure'), {code:'ENOENT',path:'C:\\자료\\ß.txt'});
      const error = new Error(source === 'main' ? '😀'.repeat(151000) : 'fatal '+source,{cause});
      const console = source === 'main' ? [] : ['asset.js:12 첫 줄', 'asset.js:14 마지막 줄'];
      const host = source === 'host' ? 'native startup log\n    backend' : undefined;
      const planned = source !== 'main', phase = source === 'renderer' ? 'running' : 'startup';
      const input = {time, app, error, hostDiagnostic:host,source,phase,rendererConsole:console,operationHistoryPlanned:planned};
      const saved = await original.writeCrashReport(referenceDir, input);
      assert.ok(saved);
      const name = original.crashReportFileName(time, source);
      const test = {kind:'report',dir:targetDir,time:time.toISOString(),pid:process.pid,source,phase,host,console,planned,
        diagnostic:util.inspect(error,{depth:6,maxStringLength:64*1024,maxArrayLength:100,breakLength:120})};
      add(test,{name,saved:true});
      // The owner must never overwrite the first diagnostic at the same instant and source.
      add({...test,diagnostic:'collision'}, {name,saved:false});
      checks.push(async () => {
        const src = (await files.readFile(saved,'utf8')).replace('\nelectron: ','\nshell: ').replace('\nnode: ','\nruntime: ');
        assert.equal(await files.readFile(path.join(targetDir,name),'utf8'),src);
      });
    }
    const target = path.join(root,'native','prune'), reference = path.join(root,'original','prune');
    for (const folder of [target, reference]) {
      await files.mkdir(folder,{recursive:true});
      for (const [name, content] of [['crash-notes.log','foreign'],['crash-2026-09-22T10-30-00-123Z-web.log','unknown']])
        await files.writeFile(path.join(folder,name),content);
      for (let n=0; n<14; n++) await files.writeFile(path.join(folder,original.crashReportFileName(new Date(time.getTime()+n),'main')),String(n));
    }
    await original.pruneCrashReports(reference,3);
    add({kind:'prune',dir:target,retained:3},true);
    add({kind:'prune',dir:path.join(root,'missing'),retained:0},true);
    checks.push(async()=>assert.deepEqual((await files.readdir(target)).sort(),(await files.readdir(reference)).sort()));
    assert.deepEqual(run(cases),expected);
    for(const check of checks) await check();
    return {consoleBudgets:4,reportSources:4,exclusiveCollisionCases:4,pruneCases:2};
  } finally { await files.rm(root,{recursive:true,force:true}); }
}
