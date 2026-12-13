<script>
import clsx from 'clsx';
import { IconDarkOutlineMedium } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import { IconFollowsystemOutlineMedium } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import { IconLightOutlineMedium } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import css from "../ported/packages/client/ui-theme/src/client/AppearanceRow.module.css";
import {primaryClick} from "../primitives/control-dom.js";
const CUBES = [
    { id: 'light', labelKey: 'appearance.light', Icon: IconLightOutlineMedium },
    { id: 'dark', labelKey: 'appearance.dark', Icon: IconDarkOutlineMedium },
    { id: 'system', labelKey: 'appearance.system', Icon: IconFollowsystemOutlineMedium },
];
let { t, setTheme, useStore } = $props();
let preference = $derived(useStore(s => s.preference));
</script>

<div class={css.group}><div class={css.title}>{t('appearance.title')}</div><div class={css.cubeRow}>{#each CUBES as { id, labelKey, Icon } (id)}<button type={"button"} class={clsx(css.themeCube, preference === id && css.selected)} aria-pressed={preference === id} onclick={primaryClick(() => { setTheme(id); })}><Icon></Icon>{t(labelKey)}</button>{/each}</div></div>
