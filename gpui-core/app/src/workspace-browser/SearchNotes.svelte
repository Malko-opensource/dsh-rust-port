<script>
import {emptyHint} from "./navigation.js";
import clsx from "clsx";
import css from "../ported/packages/client/ui-sidebar-files/src/client/FilesBody.module.css";
import Tooltip from "../primitives/Tooltip.svelte";
import Button from "../primitives/Button.svelte";
import {IconInfoOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
let { result, t }=$props();
let hint = $derived(result.count > 0 ? undefined : emptyHint(result));
</script>
{#if result.count === 0}<p class={clsx(css.note, css.emptyNote)} data-files-row={"search-empty"}><span>{t('search.empty')}</span>{#if hint !== undefined}<Tooltip label={t(hint)} side={"bottom"} delayMs={300} maxWidth={300} portal={true} openOnClick={true}>{#snippet children(attach,anchorEvents)}<Button variant={"ghost"} size={"sm"} className={css.infoButton} aria-label={t('search.emptyHint.label')} data-files-search-hint={true} {attach} {...anchorEvents({})}><IconInfoOutlineRegular size={11} aria-hidden={"true"}></IconInfoOutlineRegular></Button>{/snippet}</Tooltip>{/if}</p>{/if}{#if result.truncated}<p class={css.note} data-files-row={"search-truncated"}>{t('search.truncated', { count: String(result.count) })}</p>{/if}{#if result.incomplete}<p class={css.note} data-files-row={"search-incomplete"}>{t('search.incomplete')}</p>{/if}
