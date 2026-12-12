import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const O=FACTORY+'/dsh-rust-port-checks/original-841f76d/packages/';
const P = await import(O+'spill/spill-policy/lib/index.js');
const R = await import(O+'spill/spill-policy/src/retention.ts').catch(e=>null);
function run(cap, content, opts={}) {
  const listeners = {}; const warns=[]; const saves=[];
  const store = { async saveText(i){ if (opts.fail) throw new Error('disk full'); saves.push(i); return {locator:`/spill/${i.suggestedName}`, bytes: Buffer.byteLength(i.content), retrievalHint:'Use the stub retrieval path.'} } };
  const ctx = { on(n,f){listeners[n]=f}, get(n){ return n==='spillStore' && !opts.noStore ? store : undefined }, logger:{warn(m){warns.push(m)}} };
  P.apply(ctx, {maxInlineTokens: cap});
  const exec = { callId:'call-big', name: opts.name ?? 'big', arguments:{}, agent: opts.noOwner?undefined:{session:{header:{id:'s1'}, requestHeader(){return undefined}}, options:{}}, parent: opts.parent };
  return listeners['tools/post-execute'](exec, {content, isError:false}, async()=>opts.decision ?? ({kind:'accept'})).then(d=>({decision:d, saves:saves.map(s=>({...s, content: s.content})), warns}));
}
const cases = {
  headTail64: [64, [{type:'text', text:'HEAD'.repeat(200)+'TAIL'.repeat(200)}]],
  tiny4: [4, [{type:'text', text:'xxxxx'}]],
  small1000: [1000, [{type:'text', text:'tiny'}]],
  mixed5: [5, [{type:'text', text:'x'.repeat(100)},{type:'reasoning', text:'why'}]],
  read10: [10, [{type:'text', text:'x'.repeat(1000)}], {name:'read'}],
  nested10: [10, [{type:'text', text:'x'.repeat(1000)}], {parent:'outer'}],
  fail10: [10, [{type:'text', text:'x'.repeat(1000)}], {fail:true}],
  nostore10: [10, [{type:'text', text:'x'.repeat(1000)}], {noStore:true}],
  noowner10: [10, [{type:'text', text:'x'.repeat(1000)}], {noOwner:true}],
  cap8: [8, [{type:'text', text:'x'.repeat(5000)}]],
  replaced64: [64, [{type:'text', text:'tiny'}], {decision:{kind:'accept', content:[{type:'text', text:'z'.repeat(500)}]}}],
  ctx64: [64, [{type:'text', text:'x'.repeat(1000)}], {decision:{kind:'accept', additionalContexts:[{role:'user', id:'u1', content:[{type:'text',text:'note'}], source:{kind:'test'}}]}}],
  value10: [10, [{type:'text', text:'tiny'}], {decision:{kind:'accept', value:[{type:'text', text:'z'.repeat(500)}]}}],
  blocked64: [64, [{type:'text', text:'x'.repeat(1000)}], {decision:{kind:'block', feedback:[{type:'text',text:'no'}]}}],
  multi200: [200, [{type:'text', text:'α'.repeat(700)},{type:'text', text:'B'.repeat(900)+'😀'.repeat(50)}]],
  zero0: [0, [{type:'text', text:'abc'}]],
  surrogate40: [40, [{type:'text', text:'😀'.repeat(300)}]],
};
const out = {};
for (const [k,[cap,content,opts]] of Object.entries(cases)) out[k] = { input: { cap, content, opts: opts ?? {} }, ...(await run(cap, content, opts)) };
console.log(JSON.stringify(out));
