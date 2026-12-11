<script>
  import {createBodyPortal} from './popup-dom.svelte.js';
  const toBody=createBodyPortal();
  import clsx from 'clsx';
  import {nativeControlProps,controlRef} from './control-dom.js';
  import {MENU_TRANSITION_MS} from '../component-menu.js';
  import css from '../ported/packages/client/ui-primitives/src/client/MenuSurface.module.css';
  let {element=$bindable(),ref,compact=false,phase,className,style='',visibility,portal=false,children,...attrs}=$props();
  const nativeStyle=$derived(typeof style==='object' && style!==null ? nativeControlProps({style}).style : style);
  const surfaceVisibility=$derived(visibility ?? (typeof style==='object' ? style?.visibility : undefined));
  const id=$props.id(), name='--dsh-menu-'+id.replace(/[^\w-]/g,'');
  const material='--dsh-menu-anchor:'+name+'; --dsh-menu-enter:'+MENU_TRANSITION_MS.enter+'ms; --dsh-menu-dismiss:'+MENU_TRANSITION_MS.dismiss+'ms; --dsh-menu-replace:'+MENU_TRANSITION_MS.replace+'ms;';
  function position(node) { if(portal) return toBody(node); }
</script>
<div use:position bind:this={element} {@attach controlRef(ref)} {...nativeControlProps(attrs)} data-menu-material="translucent" data-menu-phase={phase}
  class={clsx(css.surface,compact && css.compact,className)} style={(nativeStyle ?? '')+';'+material} style:visibility={surfaceVisibility}>
  <div aria-hidden="true" class={css.material}></div>{@render children?.()}
</div>
<div use:toBody aria-hidden="true" data-menu-backing="" data-menu-phase={phase}
  class={[css.backing,compact && css.compact]} style={material} style:visibility={surfaceVisibility}></div>
