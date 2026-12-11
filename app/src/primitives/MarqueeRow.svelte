<script>
  import {useHoverMarquee} from "./marquee.svelte.js";
  import {nativeControlProps} from "./control-dom.js";
  let {children,hold=false}=$props();
  const ref={current:null};
  const handlers=nativeControlProps(useHoverMarquee(ref,{get hold(){return hold;}}));
</script>
{@render children(ref,handlers)}
