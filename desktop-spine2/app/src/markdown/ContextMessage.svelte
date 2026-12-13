<script>
  import Mounted from './Mounted.svelte';
  import {ContextInjectionRow} from './generated/ContextInjectionRow.js';
  import {contextForm,contextProducer} from '../client-modules/packages/client/ui-chat/src/client/conversation-nodes/event-projection.js';
  let {content,source,t}=$props();
  const props=$derived({content,source,form:contextForm(source),producer:contextProducer(source),t});
</script>

<Mounted factory={ContextInjectionRow} {props}/>
