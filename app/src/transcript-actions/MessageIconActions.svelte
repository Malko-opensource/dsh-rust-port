<script>
import Tooltip from "../primitives/Tooltip.svelte";
import {IconCheckOutlineRegular,IconCopyOutlineRegular,IconBranchOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import css from "../ported/packages/client/ui-chat/src/client/chat/MessageIconActions.module.css";
import {formatMessageClock} from "../client-modules/packages/client/ui-chat/src/client/chat/message-chrome.js";
import {useClipboardCopy} from "./use-clipboard-copy.svelte.js";
import {useCalendarDay} from "./use-calendar-day.svelte.js";
import {primaryClick} from "../primitives/control-dom.js";
let { text, time, clock, onBranch, branchUnavailable = false, className, extraActions, usageAction, t, } = $props();
const readDay=useCalendarDay();
let day=$derived(readDay());
const reasonId = $props.id();
const clipboard=useClipboardCopy(()=>text);
let copied=$derived(clipboard.copied),onCopy=$derived(clipboard.onCopy);
</script>
{#snippet renderValue(node)}{#if typeof node === "function"}{@render node()}{:else if node != null && typeof node === "object" && Symbol.iterator in node}{#each Array.from(node) as part}{@render renderValue(part)}{/each}{:else if node != null && typeof node.then === "function"}{#await node then part}{@render renderValue(part)}{/await}{:else if typeof node === "number" || typeof node === "bigint" || typeof node === "string"}{node}{/if}{/snippet}
{#snippet clockEl()}{#if time === undefined}{:else}<span class={clock === 'start' ? css.timeStart : css.timeEnd}>{formatMessageClock(time, t, day)}</span>{/if}{/snippet}
<div class={className === undefined ? css.actions : `${css.actions} ${className}`} data-clock={clock}>{#if clock === 'start'}{@render clockEl()}{:else}{/if}<Tooltip label={copied ? t('copied') : t('copy')} side={"bottom"}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={css.action} aria-label={copied ? t('copied') : t('copy')} use:attach {...anchorEvents({"onclick": primaryClick(onCopy)})}>{#if copied}<IconCheckOutlineRegular></IconCheckOutlineRegular>{:else}<IconCopyOutlineRegular></IconCopyOutlineRegular>{/if}</button>{/snippet}</Tooltip>{@render renderValue(extraActions)}{#if onBranch !== undefined}<Tooltip label={branchUnavailable ? t('message.branchUnavailable') : t('message.branch')} side={"bottom"} openOnClick={branchUnavailable}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={css.action} aria-label={t('message.branch')} aria-disabled={branchUnavailable || undefined} data-unavailable={branchUnavailable || undefined} use:attach {...anchorEvents({"aria-describedby": branchUnavailable ? reasonId : undefined, "onclick": primaryClick(branchUnavailable ? undefined : onBranch)})}><IconBranchOutlineRegular></IconBranchOutlineRegular></button>{/snippet}</Tooltip>{/if}{#if onBranch !== undefined && branchUnavailable}<span id={reasonId} class={css.visuallyHidden}>{t('message.branchUnavailable')}</span>{/if}{#if clock === 'end'}<span class={css.endInfo}>{@render renderValue(usageAction)}{@render clockEl()}</span>{:else}{@render renderValue(usageAction)}{/if}</div>
