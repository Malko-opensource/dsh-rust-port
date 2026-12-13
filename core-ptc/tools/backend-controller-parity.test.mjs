import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {mkdtemp,readFile,writeFile,rm} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';
import test from 'node:test';
import ts from 'typescript';
const root=fileURLToPath(new URL('../',import.meta.url));

async function original(dir) {
  for (const [name,hash] of [['startup-error','9c7c4c1d0823d1a66c5c4722e1412829c023311b'],
    ['backend-controller','3e85b868eac55f6f73b5aa429c36371adde7c561']]) {
    const bytes=await readFile(join(root,'upstream/adapters/apps/desktop/src',name+'.ts'));
    assert.equal(createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex'),hash);
    const output=ts.transpileModule(bytes.toString(),{compilerOptions:{
      target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText;
    await writeFile(join(dir,name+'.mjs'),output.replace("'./startup-error.ts'","'./startup-error.mjs'"));
  }
  return (await import(pathToFileURL(join(dir,'backend-controller.mjs')).href)).DesktopBackendController;
}
function gate() {
  let resolve,reject;
  const promise=new Promise((a,b)=>{resolve=a;reject=b;});
  return {promise,resolve,reject};
}
function fixture(Controller) {
  const started=gate(),ready=gate(),stopping=gate(),exited=gate();
  const events=[],callbacks=[];
  let starts=0,stops=0,prepares=0;
  const host={start(){starts++;started.resolve();return ready.promise;},stop(){stops++;stopping.resolve();return exited.promise;}};
  const owner=new Controller(f=>{callbacks.push(f);return host;},s=>events.push(s.phase==='error'?'error:'+s.message:s.phase));
  return {owner,host,started,ready,stopping,exited,start:()=>owner.start(async()=>{prepares++;}),
    fail:(i,e)=>callbacks[i](e),prepares:()=>prepares,events,
    facts:checks=>({events:[...events],creates:callbacks.length,starts,stops,prepares,checks})};
}
async function rejected(promise) {
  try {await promise;}catch(e){return e;}
  throw Error('expected rejection');
}
async function traces(Controller) {
  const create=()=>fixture(Controller),out={};
  {
    const f=create(),first=f.start(),shared=first===f.start();await f.started.promise;
    const absent=f.owner.host===undefined;f.ready.resolve();await first;const ready=f.owner.host===f.host;
    await f.start();f.exited.resolve();await f.owner.close();out.shared=f.facts([shared,absent,ready]);
  }
  {
    const f=create(),preparing=gate(),prepared=gate();
    const start=f.owner.start(async()=>{preparing.resolve();await prepared.promise;});
    await preparing.promise;const close=f.owner.close(),closed=(await rejected(f.start())).message;
    prepared.resolve();await start;await close;out.closePrepare=f.facts([closed]);
  }
  {
    const f=create(),start=f.start();await f.started.promise;const close=f.owner.close(),shared=close===f.owner.close();
    await f.stopping.promise;const err=Error('stopped');f.ready.reject(err);f.exited.resolve();
    const identity=await rejected(start)===err;await close;out.closeChild=f.facts([shared,identity,f.owner.host===undefined]);
  }
  {
    const f=create(),invalid=Error('invalid profile');
    const err=await rejected(f.owner.start(async()=>{throw invalid;})),actual=f.owner.state.failure===invalid;
    f.ready.resolve();await f.start();f.exited.resolve();await f.owner.close();out.prepareFailure=f.facts([err===invalid,actual]);
  }
  {
    const f=create(),start=f.start();await f.started.promise;const err=Error('plugin failed');f.ready.reject(err);
    await f.stopping.promise;f.exited.resolve();const result=await rejected(start);await f.owner.close();out.startupFailure=f.facts([result===err]);
  }
  {
    const f=create();f.ready.resolve();await f.start();f.fail(0,Error('transport failed'));const absent=f.owner.host===undefined;
    await f.stopping.promise;const retry=f.start();await Promise.resolve();const before=f.prepares();
    f.exited.resolve();await retry;f.fail(0,Error('late previous child'));const ready=f.owner.host!==undefined;
    await f.owner.close();out.cleanupBeforeRetry=f.facts([absent,before,ready]);
  }
  {
    const f=create(),start=f.start();await f.started.promise;const err=Error('immediate failure');f.ready.resolve();f.fail(0,err);
    await f.stopping.promise;f.exited.resolve();out.failureAtReadiness=f.facts([await rejected(start)===err]);
  }
  {
    const f=create();f.ready.resolve();await f.start();const stop=f.owner.stop(),shared=stop===f.owner.stop();
    await f.stopping.promise;f.fail(0,Error('stopped'));const err=await rejected(f.start());
    f.exited.resolve();await stop;await f.start();await f.owner.close();out.intentionalStop=f.facts([shared,err.message]);
  }
  {
    const f=create();f.ready.resolve();await f.start();f.fail(0,Error('fatal'));await f.stopping.promise;
    const err=Error('child did not exit'),retry=f.start();f.exited.reject(err);
    const r1=await rejected(retry),r2=await rejected(f.start()),r3=await rejected(f.owner.close());
    out.stickyCleanup=f.facts([r1===err,r2===err,r3===err]);
  }
  for (const same of [false,true]) {
    const f=create(),start=f.start();await f.started.promise;const first=Error('failed'),second=same?first:Error('failed');
    f.ready.reject(first);await f.stopping.promise;f.exited.reject(second);const result=await rejected(start);
    out[same?'sameError':'distinctErrors']=f.facts([result===first,f.owner.state.message]);
  }
  {
    const f=create();void f.start();await f.started.promise;f.ready.resolve();await f.start();const ready=f.owner.host!==undefined;
    f.fail(0,Error('fatal'));await f.stopping.promise;f.exited.reject(Error('teardown'));
    while(f.events.length<4) await new Promise(resolve=>setImmediate(resolve));
    const failure=await rejected(f.owner.close());out.hotReadyFailure=f.facts([ready,failure.message]);
  }
  {
    const f=create(),invalid={toString:true};
    const result=await rejected(f.owner.start(async()=>{throw invalid;}));
    out.badProjection=f.facts([result.message,f.owner.state.phase,result===invalid]);
  }
  return out;
}
test('Windows desktop backend lifecycle matches the pinned controller for delayed preparation, readiness, failure, cleanup and teardown',
  {skip:process.platform!=='win32',timeout:240000},async()=>{
    const dir=await mkdtemp(join(tmpdir(),'desktop-backend-controller-'));
    try {
      const controller=await original(dir);
      const expected=await traces(controller);
      const native=spawnSync('cargo',['run','--quiet','--locked','--manifest-path','runtime/Cargo.toml','--example','backend_controller_parity'],
        {cwd:root,encoding:'utf8',timeout:180000});
      assert.equal(native.status,0,native.stderr||native.error?.message);
      assert.deepEqual(JSON.parse(native.stdout),expected);
    } finally {await rm(dir,{recursive:true,force:true});}
  });
