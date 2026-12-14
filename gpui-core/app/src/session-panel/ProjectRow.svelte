<!-- Port of ProjectRow (packages/client/ui-session-panel/src/client/ProjectRow.tsx @ 841f76d): the Environment row
     naming the Session's working folder, its name then its parent folder, with the label and the full path in the
     tooltip. The folder is the Session's `workingDirectory` projection; before it arrives or when it records none, the
     directory the Session was created in, else the Workspace that lists the Session. Paths under the Host account home
     start with `~`. The row and its More button open the directory context menu. Nothing renders before the directory
     is known. `useContextMenu().getTriggerProps` returns React-named handlers, mapped by nativeControlProps;
     renderFactorySlot returns the request FactoryOutlet renders. -->
<script>
  import FactoryOutlet from '../FactoryOutlet.svelte';
  import Tooltip from '../primitives/Tooltip.svelte';
  import { nativeControlProps } from '../primitives/control-dom.js';
  import { IconFolderCloseRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { abbreviateHomePath, pathPartsOf } from '../ported/packages/util/workspace-path/src/index.ts';
  import css from '../ported/packages/client/ui-session-panel/src/client/ProjectRow.module.css';
  let { sessionId, useProjection, useWorkspaces, useSessions, useHost, useContextMenu, renderFactorySlot, t } = $props();
  const ROOT = /^(?:[/\\]|[A-Za-z]:[/\\])$/;
  const current = $derived(useProjection('workingDirectory'));
  const createdIn = $derived(useSessions(snapshot => snapshot.byId[sessionId]?.cwd));
  const workspacePath = $derived(useWorkspaces(snapshot => snapshot.items.find(item => item.sessionIds.includes(sessionId))?.path));
  const home = $derived(useHost(facts => facts.home));
  const getTriggerProps = $derived(useContextMenu().getTriggerProps);
  const path = $derived(current ?? createdIn ?? workspacePath);
  const shown = $derived(path === undefined ? undefined : abbreviateHomePath(path, home));
  const parts = $derived(shown === undefined ? undefined : pathPartsOf(shown));
  const parent = $derived(parts === undefined ? '' : ROOT.test(parts.directory) ? parts.directory : parts.directory.replace(/[/\\]+$/, ''));
  const target = $derived(path === undefined ? undefined : { kind: 'directory', value: { sessionId, path } });
</script>
{#if path !== undefined}<div {...nativeControlProps(getTriggerProps(target))} data-session-panel-row="" data-session-panel-project=""><span
  data-row-part="body"><span data-row-part="icon" aria-hidden="true"><IconFolderCloseRegular size={16} /></span><span data-row-part="content"><Tooltip
  label={`${t('project.label')}\n${shown}`} side="left" delayMs={500}>{#snippet children(attach, events)}<span class={css.folder} tabindex="0"
  {@attach attach} {...events({})}><span class={css.name}>{parts.name}</span>{#if parent !== ''}<span class={css.parent}>{parent}</span>{/if}</span>{/snippet}</Tooltip></span></span><span
  data-row-part="menu"><FactoryOutlet request={renderFactorySlot('contextMenu.button', { target, label: t('project.actions') })} /></span></div>{/if}
