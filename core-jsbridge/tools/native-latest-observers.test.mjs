import assert from 'node:assert/strict';
import test from 'node:test';
import {createHash} from 'node:crypto';
import ts from 'typescript';
import {nativeLatestObservers} from './native-latest-observers.mjs';
import {latestObserverProbe,latestObserverReference} from './native-latest-observers-parity.mjs';

const owner='packages/example/src/fresh.ts',client='packages/example/src/index.ts';
const header=`import type {Service,State} from 'example/types';
export type Inspect = () => Promise<State>;
export class Observer implements Service {
  private value:State={kind:'initial',reason:'none'};
  private readonly callbacks=new Set<()=>void>();
  private round=0;
  private closed=false;
  constructor(private readonly inspect: Inspect){}
  read():State { return this.value; }
  add(f:()=>void):()=>void { this.callbacks.add(f);return ()=>{this.callbacks.delete(f)} }
  stop():void { this.closed=true;this.callbacks.clear(); }
  async renew():Promise<void>{
    const id=++this.round;`;
const body=`let result:State;
  try{result=await this.inspect()} catch(problem){result={kind:'error',text:problem instanceof Error?problem.message:String(problem)}}
`;
const caught=`const result=await this.inspect().catch((problem:unknown):State=>({kind:'error',text:problem instanceof Error?problem.message:String(problem)}));`;
const tail=`if(id!==this.round||this.closed)return;
    this.value=result;
    for(const cb of this.callbacks)cb();
  }
}`;
const call="import {Observer as Item} from './fresh.ts'; export function fixture(){return new Item(()=>next())}";
function fixture(source=header+body+tail,reader=call) {
  const sources=new Map([[owner,source],[client,reader]]);
  const hostDeclarations=[...sources].map(([path,s])=>{
    const b=Buffer.from(s),sourceBlob=createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');
    return {path,sourceBlob,project:'packages/example/tsconfig.json',
      declaration:ts.transpileDeclaration(s,{fileName:path,compilerOptions:{target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext}}).outputText};
  });
  return {sources,hostDeclarations};
}
const run=f=>nativeLatestObservers(f.sources,{hostDeclarations:f.hostDeclarations});
test('observer lowering binds true new-expression uses and exact TryAwait/PromiseCatch scheduling',async()=>{
  for(const [input,mode,early] of [[body,'TryAwait',true],[caught,'PromiseCatch',false]]){
    const f=fixture(header+input+tail),out=run(f);
    assert.deepEqual(out.coverage,{classes:1,methods:4,constructionSites:1,complete:0});
    const row={path:owner,...out.modules.get(owner)};
    assert.equal(row.recovery,mode);assert.equal(row.consumers[0].local,'Item');
    assert.equal(f.sources.get(client).slice(row.consumers[0].start,row.consumers[0].end),'new Item(()=>next())');
    assert(row.rust.includes('Recovery::'+mode));assert(row.rust.includes('T_Inspect'));
    const [[,observed]]=await latestObserverReference([row],r=>f.sources.get(r.path));
    assert(observed.includes('first'));assert(!observed.includes('second'));
    assert(observed.includes('reject:same'));assert(observed.includes('late-string'));
    assert(observed.includes(early?'sync:ok':'sync:error'));
    assert(observed.includes(early?'convert:same':'convert:error'));
    assert.deepEqual(observed.find(v=>Array.isArray(v)&&v[0]==='one')[1][0][0],early?'status':'kind');
    assert(latestObserverProbe([row]).includes('::T_Observer'));
  }
});
test('effects, publication and cleanup mutations, native constructor shadowing and declaration drift stay unsupported',()=>{
  const base=header+body+tail;
  for(const s of [base+"\nrun();",base.replace('new Set<','new Other<'),base.replace('!==this.round','===this.round'),
    base.replace('this.closed=true;this.callbacks.clear()','this.callbacks.clear();this.closed=true'),
    base.replace('for(const cb of this.callbacks)','for(const cb of [...this.callbacks])'),
    base.replace('problem.message','String(problem)'),base.replace('State} from','State, Error} from'),
    base.replace('this.value=result;','this.value={...result};'),base.replace('private round=0','private round=1'),
    base.replace('renew():Promise<void>','renew(ignored?: string):Promise<void>')])assert.equal(run(fixture(s)).modules.size,0,s);
  const changed=fixture();changed.hostDeclarations[0].declaration=changed.hostDeclarations[0].declaration.replace('read()', 'stale()');
  assert.equal(run(changed).modules.size,0);
  const stale=fixture();stale.hostDeclarations[0].sourceBlob='stale';assert.throws(()=>run(stale),/Changed observation input/);
  const shadowed=run(fixture(base,call.replace('function fixture()','function fixture(Item:Function)')));
  assert.equal(shadowed.coverage.constructionSites,0);
});
