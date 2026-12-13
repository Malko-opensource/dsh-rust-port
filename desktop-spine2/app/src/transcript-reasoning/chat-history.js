// The transcript's projected Chat history (transcript-prompts/history.js transcriptMessageHistory) plus the projected
// completed-Turn tails. The same Definitions are assembled once (transcript-prompts/history.js:15-17); the view keeps
// the transcript's notice and user rows keyed by their seq, and adds each visible 'turn-tail' node under
// `tail:<turn/end seq>` (its data is transcript-feedback/turn-tail.js tailData, which takes the closing reply from the
// Turn's assistant steps, including a final frozen at interruption, conversation-nodes/assistant.js:160-176), and each
// settled assistant step under `assistant:<final seq>` (the Chat node an assistant row renders through). The result
// also carries `chat`, the Chat snapshot subset the node views read through `useChat` (contract/snapshot.ts:
// `nodes`, `locations.getTurn(turn)` in anchor order, `timeline`), over every visible projected node. The timeline is
// the projection's own (the assembler's location index snapshot, as ChatSnapshotBuilder keeps the last published one,
// chat-snapshot-builder.ts:1096): a Turn can start before it has a visible node.
import {ConversationNodeAssembler} from '../client-modules/packages/client/ui-conversation/src/client/conversation/assembler.js';
import {inspectRequestPrompt} from '../client-modules/packages/client/ui-conversation/src/client/contract/request-inspection.js';
import {requestPromptDefinition,systemMessageDefinition} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/request-prompt.js';
import {nextStepInboxDefinition,nextTurnInboxDefinition} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/inbox.js';
import {developerMessageDefinition,messageDefinition} from '../transcript-triggers/message.js';
import {processEvidenceDefinition} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/turn-process.js';
import {toolDefinition} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/tool.js';
import {assistantDefinition} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/assistant.js';
import {turnErrorDefinition} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/turn-error.js';
import {retryDefinition} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/retry.js';
import {turnMaxTokensDefinition} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/turn-max-tokens.js';
import {turnTailDefinition} from '../transcript-feedback/turn-tail.js';
import {isVisibleChatNode} from '../ported/packages/client/ui-chat/src/client/contract/chat-visibility.js';
import {inspectSystemPrompt} from '../transcript-prompts/inspection.js';

const definitions=[nextStepInboxDefinition,nextTurnInboxDefinition,messageDefinition,developerMessageDefinition,
  systemMessageDefinition(inspectSystemPrompt),requestPromptDefinition(inspectRequestPrompt),assistantDefinition,
  processEvidenceDefinition,toolDefinition,turnErrorDefinition,turnMaxTokensDefinition,retryDefinition,turnTailDefinition];
const kinds=new Set(['system-prompt','turn-error','turn-max-tokens','turn-trigger','model-retry','user','steering','turn-tail']);

/** Map key of one projected row node: a Turn tail under `tail:<seq>`, every other row under its seq. */
const keyOf=node=>node.kind==='turn-tail'?'tail:'+node.data.seq:node.data.seq??node.anchorSeq;
const turnOf=node=>node.location?.kind==='turn'||node.location?.kind==='step'?node.location.turn.turn:undefined;

/**
 * The transcript row key of one visible Chat node (shared by this projection and the controller's public Chat target):
 * a row node under keyOf, a settled assistant step under `assistant:<final seq>`, a Tool call under `tool:<root call
 * id>` (its own Chat node, conversation-nodes/tool.ts:372); undefined for a node no row renders.
 */
export function chatRowKey(node){
  if(kinds.has(node.kind))return keyOf(node);
  if(node.kind==='assistant-step'&&node.data.finalNode!==undefined)return 'assistant:'+node.data.finalNode.seq;
  if(node.kind==='tool-call')return 'tool:'+node.id;
  return undefined;
}

const EMPTY_TIMELINE=Object.freeze({turnOrder:Object.freeze([]),turns:new Map()});

/** The Chat snapshot subset over the visible nodes: one pass groups them by Turn, each Turn sorted by anchor. */
function chatSnapshot(visible,timeline){
  const byTurn=new Map();
  for(const node of visible.values()){
    const turn=turnOf(node);
    if(turn===undefined)continue;
    if(!byTurn.has(turn))byTurn.set(turn,[]);
    byTurn.get(turn).push(node);
  }
  const keys=new Map();
  for(const [turn,nodes] of byTurn){
    nodes.sort((left,right)=>left.anchorSeq-right.anchorSeq);
    keys.set(turn,nodes.map(node=>node.key));
  }
  return {nodes:visible,locations:{getTurn:turn=>keys.get(turn)??[]},timeline};
}

