<!-- Port of packages/client/ui-permission-presets/src/client/PermissionRow.tsx.
     Permission preference row: the default preset for subsequently created sessions. Current-session switches remain
     on the composer `/permission` control. Renders nothing when the host does not expose permission settings. -->
<script>
  import Menu from '../primitives/Menu.svelte';
  import RiskConfirmation from '../primitives/RiskConfirmation.svelte';
  import {primaryClick} from '../primitives/control-dom.js';
  import {IconChevronDownOutlineRegular} from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import {displayPermissionPreset, FULL_ACCESS_PRESET} from '../ported/packages/client/ui-permission-presets/src/client/presentation.ts';
  import css from '../ported/packages/client/ui-permission-presets/src/client/PermissionRow.module.css';

  /** Composed slot props: `load`/`select` and the `usePermission` hook (PermissionRowInjected), plus the locale seat. */
  let {load, select, usePermission, t} = $props();
  const state = $derived(usePermission(snapshot => snapshot));
  let open = $state(false);
  let confirmingFullAccess = $state(false);
  let acknowledged = $state(false);

  $effect(() => {
    void load();
  });

  $effect(() => {
    if (state.writable && state.status !== 'unavailable') return;
    open = false;
    acknowledged = false;
    confirmingFullAccess = false;
  });

  const selected = $derived(state.options.find(option => option.id === state.currentValue));
  const busy = $derived(state.status === 'loading' || state.status === 'saving' || confirmingFullAccess);
  /** @param option - one advertised default option. */
  const optionLabel = option => displayPermissionPreset(option.id, option.label, t);
  const label = $derived(selected !== undefined ? optionLabel(selected) : (busy ? t('loading') : t('unavailable')));
  const description = $derived(state.error ?? t('description'));
</script>

{#snippet anchor()}<button type="button" class={css.selector} aria-haspopup="menu" aria-expanded={open}
  disabled={busy || !state.writable || state.options.length === 0}
  onclick={primaryClick(() => { open = !open; })}>{label}<IconChevronDownOutlineRegular className={css.chevron} /></button>{/snippet}
{#if state.status !== 'unavailable'}<div class={css.row}><div class={css.rowText}><div class={css.title}>{t('title')}</div><div class={css.desc} role={state.error === null ? undefined : 'alert'}>{description}</div></div><Menu
  {open}
  onClose={() => { open = false; }}
  items={state.options.map(option => ({id:option.id, label:optionLabel(option)}))}
  selectedId={state.currentValue}
  onSelect={(id) => {
    open = false;
    if (id === state.currentValue) return;
    if (id === FULL_ACCESS_PRESET) {
      acknowledged = false;
      confirmingFullAccess = true;
      return;
    }
    void select(id);
  }}
  align="end"
  portal
  {anchor} /></div><RiskConfirmation
  open={confirmingFullAccess}
  title={t('confirm.title')}
  description={t('confirm.description')}
  acknowledgeLabel={t('confirm.acknowledge')}
  cancelLabel={t('confirm.cancel')}
  closeLabel={t('close')}
  confirmLabel={t('confirm.enable')}
  {acknowledged}
  disabled={!state.writable || state.status === 'saving'}
  onAcknowledgedChange={value => { acknowledged = value; }}
  onCancel={() => {
    acknowledged = false;
    confirmingFullAccess = false;
  }}
  onConfirm={() => {
    acknowledged = false;
    confirmingFullAccess = false;
    void select(FULL_ACCESS_PRESET);
  }} />{/if}
