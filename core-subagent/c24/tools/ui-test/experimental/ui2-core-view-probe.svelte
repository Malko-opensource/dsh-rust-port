<!-- A contributed `conversation.view` entry for the ui2-core view-selection tests: it shows the pending view request
     and whether inspection callbacks reached it, and calls its injected openView / completeViewRequest. -->
<script>
  let {viewRequest, inspectCall, inspectRequest, openView, completeViewRequest} = $props();
</script>
<div data-view-probe="" data-request={JSON.stringify(viewRequest ?? null)} data-inspect={typeof inspectCall + ',' + typeof inspectRequest}>
  <button type="button" data-open="unknown" onclick={() => openView('no-such-view', {kind:'tool-call', callId:'c1'})}>unknown</button>
  <button type="button" data-open="no-kind" onclick={() => openView('probe-view', {callId:'c1'})}>no kind</button>
  <button type="button" data-open="unaccepted" onclick={() => openView('probe-view', {kind:'request', turn:1, step:1})}>unaccepted</button>
  <button type="button" data-open="ok" onclick={() => openView('probe-view', {kind:'tool-call', callId:'c1'})}>ok</button>
  <button type="button" data-open="complete" onclick={() => completeViewRequest()}>complete</button>
</div>
