<script>
  import {createBodyPortal} from './popup-dom.svelte.js';
  const toBody=createBodyPortal();
  import clsx from 'clsx';
  import {nativeControlProps,controlRef,setStyleValue} from './control-dom.js';
  import {MENU_TRANSITION_MS} from '../component-menu.js';
  import css from '../ported/packages/client/ui-primitives/src/client/MenuSurface.module.css';
  import Content from './Content.svelte';
  let {element=$bindable(),ref,compact=false,phase,className,style='',visibility,portal=false,children,...attrs}=$props();
  const surfaceVisibility=$derived(visibility ?? (typeof style==='object' ? style?.visibility : undefined));
  const id=$props.id(), name='--dsh-menu-'+id.replace(/[^\w-]/g,'');
  const material='--dsh-menu-anchor:'+name+'; --dsh-menu-enter:'+MENU_TRANSITION_MS.enter+'ms; --dsh-menu-dismiss:'+MENU_TRANSITION_MS.dismiss+'ms; --dsh-menu-replace:'+MENU_TRANSITION_MS.replace+'ms;';
  function position(node) { if(portal) return toBody(node); }
  // React writes a style object property by property and leaves the rest alone, so a length a hook sets on the surface
  // with style.setProperty (useMenuSubmenu's --dsh-submenu-row-offset and --dsh-submenu-height) survives re-renders.
  // A Svelte style attribute would replace the whole declaration list. This keeps React's diff of the merged object
  // ({...style, ...anchorStyle}): a key that left the object is cleared, and a key whose raw value changed (null to
  // false included) is written again with setValueForStyle, so an explicit clear repeats after an imperative write.
  let applied=new Map();
  function rawStyle() {
    const out=new Map();
    if(typeof style==='object' && style!==null) for(const [key,value] of Object.entries(style)) out.set(key,value);
    else if(style) {
      const scratch=document.createElement('div').style;
      scratch.cssText=style;
      for(let index=0;index<scratch.length;index++) {
        const name=scratch.item(index), priority=scratch.getPropertyPriority(name);
        out.set(name,scratch.getPropertyValue(name)+(priority?' !'+priority:''));
      }
    }
    for(const part of material.split(';')) {
      const at=part.indexOf(':');
      if(at>0) out.set(part.slice(0,at).trim(),part.slice(at+1).trim());
    }
    return out;
  }
  function applyStyle(node) {
    const next=rawStyle();
    for(const key of applied.keys()) if(!next.has(key)) setStyleValue(node.style,key,null);
    for(const [key,value] of next) if(applied.get(key)!==value) setStyleValue(node.style,key,value);
    applied=next;
  }
</script>
<div use:position bind:this={element} {@attach controlRef(ref)} {...nativeControlProps(attrs)} data-menu-material="translucent" data-menu-phase={phase} class={clsx(css.surface,compact && css.compact,className)} {@attach applyStyle} style:visibility={surfaceVisibility}><div aria-hidden="true" class={css.material}></div><Content node={children} /></div><div use:toBody aria-hidden="true" data-menu-backing="" data-menu-phase={phase} class={[css.backing,compact && css.compact]} style={material} style:visibility={surfaceVisibility}></div>
