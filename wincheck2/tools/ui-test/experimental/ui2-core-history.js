// Session history records for the ui2-core desktop and registration tests, in the Host page shape the transcript
// reads (as tools/ui-test/transcript-feedback.test.js builds them), and the Tauri IPC mock that serves them.
import {RemoteError} from '../../../app/src/gateway/protocol/index.js';

export const at=(seq,type,data,extra={})=>({type:'event',event:{seq,time:1700000000000+seq,type,data,...extra}});
const model={kind:'model',provider:'fixture',model:'model'};

/** One completed Turn: user prompt, one assistant reply (optional reasoning), Turn end. Uses seqs base..base+6. */
export function completedTurn(turn,base,{prompt='Question '+turn,reply='Answer '+turn,reasoning,content:blocks}={}) {
  const content=blocks ?? [...(reasoning===undefined?[]:[{type:'reasoning',text:reasoning}]),{type:'text',text:reply}];
  return [at(base,'turn/start',{turn}),
    at(base+1,'user/message',{id:'u'+turn,source:{kind:'user'},content:[{type:'text',text:prompt}]},{surfaceOp:'append'}),
    at(base+2,'step/start',{turn,step:1}),
    at(base+3,'assistant/message',{turn,step:1,stream:[],message:{role:'assistant',id:'a'+turn,source:model,content}},{surfaceOp:'append'}),
    at(base+4,'step/end',{turn,step:1}),
    at(base+5,'turn/end',{turn,reason:{kind:'completed'}})];
}

/** A Turn interrupted mid-reply: the reply exists only as live chunks, frozen by the Turn end. */
export function interruptedTurn(turn,base,partial='Partial answer') {
  return [at(base,'turn/start',{turn}),
    at(base+1,'user/message',{id:'u'+turn,source:{kind:'user'},content:[{type:'text',text:'Question '+turn}]},{surfaceOp:'append'}),
    at(base+2,'step/start',{turn,step:1}),
    at(base+3,'assistant/live-chunk',{turn,step:1,chunk:{type:'block-start',index:0,blockType:'text'}}),
    at(base+4,'assistant/live-chunk',{turn,step:1,chunk:{type:'text-delta',index:0,text:partial}}),
    at(base+5,'turn/end',{turn,reason:{kind:'interrupted'}})];
}

/**
 * Serve one history page per Session through the Tauri IPC mock, as the desktop Host does: open_session_history takes
 * the Workspace and the Session and refuses a Session that is not a member of that Workspace (desktop/src/main.rs:262,
 * runtime/src/workspaces.rs:625).
 * @param bySession - Session id -> {workspace, records}.
 * @returns {opens, cleanup}: every open request ({workspaceId, sessionId}) and the mock's cleanup.
 */
export async function serveHistory(bySession) {
  const {mockIPC,clearMocks}=await import('@tauri-apps/api/mocks');
  const units=value=>String.fromCharCode(...value);
  const leases=new Map();
  const opens=[];
  mockIPC((name,args)=>{
    if(name==='open_session_history'){
      const sessionId=units(args.sessionId);
      opens.push({workspaceId:args.workspaceId,sessionId});
      if(typeof args.workspaceId!=='string') throw new Error('invalid args `workspaceId` for command `open_session_history`');
      if(bySession[sessionId]?.workspace!==args.workspaceId) throw new Error('Session not found in workspace');
      const lease=leases.size+1;leases.set(lease,sessionId);return lease;
    }
    if(name==='close_session_history') return;
    // A Session's scripted live output (`output`: snapshots served in order, then the follow waits).
    if(name==='session_output_next'){
      const output=bySession[leases.get(args.lease)]?.output;
      if(output===undefined) return null;
      const next=output.shift();
      return next===undefined ? new Promise(()=>{}) : JSON.stringify(next);
    }
    if(name==='session_turn_outline') return '[]';
    if(name==='session_history_page'||name==='session_history_tail'){
      const records=bySession[leases.get(args.lease)]?.records ?? [];
      return JSON.stringify({cursor:0,records,hasMore:false});
    }
    return null;
  });
  return {opens,cleanup:clearMocks};
}

/**
 * Serve Sessions' event history through the packaged desktop's stream and call boundary (app/src/host-stream.js
 * packagedHostRpc over a fake Tauri `callNative`): session/follow is opened with host_stream_open, whose `payload` is
 * the encoder's output (host-stream-iterator.js encodeArguments), and session/page is a session_host_request. The fake
 * Host decodes only what crossed that boundary, in the session host's wire shape: a follow whose request did not
 * survive the encoder is refused with gateway/arguments-invalid, any other stream endpoint with
 * gateway/invocation-unavailable (runtime/src/host_stream/mod.rs:247). The follow answers with the snapshot frame
 * ({header, projections:{asOfSeq, values}, cursor, records, hasMore, assistantStream}), then the scripted frames
 * (durable {type:'event'} records and {type:'assistant-stream', frame}) in publication order; session/page returns
 * {cursor, records, hasMore}. Each Session is keyed by the address's `childSessionId` or `sessionId`.
 * @param bySession - Session id -> {records, older, frames, baseline, refuse, failPages}.
 * @returns {follows, pages, follow, page, stream}: the requests the Host decoded, the Remote methods over the packaged
 *   boundary, and the `$stream` factory for the journal stream (one physical generation that accepts its items).
 */
