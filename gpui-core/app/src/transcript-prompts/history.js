import {ConversationNodeAssembler} from '../client-modules/packages/client/ui-conversation/src/client/conversation/assembler.js';
import {inspectRequestPrompt} from '../client-modules/packages/client/ui-conversation/src/client/contract/request-inspection.js';
import {requestPromptDefinition,systemMessageDefinition} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/request-prompt.js';
import {nextStepInboxDefinition,nextTurnInboxDefinition} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/inbox.js';
import {developerMessageDefinition,messageDefinition} from '../transcript-triggers/message.js';
import {processEvidenceDefinition} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/turn-process.js';
import {assistantDefinition} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/assistant.js';
import {turnErrorDefinition} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/turn-error.js';
import {retryDefinition} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/retry.js';
import {turnMaxTokensDefinition} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/turn-max-tokens.js';
import {turnTailDefinition} from '../transcript-feedback/turn-tail.js';
import {isVisibleChatNode} from '../ported/packages/client/ui-chat/src/client/contract/chat-visibility.js';
import {inspectSystemPrompt} from './inspection.js';

const promptDefinitions=[systemMessageDefinition(inspectSystemPrompt),requestPromptDefinition(inspectRequestPrompt)];
const noticeDefinitions=[nextStepInboxDefinition,nextTurnInboxDefinition,messageDefinition,developerMessageDefinition,
  ...promptDefinitions,assistantDefinition,processEvidenceDefinition,turnErrorDefinition,turnMaxTokensDefinition,retryDefinition,turnTailDefinition];
const noticeKinds=new Set(['system-prompt','turn-error','turn-max-tokens','turn-trigger','model-retry']);
const transcriptKinds=new Set([...noticeKinds,'user','steering']);
const buildView=kinds=>({
  target:'chat',
  create(){
    const nodes=new Map();
    function publish(changes){
      for(const node of changes){
        if(kinds.has(node.kind)&&isVisibleChatNode(node))nodes.set(node.key,node);
        else nodes.delete(node.key);
      }
      return new Map([...nodes.values()].map(node=>[node.data.seq??node.anchorSeq,node]));
    }
    return {
      empty:new Map(),
      replace({nodes:replacement}){nodes.clear();return publish(replacement);},
      apply({upserts}){return publish(upserts);},
    };
  },
});

export const transcriptPromptHistory=()=>history(promptDefinitions);
export const transcriptNoticeHistory=()=>history(noticeDefinitions);
export const transcriptMessageHistory=()=>history(noticeDefinitions,transcriptKinds);

function history(definitions,kinds=noticeKinds){
  return projectHistory(definitions,buildView(kinds));
}

export function projectHistory(definitions,view){
  const events={entries:()=>definitions,fallbackEntry:()=>undefined};
  const fresh=()=>new ConversationNodeAssembler(events,{entries:()=>[view]});
  let assembler=fresh(),retry=false;
  return (page,previous,append=false)=>{
    try{
      if(retry||!previous.length){
        assembler=fresh();
        assembler.replaceWindow(append ? [...previous,...page.records] : [...page.records,...previous],page.hasMore);
        assembler.activateTarget(view.target);
      }else if(append){
        for(const entry of page.records) assembler.append(entry);
      }else assembler.prepend(page.records,page.hasMore);
      assembler.flush();
      retry=false;
      return assembler.snapshot(view.target);
    }catch(error){
      // Rebuild the full accepted prefix plus this page if the caller retries.
      retry=true;
      throw error;
    }
  };
}
