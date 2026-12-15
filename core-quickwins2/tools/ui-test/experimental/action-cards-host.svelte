<!-- action-cards-mount.test.js: a root entry standing in for the product hosts of the slots ui-action-cards fills: the
     Chat turn tail (transcript-reasoning/TurnTail.svelte renders 'conversation.chat.turnTail' with the owner
     {turn, seq, openFile}) and the General settings display group (settings-views/GeneralGroup/DisplayGroup.svelte). -->
<script>
  import ForwardSlot from '../../../app/src/ForwardSlot.svelte';
  let { renderSlot, useTurn } = $props();
  const turn = $derived(useTurn(value => value));
</script>
<div data-tail-host=""><ForwardSlot request={renderSlot('conversation.chat.turnTail', { turn, seq: 6, openFile: undefined })} /></div>
<div data-settings-host=""><ForwardSlot request={renderSlot('settings.general.group.display.item', {})} /></div>
