<script>
  import Mounted from './Mounted.svelte';
  import {MarkdownText} from './generated/MarkdownText.js';
  let props=$props();
</script>

<Mounted factory={MarkdownText} {props}/>

