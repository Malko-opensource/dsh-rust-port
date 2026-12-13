<script>
import Tooltip from "../primitives/Tooltip.svelte";
import {IconWarningTriangleOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import Button from "../primitives/Button.svelte";
import {IconCloseOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {observeOutsidePointer} from "./outside-pointer.js";
import common from "../ported/packages/client/ui-sidebar-documentpreview/src/client/TextPreview.module.css";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/office/FontNotice.module.css";
import clsx from "clsx";
import {untrack} from "svelte";
import {popupRef} from "../primitives/popup-dom.svelte.js";
import {popupDomRef} from "../primitives/popup-dom.svelte.js";
import {nativeControlProps} from "../primitives/control-dom.js";
import {primaryClick} from "../primitives/control-dom.js";
let { fonts, t, Portal } = $props();
let expanded = $state.raw(untrack(() => false));
function setExpanded(next){expanded=typeof next==="function"?next(expanded):next;}
let open = $derived(fonts.length > 0 && expanded);
const anchor = popupRef(untrack(() => null));
const panel = popupDomRef();
const id = $props.id();
let anchorName = $derived(`--dsh-font-notice-${id.replace(/[^\w-]/g, '')}`);
$effect(() => observeOutsidePointer(anchor, open, () => { setExpanded(false); }, panel));
let closeDetails = $derived(() => {
        setExpanded(false);
        anchor.current?.querySelector('button')?.focus();
    });
$effect(() => {
        if (!open)
            return;
        panel.current?.focus();
    });
let label = $derived(t('viewMissingFonts', { count: fonts.length }));

</script>

{#if fonts.length === 0}{:else}<Tooltip label={label} side={"bottom"} delayMs={500} disabled={open}>{#snippet children(attach,anchorEvents)}<span bind:this={anchor.current} style={nativeControlProps({style:{ anchorName }}).style} class={css.anchor} data-office-font-warning={true} use:attach {...anchorEvents({})}><button type={"button"} class={clsx(common.tool, css.warning)} aria-label={label} aria-expanded={open} aria-controls={open ? id : undefined} aria-haspopup={"dialog"} onclick={primaryClick(() => { setExpanded(value => !value); })}><IconWarningTriangleOutlineRegular></IconWarningTriangleOutlineRegular></button></span>{/snippet}</Tooltip>{#if open}<Portal><div bind:this={panel.current} id={id} role={"dialog"} aria-labelledby={`${id}-title`} aria-describedby={`${id}-description`} tabindex="-1" class={css.panel} style={nativeControlProps({style:{ positionAnchor: anchorName }}).style} onkeydown={(event) => { if (event.key === 'Escape') {
            event.preventDefault();
            event.stopPropagation();
            closeDetails();
        } }} onfocusout={(event) => {
                if (event.relatedTarget !== null && !event.currentTarget.contains(event.relatedTarget)
                    && !anchor.current?.contains(event.relatedTarget))
                    setExpanded(false);
            }}><div class={css.panelHeader}><h3 id={`${id}-title`}>{t('missingFontsTitle')}</h3><Button size={"sm"} aria-label={t('closeDetails')} onClick={closeDetails}>{#snippet icon()}<IconCloseOutlineRegular></IconCloseOutlineRegular>{/snippet}</Button></div><p id={`${id}-description`} class={css.description}>{t('missingFontsDescription')}</p><p class={css.count}>{t('missingFontsCount', { count: fonts.length })}</p><ul class={css.fonts}>{#each fonts as font (font)}<li>{font}</li>{/each}</ul></div></Portal>{/if}{/if}
