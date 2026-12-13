<script>
import MenuItemButton from './primitives/MenuItemButton.svelte';
import Tooltip from './primitives/Tooltip.svelte';
import Button from './primitives/Button.svelte';
import css from './ported/packages/client/ui-entry-customization/src/client/EntryMenu.module.css';
import {IconCheckOutlineRegular,IconPinOutlineRegular,IconPluginPinwheelOutlineRegular,IconPlusOutlineRegular} from './ported/packages/client/ui-primitives/src/client/icons/index.ts';
let {
  entries, onOpen, onPinnedChange, region, onDismiss, usePluginNavigation, browsePlugins, createPlugin, t, renderFactorySlot,
}=$props();
const moreEntries=$derived(region === 'sidebar' ? entries.filter(entry => !entry.pinned) : region === 'conversation' ? entries : []);
const browsable=$derived(usePluginNavigation(present => present));
</script>
{#each moreEntries as entry (entry.id)}<div class={region === 'sidebar' ? css.sidebarEntry : undefined}>{#snippet entryIcon0()}<span class={css.entryIcon} aria-hidden="true">{@render renderFactorySlot('sidebar.panel.icon', { id: entry.id, size: 16, active: entry.active === true })}</span>{/snippet}<MenuItemButton current={entry.active === true} icon={region === 'sidebar' ? entryIcon0 : undefined} onSelect={() => { onDismiss(); onOpen(entry.id) }}><span class={css.entryName}><span class={css.entryTitle}>{entry.label}</span>{#if entry.active === true}<IconCheckOutlineRegular size={16} className={css.activeMark}></IconCheckOutlineRegular>{/if}</span></MenuItemButton>{#if region === 'sidebar'}<span class={css.pinAnchor}><Tooltip label={t('pinTooltip')} side="bottom" align="end" delayMs={500} portal>{#snippet children(attach,events)}<Button size="sm" role="menuitem" className={css.pinButton} aria-label={t('pin', { name: entry.label })} {attach} {...events({onclick:() => { onDismiss(); onPinnedChange(entry.id, true) }})}><IconPinOutlineRegular size={14}></IconPinOutlineRegular></Button>{/snippet}</Tooltip></span>{/if}</div>{/each}{#if browsable}{#snippet entryIcon1()}<IconPluginPinwheelOutlineRegular size={16}></IconPluginPinwheelOutlineRegular>{/snippet}<MenuItemButton separatorBefore={moreEntries.length > 0} icon={entryIcon1} onSelect={() => { onDismiss(); browsePlugins() }}>{t('install')}</MenuItemButton>{/if}{#snippet entryIcon2()}<IconPlusOutlineRegular size={16}></IconPlusOutlineRegular>{/snippet}<MenuItemButton icon={entryIcon2} separatorBefore={!browsable && moreEntries.length > 0} onSelect={() => { onDismiss(); createPlugin() }}>{t('create')}</MenuItemButton>
