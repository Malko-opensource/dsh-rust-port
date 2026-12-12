<script>
  import {sidebarPortalListeners} from '../sidebar-portal.js';
  const listenInSidebar=sidebarPortalListeners();
  import {portalOwnerRegistration} from './popup-dom.svelte.js';
  const portalOwner=portalOwnerRegistration();
  import { getContext, onDestroy } from 'svelte';
  import { rendererDocument } from '../document-context.js';
  let { children, onKeyDown, onKeyDownCapture, page:boundPage } = $props();
  const page = boundPage ?? getContext(rendererDocument) ?? document;
  let anchor, wrapper;
  let attached = $state(false);
  function position(layer) {
    wrapper = layer;
    const owner = anchor?.closest('[data-plugin]')?.getAttribute('data-plugin');
    if (owner != null) layer.setAttribute('data-plugin', owner);
    else layer.removeAttribute('data-plugin');
    page.body.appendChild(layer);
    const stop=listenInSidebar(layer);
    const release=portalOwner?.(layer);
    attached = true;
    return { destroy() { release?.(); stop?.(); layer.remove(); } };
  }
  $effect(() => {
    const bubble = onKeyDown, capture = onKeyDownCapture;
    const onBubble = event => bubble?.(event), onCapture = event => capture?.(event);
    if (bubble) page.addEventListener('keydown', onBubble);
    if (capture) page.addEventListener('keydown', onCapture, true);
    return () => {
      if (bubble) page.removeEventListener('keydown', onBubble);
      if (capture) page.removeEventListener('keydown', onCapture, true);
    };
  });
  function trackSource(node) {
    // Svelte updates attributes without rerendering the subtree. Follow the
    // source's nearest package marker when it or its ancestors move.
    const update = () => {
      const owner = node.closest('[data-plugin]')?.getAttribute('data-plugin');
      if (!wrapper) return;
      if (owner == null) { if (wrapper.hasAttribute('data-plugin')) wrapper.removeAttribute('data-plugin'); }
      else if (wrapper.getAttribute('data-plugin') !== owner) wrapper.setAttribute('data-plugin', owner);
    };
    anchor = node;
    const Observer = page.defaultView?.MutationObserver ?? MutationObserver;
    const observer = new Observer(update);
    observer.observe(page.documentElement, { childList:true, subtree:true, attributes:true, attributeFilter:['data-plugin'] });
    return { destroy() { observer.disconnect(); } };
  }
  onDestroy(() => { wrapper?.remove(); });
</script>
<!-- No whitespace between or inside the nodes: it would stay behind at the source (React's createPortal leaves no
     text there) or land in the portal. The style text matches React's serialization of {display: 'contents'}. -->
<template use:trackSource></template><div data-document-portal="" style="display: contents;" use:position>{#if attached}{@render children?.()}{/if}</div>
