<!-- Port of packages/client/ui-permission-presets/src/client/PermissionSelect.tsx: the composer's current-session
     permission chip (`conversation.input.permission`). One flat menu over the process catalog, the Session's
     `permissions` projection marks the current value, Full access and Auto review pass the explicit risk gate, and a
     pick submits through the injected command writer. Renders nothing until both sources are present. -->
<script>
  import clsx from 'clsx';
  import Menu from '../primitives/Menu.svelte';
  import RiskConfirmation from '../primitives/RiskConfirmation.svelte';
  import {primaryClick} from '../primitives/control-dom.js';
  import {IconChevronDownOutlineRegular} from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import {
    PermissionIconAutoReviewMedium, PermissionIconAutoReviewRegular, PermissionIconFullAccessMedium,
    PermissionIconFullAccessRegular, PermissionIconReadOnlyMedium, PermissionIconReadOnlyRegular,
    PermissionIconWorkspaceWriteMedium, PermissionIconWorkspaceWriteRegular,
  } from '../projected-ui/packages/client/ui-primitives/src/client/PermissionIcon/index.js';
  import {
    AUTO_REVIEW_PRESET as AUTO_REVIEW,
    displayPermissionPreset,
    FULL_ACCESS_PRESET as FULL_ACCESS,
  } from '../ported/packages/client/ui-permission-presets/src/client/presentation.ts';
  import css from '../ported/packages/client/ui-permission-presets/src/client/PermissionSelect.module.css';

  /** Owner `locked`, the injected `select` and `usePermissionCatalog`, the Session's `useProjection`, the locale seat. */
  let {locked, select, usePermissionCatalog, useProjection, t} = $props();

  /* Permission glyphs follow currentColor so the trigger and menu rows tint the
     shared product artwork with their own text color. */
  const permissionGlyphs = new Map([
    ['read-only', {menu:PermissionIconReadOnlyRegular, trigger:PermissionIconReadOnlyMedium}],
    ['workspace-write', {menu:PermissionIconWorkspaceWriteRegular, trigger:PermissionIconWorkspaceWriteMedium}],
    [FULL_ACCESS, {menu:PermissionIconFullAccessRegular, trigger:PermissionIconFullAccessMedium}],
    [AUTO_REVIEW, {menu:PermissionIconAutoReviewRegular, trigger:PermissionIconAutoReviewMedium}],
  ]);

  /** Glyph for a permission value and surface; host-configured names outside the design set get none. */
  function permissionGlyph(value, surface) {
    return permissionGlyphs.get(value)?.[surface];
  }

  function permissionLabel(value, name) {
    if (value === AUTO_REVIEW) return t('auto.label');
    return displayPermissionPreset(value, name, key => t(key));
  }

  function optionBadge(value) {
    return value === AUTO_REVIEW ? t('auto.badge') : undefined;
  }

  /** Resolve locale-owned copy for the shipped Auto option; preserve host copy for other presets. */
  function optionDescription(option) {
    return option.value === AUTO_REVIEW ? t('auto.description') : option.description;
  }

  const selection = $derived(useProjection('permissions'));
  const catalog = $derived(usePermissionCatalog(state => state.value));
  let pick = $state(null);
  let open = $state(false);
  let confirmation = $state(null);
  let acknowledged = $state(false);

  $effect(() => {
    if (!locked && selection !== undefined && catalog !== null
      && (confirmation === null || catalog.options.some(option => option.value === confirmation))) return;
    open = false;
    acknowledged = false;
    confirmation = null;
  });

  const currentValue = $derived(selection === undefined || catalog === null ? undefined
    : pick !== null && catalog.options.some(option => option.value === pick) ? pick : selection.currentValue);
  const current = $derived(catalog?.options.find(option => option.value === currentValue));
  const currentLabel = $derived(currentValue === undefined ? '' : current === undefined
    ? permissionLabel(currentValue, currentValue)
    : permissionLabel(current.value, current.name));
  const busy = $derived(pick !== null || confirmation !== null);
  const triggerGlyph = $derived(currentValue === undefined ? undefined : permissionGlyph(currentValue, 'trigger'));

  const items = $derived(catalog === null ? [] : catalog.options.map((option) => {
    const icon = permissionGlyph(option.value, 'menu');
    const label = permissionLabel(option.value, option.name);
    const badge = optionBadge(option.value);
    return {
      id:option.value,
      label:badge === undefined ? label : badgedLabel,
      ...icon === undefined ? {} : {icon:glyphSnippets.get(icon)},
    };
  }));

  const submit = (id) => {
    pick = id;
    void select(id)
      .catch(() => false)
      .then(() => { pick = null; });
  };

  const choose = (id) => {
    open = false;
    if (id === selection.currentValue) return;
    if (id === FULL_ACCESS || id === AUTO_REVIEW) {
      acknowledged = false;
      confirmation = id;
      return;
    }
    submit(id);
  };

  const closeConfirmation = () => {
    acknowledged = false;
    confirmation = null;
  };

  const confirmSelection = (id) => {
    closeConfirmation();
    submit(id);
  };

  const confirmationTitle = $derived(confirmation === AUTO_REVIEW ? t('auto.confirm.title') : t('confirm.title'));
  const confirmationDescription = $derived(confirmation === AUTO_REVIEW ? t('auto.confirm.description') : t('confirm.description'));
  const confirmationAcknowledge = $derived(confirmation === AUTO_REVIEW ? t('auto.confirm.acknowledge') : t('confirm.acknowledge'));
  const confirmationEnable = $derived(confirmation === AUTO_REVIEW ? t('auto.confirm.enable') : t('confirm.enable'));

  // Menu rows take renderables: one snippet per design glyph, and the badged label (only the Auto option has a badge).
  const glyphSnippets = new Map([
    [PermissionIconReadOnlyRegular, readOnlyGlyph],
    [PermissionIconWorkspaceWriteRegular, workspaceWriteGlyph],
    [PermissionIconFullAccessRegular, fullAccessGlyph],
    [PermissionIconAutoReviewRegular, autoReviewGlyph],
  ]);
