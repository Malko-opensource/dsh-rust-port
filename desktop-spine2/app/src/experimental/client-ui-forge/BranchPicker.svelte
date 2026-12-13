<!-- Port of BranchPicker in client-ui-forge/src/client/BranchPicker.tsx: the trigger that names the choice and a searchable menu of grouped rows above a note. -->
<script>
  import clsx from 'clsx';
  import Menu from '../../primitives/Menu.svelte';
  import MenuItemButton from '../../primitives/MenuItemButton.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import {
    IconBranchOutlineRegular, IconCheckOutlineRegular, IconChevronDownOutlineRegular, IconWarningTriangleOutlineRegular,
  } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import BranchSearchStatus from './BranchSearchStatus.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/BaseMenu.module.css';
  let { state, label, name, missing, anchorClassName, triggerMark, menuMark, searchLabel, status, groups, chosen, choose, note } = $props();
  const pick = (option) => {
    state.close();
    if (option.key !== chosen) choose(option.value);
  };
</script>
{#snippet branchIcon()}<IconBranchOutlineRegular size={14} />{/snippet}
{#snippet anchor()}<Tooltip {label} side="bottom" portal delayMs={500}>{#snippet children(attach, events)}<button type="button" class={clsx(css.trigger, missing && css.missing)} aria-haspopup="menu" aria-expanded={state.shown} aria-label={label} {...triggerMark} use:attach {...events({ onclick: state.toggle })}>{#if missing}<IconWarningTriangleOutlineRegular size={12} className={css.warning} />{/if}<span class={css.triggerName}>{name}</span><IconChevronDownOutlineRegular size={12} /></button>{/snippet}</Tooltip>{/snippet}
{#snippet rows()}<div class={css.root} {...menuMark}><div class={css.rows}>{#if status != null}<BranchSearchStatus {status} />{:else}{#each groups as group (group.id)}<div role="group" aria-label={group.label}>{#if group.plain !== true}<div class={css.label} role="presentation">{group.label}</div>{/if}{#each group.options as option (option.key)}{@const selected = option.key === chosen}<MenuItemButton icon={branchIcon} current={selected} onSelect={() => { pick(option); }}>{#snippet children()}<span class={css.option} title={option.title}><span class={css.name}>{option.name}</span>{#if option.tag !== undefined}<span class={css.tag}>{option.tag}</span>{/if}{#if selected}<IconCheckOutlineRegular size={14} className={css.check} />{/if}</span>{/snippet}</MenuItemButton>{/each}</div>{/each}{/if}</div><div class={css.note}>{note}</div></div>{/snippet}
<Menu open={state.shown} portal dense align="start" className={anchorClassName} listClassName={css.menu} onClose={state.close} search={{ label: searchLabel, value: state.query, onChange: state.setQuery, skipAutoFocusOnTouch: true }} {anchor} children={rows} />
