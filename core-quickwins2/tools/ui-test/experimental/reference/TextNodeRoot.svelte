<!-- Test root for the reference and skill registration tests: renders each sample text through the production
     `conversation.user.text` Factory (registered by app/src/composer/plugin.js, UserText.tsx), whose user-text rules
     produce the business nodes and whose keyed `conversation.user.text.node` child Slot renders them, as an
     interactive user message does (UserContent.tsx:48). -->
<script>
  import FactoryOutlet from '../../../../app/src/FactoryOutlet.svelte';
  let {renderFactorySlot, texts = []} = $props();
</script>
{#each texts as {id, text, facts = {}} (id + text)}<span data-text-node={id}><FactoryOutlet
  request={renderFactorySlot('conversation.user.text', {text, facts, interactive:true})} /></span>{/each}
