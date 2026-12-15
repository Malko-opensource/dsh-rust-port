<script>
  import MarqueeRow from '../../app/src/primitives/MarqueeRow.svelte';
  import {MarqueeText} from '../../app/src/primitives/marquee.js';
  let {hold=false,show=true,text='Long title'}=$props();
</script>
<MarqueeRow {hold}>
  {#snippet children(ref,pointer)}
    <div role="row" {...pointer}>
      {#if show}<MarqueeText {ref} className="cell" data-cell="">{text}</MarqueeText>{/if}
    </div>
  {/snippet}
</MarqueeRow>
