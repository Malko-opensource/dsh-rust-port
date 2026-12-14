// Parity of review-page/host-stream.svelte.js (createHostStream) against the original React hook useHostStream: a probe in
// each framework shows the read, and the scenarios of the original tests/host-stream.client.spec.ts are replayed on both,
// comparing the shown read and the log of opened, disposed and aborted streams after every step.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-forge-host-stream.test.js
import {beforeEach,describe,expect,it} from 'vitest';
import {both} from './parity.js';
import {RemoteError} from '../../../app/src/gateway/protocol/index.js';
import SvelteProbe from './HostStreamProbe.svelte';
import SveltePairProbe from './HostStreamPairProbe.svelte';
const O='../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/';
const originals=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/{src/client/review-page/host-stream.ts,tests/review-fixtures.client.ts}');
let useHostStream,fixtures;
beforeEach(async()=>{
  useHostStream=(await originals[O+'src/client/review-page/host-stream.ts']()).useHostStream;
  fixtures=await originals[O+'tests/review-fixtures.client.ts']();
});
function ReactProbe(p) {
  const read=useHostStream(p.open,p.streamKey,p.subscribeReset);
  const kept=p.R.useRef(read).current;
  p.expose(read);
  const shown=value=>p.R.createElement('pre',null,JSON.stringify({frame:value.frame ?? null,stopped:value.stopped}));
  return p.R.createElement(p.R.Fragment,null,shown(read),shown(kept));
}
/** Two reads sharing their reset in one component, as the review page's lists and detail. */
function ReactPairProbe(p) {
  const lists=useHostStream(p.open,p.streamKey,p.subscribeReset);
  const detail=useHostStream(p.open,p.streamKey+' detail',p.subscribeReset);
  p.expose(lists);
  const shown=value=>p.R.createElement('pre',null,JSON.stringify({frame:value.frame ?? null,stopped:value.stopped}));
  return p.R.createElement(p.R.Fragment,null,shown(lists),shown(detail));
}
const sleep=ms=>new Promise(resolve=>setTimeout(resolve,ms));
/** Per framework: the streams opened, the reset listeners, and the latest read. */
const H={};
const props=(initialKey,resetsWhileRegistering=0)=>(framework,log,React)=>{
  // `log` stays reachable after the run, so a test can read what the unmount closed.
  const h={streams:[],resets:new Set(),read:undefined,log,registrations:0};
  H[framework]=h;
  // Stable functions, as the original test passes the same `open` and `subscribeReset` on every render.
  const open=(key,signal)=>{
    const stream=fixtures.fed(key,signal);
    const index=h.streams.push(stream)-1;
    log.push(['open',index,key]);
    const dispose=stream.dispose;
    stream.dispose=()=>{log.push(['dispose',index,signal.aborted]);dispose();};
    return stream;
  };
  // With `resetsWhileRegistering`, the first registrations deliver a reset at once, as a transport that reset while the
  // listener was being added would.
  const subscribeReset=listener=>{
    h.resets.add(listener);log.push('subscribe');
    // The listener is the retry the hook returns.
    if(listener!==h.read?.retry) log.push('another listener');
    if(h.registrations++<resetsWhileRegistering) listener();
    return()=>{log.push('unsubscribe');h.resets.delete(listener);};
  };
  return {open,streamKey:initialKey,subscribeReset,expose:read=>{h.read=read;},R:React};
};
const latest=framework=>H[framework].streams.at(-1);
const flush=async({framework,React})=>{if(framework==='react') await React.act(async()=>{await sleep(0);}); else await sleep(0);};
/** Feed the latest stream, then let its loop take what was fed (the original checks only after such a flush). */
const feed=fn=>async c=>{fn(latest(c.framework),H[c.framework]);await flush(c);};
const retry=async({framework,dispatch})=>{dispatch(()=>H[framework].read.retry());};
const key=value=>async({update})=>update({streamKey:value});
const compare=async(initial,steps,resetsWhileRegistering)=>{const [expected,actual]=await both(ReactProbe,SvelteProbe,props(initial,resetsWhileRegistering),steps);expect(actual).toEqual(expected);return expected;};
/** What happened after the last recorded step, that is, at unmount, in one framework. */
const afterUnmount=(framework,expected)=>H[framework].log.slice(expected.at(-1).log.length);

