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
  // A Svelte consumer's string style is not a React prop: its declarations (with their priority) are written as
  // declared, keyed by property name; object keys and the material variables go through setStyleValue.
  const prefix='\u0000string:';
  function rawStyle() {
    const out=new Map();
    if(typeof style==='object' && style!==null) for(const [key,value] of Object.entries(style)) out.set(key,value);
    else if(style) {
      // The material variables win over a same-named declaration, as anchorStyle spreads last in React.
      const own=new Set(material.split(';').map(part=>part.slice(0,part.indexOf(':')).trim()));
      const scratch=document.createElement('div').style;
      scratch.cssText=style;
      for(let index=0;index<scratch.length;index++) {
        const name=scratch.item(index);
        if(own.has(name)) continue;
        out.set(prefix+name,scratch.getPropertyValue(name)+'\u0000'+scratch.getPropertyPriority(name));
      }
    }
    for(const part of material.split(';')) {
      const at=part.indexOf(':');
      if(at>0) out.set(part.slice(0,at).trim(),part.slice(at+1).trim());
    }
    return out;
  }
  function write(node,key,value) {
    if(!key.startsWith(prefix)) { setStyleValue(node.style,key,value); return; }
    const name=key.slice(prefix.length);
    if(value==null) { node.style.removeProperty(name); return; }
    const [text,priority]=value.split('\u0000');
    node.style.setProperty(name,text,priority);
  }
  function applyStyle(node) {
    const next=rawStyle();
    for(const key of applied.keys()) if(!next.has(key)) write(node,key,null);
    for(const [key,value] of next) if(applied.get(key)!==value) write(node,key,value);
    applied=next;
  }
</script>
<div use:position bind:this={element} {@attach controlRef(ref)} {...nativeControlProps(attrs)} data-menu-material="translucent" data-menu-phase={phase} class={clsx(css.surface,compact && css.compact,className)} {@attach applyStyle} style:visibility={surfaceVisibility}><div aria-hidden="true" class={css.material}></div><Content node={children} /></div><div use:toBody aria-hidden="true" data-menu-backing="" data-menu-phase={phase} class={[css.backing,compact && css.compact]} style={material} style:visibility={surfaceVisibility}></div>