</script>

{#snippet readOnlyGlyph()}<PermissionIconReadOnlyRegular />{/snippet}
{#snippet workspaceWriteGlyph()}<PermissionIconWorkspaceWriteRegular />{/snippet}
{#snippet fullAccessGlyph()}<PermissionIconFullAccessRegular />{/snippet}
{#snippet autoReviewGlyph()}<PermissionIconAutoReviewRegular />{/snippet}
{#snippet badgedLabel()}{@const label = permissionLabel(AUTO_REVIEW, AUTO_REVIEW)}{@const badge = optionBadge(AUTO_REVIEW)}<span class={css.optionLabel} aria-label={`${label} ${badge}`}><span class={css.optionLabelText}>{label}</span><span class={css.badge}>{badge}</span></span>{/snippet}
{#snippet anchor()}{@const TriggerGlyph = triggerGlyph}<button type="button" class={css.trigger}
  aria-label={t('mode', {name:currentLabel})}
  title={current === undefined ? undefined : optionDescription(current)}
  disabled={locked || busy}
  onclick={primaryClick(() => { open = !open; })}>{#if TriggerGlyph !== undefined}<span class={css.triggerIcon} aria-hidden="true"><TriggerGlyph /></span>{/if}<span class={css.triggerLabel}>{currentLabel}</span><span class={clsx(css.chevron, open && css.chevronOpen)} aria-hidden="true"><IconChevronDownOutlineRegular /></span></button>{/snippet}
{#if selection !== undefined && catalog !== null}<Menu
  {open}
  {items}
  selectedId={currentValue}
  onSelect={choose}
  onClose={() => { open = false; }}
  side="top"
  portal
  {anchor} />{#if confirmation !== null}<RiskConfirmation
  open
  title={confirmationTitle}
  description={confirmationDescription}
  acknowledgeLabel={confirmationAcknowledge}
  cancelLabel={t('confirm.cancel')}
  closeLabel={t('close')}
  confirmLabel={confirmationEnable}
  {acknowledged}
  disabled={locked}
  onAcknowledgedChange={value => { acknowledged = value; }}
  onCancel={closeConfirmation}
  onConfirm={() => { confirmSelection(confirmation); }} />{/if}{/if}
