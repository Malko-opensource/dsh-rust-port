<script>
  import {createBodyPortal} from './popup-dom.svelte.js';
  import { IconCloseOutlineRegular, IconWarningOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { attachModal } from './modal-layer.ts';
  import css from '../ported/packages/client/ui-primitives/src/client/Modal.module.css';
  import Content from './Content.svelte';

  let { open, onClose, title, closeLabel, description, children, footer, className, contentClassName,
    onKeyDownCapture, headless = false, backdropBlur = true, shortcutModal, tone } = $props();
  const portal=createBodyPortal();
  function layer(node) { return { destroy: attachModal(node, () => onClose()) }; }
</script>

<!-- No whitespace between tags: React renders none. children and footer are snippets or text. -->
{#if open}<div class={css.root} role="presentation" onkeydowncapture={onKeyDownCapture} use:portal><!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions (the dialog owns Escape and its close button) --><div class={css.mask} style:backdrop-filter={backdropBlur ? undefined : 'none'} aria-hidden="true" onclick={onClose}></div><div use:layer tabindex="-1" data-shortcut-modal={shortcutModal} class={[css.dialog, !headless && tone === 'warning' && css.warning, className]} role="dialog" aria-modal="true" aria-label={title}>{#if headless}<Content node={children} />{:else}<div class={[css.content, contentClassName]}><div class={css.header}><h2 class={css.title}>{#if tone === 'warning'}<IconWarningOutlineRegular size={18} className={css.warningIcon}/>{/if}{title}</h2><button type="button" class={css.close} aria-label={closeLabel} onclick={onClose}><IconCloseOutlineRegular size={14}/></button></div>{#if description !== undefined && description !== ''}<p class={css.description}>{description}</p>{/if}{#if children !== undefined}<div class={css.body}><Content node={children} /></div>{/if}</div>{#if footer !== undefined}<div class={css.footer}><Content node={footer} /></div>{/if}{/if}</div></div>{/if}
