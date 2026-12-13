// Svelte 5 forms of the ui-primitives React hooks. Call them during component initialization (they create
// effects). Inputs that React re-read on every render are passed as getters here; refs are {current} objects
// (popupDomRef()/popupRef() from popup-dom.svelte.js, or any object with a current property). Callback arguments
// are invoked as given; pass closures that read the owner's current prop (v => onClose(v)), which is what React
// re-subscribing on a changed callback achieves.
import {untrack} from 'svelte';
import clsx from 'clsx';
import rowDragCss from '../ported/packages/client/ui-primitives/src/client/RowDragPreview.module.css';
import {overlayTopMargin} from '../ported/packages/client/ui-primitives/src/client/overlay-top-margin.ts';
import {focusWithoutRing} from '../ported/packages/client/ui-primitives/src/client/focus.ts';
import {attachModal,isBehindModal} from './modal-layer.ts';

const read=value=>typeof value==='function'?value():value;

/**
 * Close an open popover when a pointerdown lands outside its root element.
 * @param root - {current} element containing both the trigger and the open surface.
 * @param open - getter (or fixed boolean) for whether the surface shows; false detaches the listener.
 * @param setOpen - called with false on an outside pointerdown. It is called as given at event time; to follow an
 *   owner prop that can change while open, pass a closure that reads it (value => onOpenChange(value)).
 * @param portal - optional {current} portaled surface that also counts as inside.
 */
export function useDismissOnOutsidePointer(root,open,setOpen,portal) {
  $effect(()=>{
    if(!read(open)) return;
    return untrack(()=>{
      const closeOutside=event=>{
        if(event.target instanceof Node
          && root.current?.contains(event.target)!==true
          && portal?.current?.contains(event.target)!==true) {
          setOpen(false);
        }
      };
      document.addEventListener('pointerdown',closeOutside);
      return ()=>{document.removeEventListener('pointerdown',closeOutside);};
    });
  });
}

/**
 * Clamp a bottom-anchored overlay's max-height to the viewport.
 * @param ref - {current} overlay element; null skips measuring. A reactive ref ($state, popupDomRef) re-fits on change.
 * @param cap - design max-height in px, number or getter.
 * @param signal - getter of the re-measure trigger (the overlay's render state); omit for none.
 * @param margin - viewport top margin floor in px, number or getter (default 12).
 * @returns {current: number}: the max-height to apply inline, in px.
 */
export function useAnchoredMaxHeight(ref,cap,signal,margin=12) {
  let maxHeight=$state(untrack(()=>read(cap)));
  $effect(()=>{
    const el=ref.current, limit=read(cap), floor=read(margin);
    signal?.();
    if(el===null || el===undefined) return;
    return untrack(()=>{
      const fit=()=>{
        maxHeight=Math.min(limit,Math.max(0,el.getBoundingClientRect().bottom-overlayTopMargin(floor)));
      };
      fit();
      window.addEventListener('resize',fit);
      window.addEventListener('scroll',fit,true);
      return ()=>{
        window.removeEventListener('resize',fit);
        window.removeEventListener('scroll',fit,true);
      };
    });
  });
  return {get current(){return maxHeight;}};
}

/**
 * Give only the top modal Escape and Tab ownership, then restore its previous focus (the React useModalLayer,
 * including the second restore when focus stays inside a dialog retained after close).
 * @param dialog - {current} mounted dialog element; a reactive ref re-attaches on change.
 * @param open - getter (or fixed boolean) for whether this layer is active.
 * @param onClose - top-layer Escape or application close action; pass () => latest() to read a changing prop.
 */
export function useModalLayer(dialog,open,onClose) {
  let pendingRestore;
  $effect(()=>{
    const active=read(open), element=dialog.current ?? null;
    return untrack(()=>{
      const target=pendingRestore;
      pendingRestore=undefined;
      if(!active && element?.contains(element.ownerDocument.activeElement)
        && target?.isConnected && !target.closest('[inert], [hidden]') && !isBehindModal(target)) {
        focusWithoutRing(target,{preventScroll:true});
      }
      if(!active || element===null) return;
      const release=attachModal(element,()=>{onClose();});
      return ()=>{
        const restored=release();
        if(restored!==undefined) pendingRestore=restored;
      };
    });
  });
}

/**
 * Own a row's inert drag preview until drag end, replacement, or unmount.
 * @param className - preview background class, string or getter; replacing it clears the active preview.
 * @param inheritedProperties - custom-property names (array or getter); replacing the list clears the preview.
 * @returns {start(event, row?), clear(): boolean} with stable identity for the component's lifetime.
 */
export function useRowDragPreview(className,inheritedProperties) {
  let current=null;
  let dragging=false;
  const clear=()=>{
    const wasDragging=dragging;
    dragging=false;
    current?.remove();
    current=null;
    return wasDragging;
  };
  const preview={
    clear,
    start(event,row=event.currentTarget) {
      clear();
      dragging=true;
      const rect=row.getBoundingClientRect();
      const style=getComputedStyle(row);
      const copy=row.cloneNode(true);
      copy.removeAttribute('data-row-key');
      copy.tabIndex=-1;
      for(const control of copy.querySelectorAll('button, a[href], input, select, textarea, [tabindex], [contenteditable]')) control.tabIndex=-1;
      copy.style.color=style.color;
      copy.style.paddingInlineStart=style.paddingInlineStart;
      const image=row.ownerDocument.createElement('div');
      image.className=clsx(rowDragCss.preview,read(className));
      image.inert=true;
      image.setAttribute('aria-hidden','true');
      read(inheritedProperties)?.forEach(property=>{
        image.style.setProperty(property,style.getPropertyValue(property));
      });
      Object.assign(image.style,{
        left:`${String(-rect.width)}px`,width:`${String(rect.width)}px`,
        height:`${String(rect.height)}px`,font:style.font,
      });
      image.append(copy);
      row.ownerDocument.body.append(image);
      current=image;
      try {
        event.dataTransfer.setDragImage(image,event.clientX-rect.left,event.clientY-rect.top);
      } catch {
        // Browsers may reject a custom image; retain native dragging without the copy.
        image.remove();
        current=null;
      }
    },
  };
  // React rebuilt the callbacks (clearing the old preview) when className or the list changed, and on unmount.
  $effect(()=>{
    read(className);
    read(inheritedProperties);
    return ()=>{clear();};
  });
  return preview;
}
