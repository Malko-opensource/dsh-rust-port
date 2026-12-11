<script>
import clsx from 'clsx';
import Input from "../primitives/Input.svelte";
import { normalizeFontFamily } from "./theme-settings.js";
import rowCss from "../ported/packages/client/ui-theme/src/client/FontSizeRow.module.css";
import css from "../ported/packages/client/ui-theme/src/client/FontFamilyRow.module.css";
import {FontFamilyRowRowTextMarkup} from "../projected-ui/packages/client/ui-theme/src/client/FontFamilyRow/mounted.js";
let { t, role, setFontFamily, useStore } = $props();
let value = $derived(useStore(s => s.fontFamilies[role]));
let title = $derived(t(`fontFamily.${role}.title`));
const commit = (input) => {
        input.value = normalizeFontFamily(input.value);
        setFontFamily(input.value);
    };
</script>

<div class={clsx(rowCss.row, rowCss.stacked)}><FontFamilyRowRowTextMarkup value0={title} value1={t(`fontFamily.${role}.description`)}/>{#key value}<Input className={css.field} defaultValue={value} placeholder={t('fontFamily.placeholder')} aria-label={title} spellCheck={false} autoComplete={"off"} onBlur={(event) => { commit(event.currentTarget); }} maxLength={200} onKeyDown={(event) => {
            if (event.isComposing || event.keyCode === 229)
                return;
            if (event.key === 'Enter')
                event.currentTarget.blur();
        }}></Input>{/key}</div>
