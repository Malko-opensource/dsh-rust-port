<script>
import clsx from 'clsx';
import { IconCloseFillRegular } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import { IconSearchOutlineRegular } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import css from "../ported/packages/client/ui-primitives/src/client/SearchField.module.css";
import { controlRef, controlledEdit, nativeControlProps, primaryClick } from "./control-dom.js";
let { inputRef, rootRef, className, placeholder, value, onChange, clearLabel, onClear, ...input } = $props();
</script>
<div {@attach controlRef(rootRef)} data-search-field="" class={clsx(css.field, className)}><span class={css.leading} aria-hidden="true"><IconSearchOutlineRegular size={14}></IconSearchOutlineRegular></span><input {...nativeControlProps(input)} {@attach controlRef(inputRef)} class={css.input} type="text" placeholder={placeholder} defaultValue={value} value={value} oninput={event => controlledEdit(event, (event) => { onChange(event.currentTarget.value); }, () => value, "value")} />{#if clearLabel !== undefined}<button type="button" class={css.clear} aria-label={clearLabel} onclick={primaryClick((event) => {
                event.stopPropagation();
                onClear();
            })}><IconCloseFillRegular></IconCloseFillRegular></button>{/if}</div>
