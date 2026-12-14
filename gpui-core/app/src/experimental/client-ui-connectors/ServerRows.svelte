<!-- Port of Rows in client-ui-connectors/src/client/ServerDetail.tsx: key/value rows such as environment and headers. -->
<script>
  import { untrack } from 'svelte';
  import Button from '../../primitives/Button.svelte';
  import Checkbox from '../../primitives/Checkbox.svelte';
  import Input from '../../primitives/Input.svelte';
  import { IconPlusOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { createRowKeys } from './row-keys.svelte.js';
  import css from '../../ported/packages/experimental/client-ui-connectors/src/client/CustomServers.module.css';
  let { label, addLabel, rows, t, onChange } = $props();
  const keys = createRowKeys(untrack(() => rows.length));
  const update = (index, change) => { onChange(rows.map((row, at) => at === index ? { ...row, ...change } : row)); };
</script>
{#snippet plus()}<IconPlusOutlineRegular size={13} />{/snippet}
<fieldset class={css.rows}><legend class={css.label}>{label}</legend>{#each rows as row, index (keys.keys[index])}<div class={css.row}><Input aria-label={t('form.rowKey')} placeholder={t('form.rowKey')} value={row.key} oninput={(event) => { update(index, { key: event.target.value }); }} /><Input aria-label={t('form.rowValue')} type={row.secret ? 'password' : 'text'} value={row.value} placeholder={row.secret && row.ref !== undefined ? t('form.storedSecret') : t('form.rowValue')} oninput={(event) => { update(index, { value: event.target.value }); }} /><Checkbox checked={row.secret} label={t('form.rowSecret')} onChange={(secret) => { update(index, { secret, value: '', ref: undefined }); }} /><Button variant="ghost" size="sm" aria-label={t('form.removeRow')} onClick={() => { keys.remove(rows, index, onChange); }}>×</Button></div>{/each}<Button variant="ghost" size="sm" className={css.add} icon={plus} onClick={() => { keys.add(rows, { key: '', value: '', secret: false }, onChange); }}>{addLabel}</Button></fieldset>
