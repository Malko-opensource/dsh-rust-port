<script>
  import Mounted from "../markdown/Mounted.svelte";
  import {TurnTriggerNodeView} from "../markdown/generated/TurnTriggerNodeView.js";
  let props=$props();
  const instanceId=$props.id();
</script>

<Mounted factory={TurnTriggerNodeView} {props} {instanceId}/>
