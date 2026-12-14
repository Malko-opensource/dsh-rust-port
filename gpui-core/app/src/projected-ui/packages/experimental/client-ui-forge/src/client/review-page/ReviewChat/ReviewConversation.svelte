<script>
import css from "../../../../../../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css";
import ReviewChatView from "./ReviewChatView.svelte";
import HostOutlet_ from "../../../../../../../../FactoryOutlet.svelte";
import {createAttachmentKey as newAttachmentKey} from "svelte/attachments";
const classAttachment = newAttachmentKey();
function keepEmptyClass(node){node.setAttribute("class", "");}
function classAttributes(value){return {class: value, [classAttachment]: value === "" ? keepEmptyClass : undefined};}
function attributeValue(name,value){
  if(value == null || typeof value === "symbol" || typeof value === "function") return undefined;
  if(typeof value === "boolean" && !name.startsWith("aria-") && !name.startsWith("data-") && name!=="focusable" && name!=="draggable") return undefined;
  if(name==="src" && value==="") return undefined;
  return String(value);
}
let { sessionId, useSession, useConversation, useSessions, renderFactorySlot, headline, onWorkspaceSelected, } = $props();
let selectionFrame = $derived.by(() => {
  if (!$effect.tracking()) throw Error("Missing getServerSnapshot, which is required for server-rendered content. Will revert to client rendering.");
  const session = useSession(value => value);
  const conversation = useConversation(value => value);
  const active = conversation.activeTargets.size > 0 || (!session.blank && !session.awaitingFirstTurn) || session.running;
  const blankSummary = useSessions(state => state.byId[sessionId]?.blank);
  const settling = !active && !session.promptAttempted && session.openState === 'loading' && blankSummary !== true;
  const hero = !active && !session.promptAttempted && (session.openState === 'open' || blankSummary === true);
  const phase = settling ? 'settling' : hero ? 'hero' : 'active';
  return {session, conversation, active, blankSummary, settling, hero, phase};
});
let {session, conversation, active, blankSummary, settling, hero, phase} = $derived(selectionFrame);
</script>

{#each [selectionFrame] as currentFrame}<div {...classAttributes(attributeValue("className", css.conversation))} data-forge-review-conversation={attributeValue("data-forge-review-conversation", sessionId)}><HostOutlet_ request={renderFactorySlot('conversation.content', { variant: 'embedded', phase, hero, headline, onWorkspaceSelected }, {
        slots: { views: ReviewChatView },
    })}/></div>{/each}
