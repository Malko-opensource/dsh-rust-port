<script>
import {classifyFileType} from "../ported/packages/client/ui-primitives/src/client/file-classification.js";
import {controlRef} from "../primitives/control-dom.js";
import {nativeControlProps} from "../primitives/control-dom.js";
import {primaryClick} from "../primitives/control-dom.js";
import clsx from "clsx";
import css from "../ported/packages/client/ui-sidebar-files/src/client/FileTree.module.css";
import Name from "./TreeName.svelte";
import {IconFolderOpenRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconFolderCloseRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import Level from "./TreeLevel.svelte";
import FileTypeIcon from "../primitives/FileTypeIcon.svelte";
let { node, tree }=$props();
let { input, Accessory } = $derived(tree);
let { entry, kind } = $derived(node);
let hidden = $derived(entry.meta?.hidden === true && css.hidden);
let expanded = $derived(tree.expanded.has(entry.path));
let current = $derived(entry.path === input.current);
let file = $derived(kind === 'file');
</script>
{#snippet label()}<Name name={entry.name} highlight={input.highlight}></Name>{/snippet}
{#if kind === 'directory'}<li class={css.item} data-files-entry={"directory"} data-files-path={entry.path}><div class={css.row}><button type={"button"} class={clsx(css.action, hidden)} aria-expanded={expanded} onclick={primaryClick(() => { input.onToggle(entry, !expanded); })} {...nativeControlProps(input.rowTriggerProps?.(entry, 'directory') ?? {})}>{#if expanded}<IconFolderOpenRegular className={css.icon}></IconFolderOpenRegular>{:else}<IconFolderCloseRegular className={css.icon}></IconFolderCloseRegular>{/if}{@render label()}</button><div class={css.accessory}><Accessory entry={entry}></Accessory></div></div>{#if expanded}<ul class={css.level}><Level path={entry.path} tree={tree}></Level></ul>{/if}</li>{:else}{#if kind === 'file' && input.canOpen?.(entry) !== false}<li class={css.item} data-files-entry={"file"} data-files-path={entry.path}><div class={clsx(css.row, current && css.current)}><button type={"button"} class={clsx(css.action, hidden)} aria-current={current || undefined} {@attach controlRef(current ? input.currentRef : undefined)} {...nativeControlProps(input.rowTriggerProps?.(entry, 'file') ?? {})} onclick={primaryClick(() => { input.onOpen(entry); })}><FileTypeIcon kind={classifyFileType(entry.name)} size={16} className={css.fileIcon}></FileTypeIcon>{@render label()}</button><div class={css.accessory}><Accessory entry={entry}></Accessory></div></div></li>{:else}<li class={css.item} data-files-entry={kind} data-files-path={entry.path}><div class={clsx(css.row, css.inactive)}><span class={clsx(css.action, hidden, css.other)} aria-disabled={"true"} title={tree.t(file ? 'entry.noViewer' : 'entry.other')}>{#if file}<FileTypeIcon kind={classifyFileType(entry.name)} size={16} className={css.fileIcon}></FileTypeIcon>{/if}{@render label()}</span><div class={css.accessory}><Accessory entry={entry}></Accessory></div></div></li>{/if}{/if}