describe('createHostStream',()=>{
  it('reads nothing without a key',async()=>{
    const expected=await compare(null,[]);
    expect(expected[0].log).toEqual(['subscribe']);
  });
  it('keeps the latest frame and reports a stream the Host ended, keeping its last frame',async()=>{
    await compare('a',[['frames',feed(s=>{s.push(1);s.push(2);})],['flush',flush],['end',feed(s=>s.end())],['flush 2',flush]]);
  });
  it('names the Remote error code of a failed stream, and the message of any other failure',async()=>{
    await compare('a',[['remote',feed(s=>s.fail(new RemoteError('forgePanel/unrecognized-url','no provider serves it',{})))],['flush',flush],
      ['retry',retry],['frame then fail',feed(s=>{s.push(3);s.fail(new Error('socket closed'));})],['flush 2',flush],
      ['retry 2',retry],['string',feed(s=>s.fail('gone'))],['flush 3',flush]]);
  });
  it('closes the open stream for a new key, shows no frame of the old key, and ignores what the closed stream delivers',async()=>{
    await compare('a',[['frame',feed(s=>s.push(1))],['flush',flush],['key b',key('b')],
      ['late',async c=>{H[c.framework].streams[0].push(9);await flush(c);}],['flush 2',flush],['frame b',feed(s=>s.push(5))],['flush 3',flush],
      // With no key, no frame shows; the same key again shows its last frame until the reopened stream delivers one.
      ['no key',key(null)],['b again',key('b')]]);
  });
  it('ignores the end or failure of a stream it closed',async()=>{
    await compare('a',[['key b',key('b')],['no key',key(null)],
      ['late',async c=>{const [first,second]=H[c.framework].streams;first.end();second.fail(new Error('late'));await flush(c);}],['flush',flush]]);
  });
  it('opens the stream again on retry and after a transport reset, keeping the frame of its key',async()=>{
    const expected=await compare('a',[['frame',feed(s=>s.push(1))],['flush',flush],['retry',retry],
      ['reset',async({framework,dispatch})=>{dispatch(()=>{for(const listener of H[framework].resets) listener();});}]]);
    expect(expected.at(-1).log.filter(entry=>entry[0]==='open')).toHaveLength(3);
    // Unmounting disposes the last stream with its signal aborted and unsubscribes once, in both frameworks.
    for(const framework of ['react','svelte']) expect(afterUnmount(framework,expected)).toEqual(['unsubscribe',['dispose',2,true]]);
  });
  it('closes the old stream before subscribing anew when the subscriber and the key change together',async()=>{
    const expected=await compare('a',[['both',async c=>{
      const h=H[c.framework];
      const subscribeReset=listener=>{c.log.push('subscribe 2');if(listener!==h.read?.retry) c.log.push('another listener');return()=>{c.log.push('unsubscribe 2');};};
      c.update({streamKey:'b',subscribeReset});
    }]]);
    expect(expected.at(-1).log).toEqual(['subscribe',['open',0,'a'],'unsubscribe',['dispose',0,true],'subscribe 2',['open',1,'b']]);
  });
  it('closes both streams of a shared reset before opening either, as one commit does',async()=>{
    const [expected,actual]=await both(ReactPairProbe,SveltePairProbe,(framework,log,React)=>{
      const p=props('a')(framework,log,React);
      // Both reads register; the listener check of the single probe does not apply.
      const subscribeReset=listener=>{H[framework].resets.add(listener);log.push('subscribe');return()=>{log.push('unsubscribe');H[framework].resets.delete(listener);};};
      return {...p,subscribeReset};
    },[['reset',async({framework,dispatch})=>{dispatch(()=>{for(const listener of H[framework].resets) listener();});}],['key',key('b')]]);
    expect(actual).toEqual(expected);
    expect(expected[1].log.slice(-4)).toEqual([['dispose',0,true],['dispose',1,true],['open',2,'a'],['open',3,'a detail']]);
  });
  it('registers once when the subscriber delivers resets while registering',async()=>{
    const expected=await compare('a',[['flush',flush]],4);
    expect(expected.at(-1).log.filter(entry=>entry==='subscribe')).toHaveLength(1);
    expect(H.svelte.registrations).toBe(1);
  });
});
