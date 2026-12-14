<script>
// Port of InspectorPage (bottom/page.tsx): window-local Inspector frontend in the layout's bottom slot. The iframe
// mounts on first open and is retained while collapsed; bindFrame owns its keyboard routing.
import Button from '../../primitives/Button.svelte';
import Tooltip from '../../primitives/Tooltip.svelte';
import { IconCloseOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
import InspectorResizeHandle from './InspectorResizeHandle.svelte';
import css from '../../ported/packages/experimental/inspector/src/client/bottom/page.module.css';
let { t, frontendUrl, close, bindFrame, usePanel } = $props();
const state = $derived(usePanel(value => value));
let height = $state(45);
const panelId = $props.id();
function frameRef(frame) {
  const release = bindFrame(frame);
  return () => { release?.(); };
}
</script>
<section id={panelId} class={css.panel} style="--inspector-height: {height}dvh"
  hidden={state !== 'visible'} aria-label={t('title')} data-inspector-panel="true">{#if state === 'visible'}<InspectorResizeHandle {height} onResize={(value) => { height = value; }} label={t('resize')} {panelId} />{/if}<header class={css.header}><span>{t('title')}</span><Tooltip label={t('close')} side="top" portal>{#snippet children(attach, anchorEvents)}<Button variant="ghost" size="sm" className={css.close} aria-label={t('close')} {attach} {...anchorEvents({ onclick: close })}>{#snippet icon()}<IconCloseOutlineRegular size={14} />{/snippet}</Button>{/snippet}</Tooltip></header>{#if state !== 'unopened'}<iframe {@attach frameRef} class={css.page} src={frontendUrl} title={t('frameTitle')}
  name="dsh-nodejs-inspector" referrerpolicy="no-referrer" data-inspector-devtools="true"></iframe>{/if}</section>
