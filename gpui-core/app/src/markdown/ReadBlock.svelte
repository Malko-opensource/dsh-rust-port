<script module>
  export {DEFAULT_READ_MAX_LINES} from './generated/ReadBlock.js';
</script>

<script>
  import Mounted from './Mounted.svelte';
  import {ReadBlock} from './generated/ReadBlock.js';
  let props=$props();
</script>

<Mounted factory={ReadBlock} {props}/>
