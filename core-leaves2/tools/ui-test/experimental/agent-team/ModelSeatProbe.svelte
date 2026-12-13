<!-- Fixture 'conversation.input.model' entry: the model menu's Team summary list and the open settings pane, with the
     owner props the original model menu passes (locked, openPane, dismiss, reportFailure). -->
<script>
  import ForwardSlot from '../../../../app/src/ForwardSlot.svelte';
  let {renderSlot, locked, log} = $props();
  const owner = $derived({locked, openPane:value => log.push(['openPane', value]), dismiss:() => log.push(['dismiss']),
    reportFailure:text => log.push(['reportFailure', text])});
</script>
<div data-probe-options=""><ForwardSlot request={renderSlot('conversation.input.model.options', owner)} /></div><div data-probe-pane=""><ForwardSlot
  request={renderSlot('conversation.input.model.pane', owner, {entryKey:'agent-team'})} /></div>
