<script>
  import Mounted from "../markdown/Mounted.svelte";
  import {SystemPromptRow as view} from "../markdown/generated/SystemPromptRow.js";
  let props=$props();
</script>

<Mounted factory={view} {props}/>
