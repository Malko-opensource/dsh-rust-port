<script>
import Mounted from "../markdown/Mounted.svelte";
import {CodeBlock} from "../markdown/generated/CodeBlock.js";
let props=$props();
</script>
<Mounted factory={CodeBlock} {props}/>
