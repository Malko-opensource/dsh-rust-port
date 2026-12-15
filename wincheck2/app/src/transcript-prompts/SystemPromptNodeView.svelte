<script>
  import Nodes from "../markdown/Nodes.svelte";
  import {SystemPromptNodeView as view} from "../markdown/generated/SystemPromptRow.js";
  let props=$props();
</script>

<Nodes node={view(props)}/>
