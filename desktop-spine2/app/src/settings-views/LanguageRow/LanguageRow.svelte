<script lang="ts">
import type { LanguageRowComponentProps } from "../../client-types/packages/client/locale/src/client/index.js";
import { IconChevronDownOutlineRegular } from "../../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import css from "../../ported/packages/client/locale/src/client/LanguageRow.module.css";
import Menu from "../../primitives/Menu.svelte";
let { t, setLocale, useStore }: LanguageRowComponentProps = $props();
let active = $derived(useStore(s => s.active));
let options = $derived(useStore(s => s.options));
let open = $state.raw(false);
function setOpen(next: boolean | ((value: boolean) => boolean)) { open = typeof next === "function" ? next(open) : next; }
let activeLabel = $derived(options.find(o => o.id === active)?.label ?? active);
</script>
<div class={css.row}><div class={css.rowText}><div class={css.title}>{t('language.title')}</div></div><Menu open={open} onClose={() => { setOpen(false); }} items={options.map(o => ({ id: o.id, label: o.label }))} selectedId={active} onSelect={(id: string) => {
            setLocale(id);
            setOpen(false);
        }} align={"end"} portal={true}>{#snippet anchor()}<button type={"button"} class={css.selector} aria-haspopup={"menu"} aria-expanded={open} onclick={() => { setOpen(v => !v); }}>{activeLabel}<IconChevronDownOutlineRegular className={css.chevron}></IconChevronDownOutlineRegular></button>{/snippet}</Menu></div>