const view={
  target:'chat',
  create(){
    const visible=new Map();
    let timeline=EMPTY_TIMELINE;
    function publish(changes,next){
      if(next!==undefined)timeline=next;
      for(const node of changes){
        if(isVisibleChatNode(node))visible.set(node.key,node);
        else visible.delete(node.key);
      }
      const rows=new Map();
      for(const node of visible.values()){
        const key=chatRowKey(node);
        if(key!==undefined)rows.set(key,node);
      }
      rows.chat=chatSnapshot(visible,timeline);
      return rows;
    }
    const empty=new Map();
    empty.chat=chatSnapshot(new Map(),EMPTY_TIMELINE);
    return {
      empty,
      replace({nodes:replacement,timeline:next}){visible.clear();return publish(replacement,next);},
      apply({upserts,timeline:next}){return publish(upserts,next);},
    };
  },
};

/**
 * A page applier with transcriptMessageHistory's contract (transcript-prompts/history.js projectHistory) whose result
 * also carries the Turn tails, plus `live(entries)`: the Session's transient assistant entries ({type:'transient',
 * event:{type:'assistant/live-chunk', seq, time, data:{attemptId, turn, step, chunk}}}, the assistant stream's
 * reconstruction, session-controller sessions/assistant-stream.js) folded into the same assembler, as the original's
 * Session event window carries them (contract/events.ts SessionEventLikeEntry). An entry list extending the previous
 * one appends its new entries; any other list settles the previous attempts (the assembler's settleAssistant retires
 * their transients) and appends the list. The running assistant step is then a node of `chat.nodes`.
 */
export function transcriptChatHistory(){
  const events={entries:()=>definitions,fallbackEntry:()=>undefined};
  const fresh=()=>new ConversationNodeAssembler(events,{entries:()=>[view]});
  let assembler=fresh(),retry=false,window=[],more=false,live=[];
  const rebuild=()=>{
    assembler=fresh();
    assembler.replaceWindow([...window,...live],more);
    assembler.activateTarget(view.target);
  };
  const run=operation=>{
    try{
      if(retry)rebuild();
      else operation();
      assembler.flush();
      retry=false;
      return assembler.snapshot(view.target);
    }catch(error){
      // Rebuild the full accepted window plus this change if the caller retries.
      retry=true;
      throw error;
    }
  };
  const apply=(page,previous,append=false)=>{
    window=append?[...previous,...page.records]:[...page.records,...previous];
    more=page.hasMore;
    return run(()=>{
      if(!previous.length)rebuild();
      else if(append)for(const entry of page.records)assembler.append(entry);
      else assembler.prepend(page.records,page.hasMore);
    });
  };
  apply.live=entries=>{
    const previous=live;
    live=entries;
    return run(()=>{
      if(previous.length<=entries.length&&previous.every((entry,index)=>entry===entries[index])){
        for(const entry of entries.slice(previous.length))assembler.append(entry);
        return;
      }
      for(const attemptId of new Set(previous.map(entry=>entry.event.data.attemptId)))assembler.settleAssistant(attemptId);
      for(const entry of entries)assembler.append(entry);
    });
  };
  /**
   * Settle one assistant attempt in a single change, as the Session event source does (contract/events.ts
   * settleAssistant): the attempt's transients leave the window and the durable entry, if any, is inserted by seq,
   * so a durable event that arrived while the settlement was held stays after it.
   */
  apply.settle=(attemptId,entry)=>{
    live=live.filter(candidate=>candidate.event.data.attemptId!==attemptId);
    if(entry!==undefined){
      const index=window.findIndex(candidate=>candidate.event.seq>entry.event.seq);
      window=index<0?[...window,entry]:[...window.slice(0,index),entry,...window.slice(index)];
    }
    return run(()=>assembler.settleAssistant(attemptId,entry));
  };
  /** The live entries the projection currently folds (the `live` argument of the last change). */
  apply.liveEntries=()=>live;
  return apply;
}