export function serveRemoteHistory(bySession) {
  const follows=[], pages=[];
  const keyOf=address=>address?.kind==='subagent' ? address.childSessionId : address?.sessionId;
  const streams=new Map();
  const routed=!Object.values(bySession).some(entry=>entry?.refuse);
  let nextStream=0;
  const refuse=(code,message)=>JSON.stringify({code,message,details:{}});
  async function callNative(name,args){
    if(name==='host_stream_open'){
      const request=JSON.parse(args.payload)?.args?.request;
      // The Host without a route answers gateway/invocation-unavailable (runtime/src/host_stream/mod.rs:247); the
      // follow route refuses a request the encoder did not carry ({"args":{"request":null}}) as arguments-invalid.
      // A Host without the Session host's follow route (any Session served with `refuse`) answers every follow as the
      // dispatcher's default branch, whatever the encoder carried.
      if(args.endpoint!=='session/follow'||!routed) throw refuse('gateway/invocation-unavailable','method unavailable');
      if(request===null||typeof request!=='object') throw refuse('gateway/arguments-invalid','session/follow: request must be an object');
      follows.push(request);
      const served=bySession[keyOf(request.address)] ?? {records:[]};
      const records=served.records ?? [];
      // The session host's opening frame: header, projections {asOfSeq, values}, cursor, records, hasMore and the
      // assistant stream baseline; then events and assistant-stream frames in publication order.
      const cursor=records.at(-1)?.event.seq ?? -1;
      const frames=[{type:'snapshot',header:{sessionId:keyOf(request.address)},
        projections:served.projections ?? {asOfSeq:cursor,values:{}},cursor,records,
        hasMore:(served.older ?? []).length>0,assistantStream:served.baseline ?? {revision:0}},...served.frames ?? []];
      let close;
      const closed=new Promise(resolve=>{close=resolve;});
      const id=++nextStream;
      streams.set(id,{frames,closed,close,first:true});
      return id;
    }
    if(name==='host_stream_next'){
      const stream=streams.get(args.streamId);
      if(!stream.first&&stream.frames.length) await new Promise(resolve=>setTimeout(resolve));
      stream.first=false;
      // A `{wait: promise}` entry holds the following frames until the test releases it.
      while(stream.frames[0]?.wait) await stream.frames.shift().wait;
      if(stream.frames.length) return JSON.stringify(stream.frames.shift());
      await stream.closed;
      return null;
    }
    if(name==='host_stream_close'){streams.get(args.streamId)?.close();return null;}
    if(name==='session_host_request'&&args.endpoint==='session/page'){
      const request=JSON.parse(args.request);
      pages.push(request);
      const served=bySession[keyOf(request.address)] ?? {};
      // `failPages` scripts the next pages' faults: 'error' answers the Host's failure envelope, 'stale' a page that
      // does not reach before the window (its records repeat the window's first seq).
      const fault=served.failPages?.shift();
      if(fault==='error') return JSON.stringify({ok:false,error:{code:'session/page-failed',message:'page store unavailable',details:{}}});
      if(fault==='stale') return JSON.stringify({ok:true,value:{cursor:request.beforeSeq,records:[(served.records ?? [])[0]],hasMore:true}});
      const older=served.older ?? [];
      return JSON.stringify({ok:true,value:{cursor:older[0]?.event.seq ?? request.throughSeq ?? -1,records:older,hasMore:false}});
    }
    throw new Error('unexpected native command '+name);
  }
  const web={call:async(channel,endpoint)=>{throw new Error(`${endpoint} reached the Web carrier`);}};
  let rpc;
  const packaged=async()=>rpc??=(await import('../../../app/src/host-stream.js')).packagedHostRpc(callNative,()=>undefined,web);
  return {follows,pages,
    follow(request,signal){
      return (async function*(){
        const stream=(await packaged()).open('/api','session/follow',{args:{request}},signal);
        // The Gateway client's stream normalization (gateway/client/index.js normalizeConnectionStream).
        try { for await (const frame of stream) yield frame; }
        catch(error){
          const marker=error?.dshRemoteStreamFailure;
          if(marker?.kind==='remote') throw new RemoteError(marker.code,error.message,marker.details);
          throw error;
        }
      })();
    },
    async page(request,signal){
      return (await packaged()).call('/api','session/page',{args:{request}},signal);
    },
    stream(options){
      const controller=new AbortController();
      return {signal:controller.signal,restart(){},
        [Symbol.asyncIterator](){
          const source=options.open(controller.signal)[Symbol.asyncIterator]();
          return {next:async()=>{
            const next=await source.next();
            return next.done ? next : {done:false,value:{value:next.value,generation:1,accept(){},signal:controller.signal}};
          },return:async()=>({done:true})};
        },
        dispose:async()=>{controller.abort();}};
    },
  };
}
