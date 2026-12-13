<!-- Fixture owner for the agent-team registration test, registered as the product AppFrame's 'shell.bottom' entry: it
     declares the Session slots whose owners the product lacks (the Session panel of ui-session-panel, the Chat command
     view of ui-chat, the model seat of ui-model-selection) and renders them where those owners do, through the product
     dispatcher over the real UiSession binding of the main Session. -->
<script>
  import ForwardSlot from '../../../../app/src/ForwardSlot.svelte';
  let {renderSlot, node} = $props();
</script>
<div data-probe-panel=""><ForwardSlot request={renderSlot('conversation.session.panel.section', {})} /><span data-probe-actions=""><ForwardSlot
  request={renderSlot('conversation.session.panel.section.actions', {}, {entryKey:'shared-tasks'})} /></span></div><div data-probe-chat=""><ForwardSlot
  request={renderSlot('conversation.chat.commandview', {node}, {entryKey:'team'})} /></div><div data-probe-model=""><ForwardSlot
  request={renderSlot('conversation.input.model', {locked:false})} /></div>
