<script>
import { primaryClick } from './control-dom.js';
  import {createBodyPortal,ownerCapture,ownerForwarding,providePortalOwner} from './popup-dom.svelte.js';
  import { IconCloseOutlineRegular, IconWarningOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { attachModal } from './modal-layer.ts';
  import css from '../ported/packages/client/ui-primitives/src/client/Modal.module.css';
  import Content from './Content.svelte';

  let { open, onClose, title, closeLabel, description, children, footer, className, contentClassName,
    onKeyDownCapture, headless = false, backdropBlur = true, shortcutModal, tone } = $props();
  const portal=createBodyPortal();
  // Body portals created inside the dialog (an open Menu, a HoverCard) are part of its React tree: keys pressed in
  // them reach onKeyDownCapture before their own handlers, as React's capture phase on the root does.
  providePortalOwner(node => {
    const capture = ownerCapture(event => onKeyDownCapture?.(event));
    node.addEventListener('keydown', capture, true);
    return () => node.removeEventListener('keydown', capture, true);
  });
  // One action on the root moves it to <body> first and only then registers the dialog layer, which focuses the
  // initial control: moving a focused node drops its focus (and leaves the automatic-focus marker behind). Own
  // capture is registered after the enclosing owner's, so nested dialogs see keys outer first, as React's capture, and
  // an outer handler's stopPropagation() keeps the event from inner ones (ownerCapture).
  // Where the dialog was rendered: clicks inside it reach the owners there after the dialog's own handlers, as React
  // delivers portal events through the component tree (a dock pane focuses itself on a click inside its dialog).
  let home = null;
  function mount(node) {
    home = node.parentNode;
    const moved = portal(node);
    const dialog = node.querySelector(':scope > [role="dialog"]');
    const capture = ownerCapture(event => onKeyDownCapture?.(event));
    node.addEventListener('keydown', capture, true);
    const detach = attachModal(dialog, () => onClose());
    return { destroy() { detach(); node.removeEventListener('keydown', capture, true); moved.destroy(); } };
  }
</script>

<!-- No whitespace between tags: React renders none. children and footer are snippets or text. -->
{#if open}<div class={css.root} role="presentation" use:mount {...ownerForwarding(() => home)}><!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions (the dialog owns Escape and its close button) --><div class={css.mask} style:backdrop-filter={backdropBlur ? undefined : 'none'} aria-hidden="true" onclick={primaryClick(onClose)}></div><div tabindex="-1" data-shortcut-modal={shortcutModal} class={[css.dialog, !headless && tone === 'warning' && css.warning, className]} role="dialog" aria-modal="true" aria-label={title}>{#if headless}<Content node={children} />{:else}<div class={[css.content, contentClassName]}><div class={css.header}><h2 class={css.title}>{#if tone === 'warning'}<IconWarningOutlineRegular size={18} className={css.warningIcon}/>{/if}{title}</h2><button type="button" class={css.close} aria-label={closeLabel} onclick={primaryClick(onClose)}><IconCloseOutlineRegular size={14}/></button></div>{#if description !== undefined && description !== ''}<p class={css.description}>{description}</p>{/if}{#if children !== undefined}<div class={css.body}><Content node={children} /></div>{/if}</div>{#if footer !== undefined}<div class={css.footer}><Content node={footer} /></div>{/if}{/if}</div></div>{/if}
