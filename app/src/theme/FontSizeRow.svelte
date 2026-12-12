<script>
import { IconChevronDownOutlineRegular } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import { IconChevronUpOutlineRegular } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import { FONT_SIZE_SPECS } from "./theme-settings.js";
import css from "../ported/packages/client/ui-theme/src/client/FontSizeRow.module.css";
import {primaryClick} from "../primitives/control-dom.js";
import {FontSizeRowRowTextMarkup} from "../projected-ui/packages/client/ui-theme/src/client/FontSizeRow/mounted.js";
let { t, role, setFontSize, useStore, expander } = $props();
let fontSize = $derived(useStore(s => s.fontSizes[role]));
let { min, max } = $derived(FONT_SIZE_SPECS[role]);
</script>

<div class={css.row}><FontSizeRowRowTextMarkup value0={t(`fontSize.${role}.title`)} value1={t(`fontSize.${role}.description`)}/><div class={css.control}><div class={css.stepper}><span class={css.value}>{fontSize}</span><span class={css.arrows}><button type={"button"} class={css.arrow} aria-label={t(`fontSize.${role}.increase`)} disabled={fontSize >= max} onclick={primaryClick(() => { setFontSize(fontSize + 1); })}><IconChevronUpOutlineRegular size={9}></IconChevronUpOutlineRegular></button><button type={"button"} class={css.arrow} aria-label={t(`fontSize.${role}.decrease`)} disabled={fontSize <= min} onclick={primaryClick(() => { setFontSize(fontSize - 1); })}><IconChevronDownOutlineRegular size={9}></IconChevronDownOutlineRegular></button></span></div><span class={css.unit}>{t('fontSize.unit')}</span>{#if expander !== undefined}<button type={"button"} class={css.expander} aria-label={t('fontSize.more')} title={t('fontSize.more')} aria-expanded={expander.open} aria-controls={expander.controls} onclick={primaryClick(expander.onToggle)}><IconChevronDownOutlineRegular size={12}></IconChevronDownOutlineRegular></button>{/if}</div></div>
