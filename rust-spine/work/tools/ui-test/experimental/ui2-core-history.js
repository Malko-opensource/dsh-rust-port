// Session history records for the ui2-core desktop and registration tests, in the Host page shape the transcript
// reads (as tools/ui-test/transcript-feedback.test.js builds them), and the Tauri IPC mock that serves them.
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
    if(name==='session_turn_outline') return '[]';
    if(name==='session_history_page'||name==='session_history_tail'){
      const records=bySession[leases.get(args.lease)]?.records ?? [];
      return JSON.stringify({cursor:0,records,hasMore:false});
    }
    return null;
  });
  return {opens,cleanup:clearMocks};
}
