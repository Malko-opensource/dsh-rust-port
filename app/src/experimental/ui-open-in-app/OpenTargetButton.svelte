<!-- Port of packages/client/ui-open-in-app/src/client/OpenTargetButton.tsx: identical split buttons for files and
     directories. File reveal always stays last; it is the default only when no application is registered. Settled
     outcomes go to the seat the control reports to (props.report). -->
<script>
  import { primaryClick } from '../../primitives/control-dom.js';
  import Menu from '../../primitives/Menu.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { IconChevronDownOutlineRegular, IconFolderOpenOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/client/ui-open-in-app/src/client/OpenTargetButton.module.css';
  import ApplicationIcon from './ApplicationIcon.svelte';
  import { openTargetGesture } from './open-target-gesture.js';

  let props = $props();
  let menuOpen = $state(false);
  let pending = $state(false);
  const gesture = openTargetGesture(value => { pending = value; });
  const act = operation => gesture(props.execute, props.report, operation);
  // Files open through an application whenever one is registered: the OS-marked default when the Host reported one,
  // else the first entry in the Shell's preference order. Reveal is only promoted with no registered application, so a
  // missing default marker never hides the applications behind it.
  const preferred = $derived(props.kind === 'file'
    ? props.applications.find(app => app.id === props.defaultId) ?? props.applications[0]
    : props.applications.find(app => app.id === props.defaultId));
  const disabled = $derived(pending || props.busy === true || props.loading === true);
  const hasMenu = $derived(props.loading === true || props.failed || props.applications.length + (props.kind === 'file' ? 1 : 0) > 1);
  const revealDefault = $derived(props.kind === 'file' && preferred === undefined && props.loading !== true);
  const primaryLabel = $derived(preferred === undefined ? props.t('path.reveal') : props.t('open.title', { app: preferred.name }));
  const size = $derived(props.prominent ? 18 : 13);
  const compactFile = $derived(props.kind === 'file' && !props.prominent ? '' : undefined);
  function run(operation) { menuOpen = false; act(operation); }
  function primary() {
    if (revealDefault) { run({ kind: 'reveal' }); return; }
    // The Host's default marker is best effort. With none, request the application this control names instead of
    // letting the OS resolve the association again.
    if (preferred !== undefined && preferred.id !== props.defaultId) { run({ kind: 'application', id: preferred.id }); return; }
    run({ kind: 'default' });
  }
  const items = $derived([
    ...props.applications.map(app => ({
      id: `app:${app.id}`,
      icon: (anchor) => menuIcon(anchor, () => app.icon),
      label: app.id === preferred?.id ? props.t('path.appDefault', { app: app.name }) : app.name,
    })),
    ...(props.failed ? [{ id: 'unavailable', label: props.t('path.appsError'), disabled: true }] : []),
  ]);
  const footer = $derived(props.kind === 'file' ? [{
    id: 'reveal', icon: folderIcon,
    label: revealDefault ? props.t('path.appDefault', { app: props.t('path.reveal') }) : props.t('path.reveal'),
  }] : []);
</script>

{#snippet menuIcon(source)}{#key source}<ApplicationIcon {source} />{/key}{/snippet}
{#snippet folderIcon()}<IconFolderOpenOutlineRegular />{/snippet}
{#snippet anchor()}<div class={css.split} data-open-target={props.kind} data-size={props.prominent ? 'large' : 'compact'} data-open-path={compactFile} data-state={disabled ? 'busy' : 'idle'}><Tooltip portal label={primaryLabel} shortcutKeys={props.shortcut?.keys} side="bottom" delayMs={500}>{#snippet children(attach, events)}<button type="button" class={css.main} {disabled} aria-label={props.prominent ? undefined : primaryLabel} aria-keyshortcuts={props.shortcut?.aria} data-open-path-open={compactFile} data-open-path-unpreviewable={props.prominent ? '' : undefined} use:attach {...events({ onclick: primary })}>{#if props.loading === true && preferred === undefined}<span class={css.skeleton} data-open-target-skeleton aria-hidden="true" style:width="{size}px" style:height="{size}px"></span>{:else if revealDefault}<IconFolderOpenOutlineRegular {size} />{:else}{#key preferred?.icon}<ApplicationIcon source={preferred?.icon ?? null} {size} />{/key}{/if}{#if props.prominent}{revealDefault ? props.t('path.reveal') : props.t('path.open')}{/if}</button>{/snippet}</Tooltip>{#if hasMenu}<button type="button" class={css.chevron} {disabled} aria-haspopup="menu" aria-expanded={menuOpen && !disabled} aria-label={props.t('path.more')} data-open-path-more={compactFile} onclick={primaryClick(() => { if (!menuOpen) props.refresh?.(); menuOpen = !menuOpen; })}><IconChevronDownOutlineRegular size={props.prominent ? 14 : 10} /></button>{/if}</div>{/snippet}
<Menu className={css.menuAnchor} open={menuOpen && !disabled && hasMenu} autoFocus portal dense align="end" onClose={() => { menuOpen = false; }} {items} {footer} onSelect={(id) => { run(id === 'reveal' ? { kind: 'reveal' } : { kind: 'application', id: id.slice(4) }); }} {anchor} />
