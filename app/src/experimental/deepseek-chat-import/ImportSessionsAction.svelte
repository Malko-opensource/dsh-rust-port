<script>
// Port of ImportSessionsAction (packages/experimental/deepseek-chat-import/src/client/ImportSessions.tsx): wraps the
// New-session row content (HOC children snippet) with the import trigger after it and, while open, its dialog.
import clsx from 'clsx';
import css from '../../ported/packages/experimental/deepseek-chat-import/src/client/ImportSessions.module.css';
import Tooltip from '../../primitives/Tooltip.svelte';
import { IconUploadOutlineMedium, IconUploadOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
import ImportDialog from './ImportDialog.svelte';
let props = $props();
const allowed = $derived(props.useRemoteAccess('deepseekChatImport/limits'));
let open = $state(false);
</script>
<!-- A Peer that may not import still gets the New-session button: the layer adds nothing to it. -->
{@render props.children?.()}{#if allowed}<Tooltip label={props.t('action.label')} delayMs={500} side={props.wide ? 'bottom' : 'right'}>{#snippet children(attach, events)}<button type="button" class={clsx(css.trigger, props.wide && css.wide)} aria-label={props.t('action.label')} use:attach {...events({ onclick: () => { open = true; } })}>{#if props.wide}<IconUploadOutlineMedium size={14} />{:else}<IconUploadOutlineRegular size={18} />{/if}</button>{/snippet}</Tooltip>{#if open}<ImportDialog {...props} onClose={() => { open = false; }} />{/if}{/if}
