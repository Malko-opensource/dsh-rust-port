<script>
import { Checkbox } from "../../../ui-primitives/src/client/index.ts";
import styles from "./ModelsSection.module.css";
let { model, field, position, disabled, fallback, t, onChange } = $props();
const modalities = $derived(model[field]);
const selected = $derived(Array.isArray(modalities) && modalities.length > 0 ? modalities : fallback ?? ['text']);
</script>
<fieldset class={styles['modelInputTypes']} aria-label={`${t('modelInputTypes')} ${String(position)}`}><legend class={styles['modelFieldLabel']}>{t('modelInputTypes')}</legend><div class={styles['modelInputChoices']}>{#each ['text', 'image'] as modality (modality)}<Checkbox label={t(modality === 'text' ? 'modelInputText' : 'modelInputImage')} checked={selected.includes(modality)} disabled={disabled || (selected.length === 1 && selected.includes(modality))} onChange={(checked) => {
                const nextSelected = ['text', 'image'].filter(value => value === modality ? checked : selected.includes(value));
                const next = { ...model, [field]: nextSelected };
                if (field === 'inputModalities' && !nextSelected.includes('image')) {
                    Reflect.deleteProperty(next, 'imagePixelBudget');
                    Reflect.deleteProperty(next, 'imageTargetBytes');
                }
                onChange(next);
            }}></Checkbox>{/each}</div></fieldset>
