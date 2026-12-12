<!-- Port of client-ui-forge/src/client/WorktreeToggle.tsx: the New Session option to start the Session in a new worktree. -->
<script>
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { IconBranchOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import WorktreeMenu from './WorktreeMenu.svelte';
  import WorktreeNameDialog from './WorktreeNameDialog.svelte';
  import { baseTextOf, LOCAL_REF_PREFIX, namedTipOf, optionOf } from './worktree-option.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/WorktreeToggle.module.css';
  import { initialChecked } from './field-defaults.js';
  // usePanel(selector) is the bound panel snapshot hook (a reactive read in Svelte).
  let { usePanel, request, cancel, bases, t } = $props();
  const state = $derived(usePanel(snapshot => snapshot.state));
  let pending = $state(null);
  let naming = $state(false);
  const option = $derived(optionOf(state));
  const held = $derived(state?.worktree.creation !== null);
  const requested = $derived(pending ?? state?.worktree.request !== null);
  const usable = $derived(option?.blocker === null);
  const disabled = $derived(held || pending !== null || (!usable && !requested));
  const currentRef = $derived(option?.current == null ? null : `${LOCAL_REF_PREFIX}${option.current}`);
  const current = $derived(option?.current ?? (option?.commit == null ? t('checkout.detached') : t('worktree.detachedTip', { commit: option.commit })));
  const from = $derived(state?.worktree.request == null ? currentRef : state.worktree.request.from);
  const name = $derived(state?.worktree.request?.name ?? null);
  const branchText = $derived(requested ? (name === null ? baseTextOf(from, t) : namedTipOf(name, from, t)) : current);
  const branchTip = $derived(requested || option?.current == null ? branchText : t('worktree.currentBranchTip', { branch: option.current }));
  const change = (checked) => {
    pending = checked;
    void (checked ? request(currentRef, null) : cancel()).then(() => { pending = null; });
  };
</script>
{#if state !== null && option !== undefined}<span class={css.root} data-forge-worktree="">{#if requested && usable}<WorktreeMenu {from} {name} {held} {bases} {t} choose={(ref) => { void request(ref, name); }} nameBranch={() => { naming = true; }} />{:else}<Tooltip label={branchTip} side="bottom" portal openOnClick>{#snippet children(attach, events)}<button type="button" class={css.current} aria-label={branchTip} data-forge-current-branch={requested ? undefined : ''} data-forge-base-branch={requested ? '' : undefined} use:attach {...events({})}><IconBranchOutlineRegular size={14} /><span class={css.baseLabel}>{branchText}</span></button>{/snippet}</Tooltip>{/if}<Tooltip label={option.blocker === null ? t('worktree.hint') : t(`worktree.blocked.${option.blocker}`)} side="bottom" delayMs={500}>{#snippet children(attach, events)}<label class={css.toggle} data-disabled={disabled ? '' : undefined} use:attach {...events({})}><input type="checkbox" class={css.checkbox} checked={requested} {@attach initialChecked(() => requested)} {disabled} onchange={(event) => { const next = event.currentTarget.checked; event.currentTarget.checked = requested; change(next); }} />{t('worktree.label')}</label>{/snippet}</Tooltip>{#if naming && requested}<WorktreeNameDialog mode="name" initial={name ?? state.worktree.namePrefix} prefix={state.worktree.namePrefix} {from} named={name !== null} submit={next => request(from, next)} close={() => { naming = false; }} {t} />{/if}</span>{/if}
