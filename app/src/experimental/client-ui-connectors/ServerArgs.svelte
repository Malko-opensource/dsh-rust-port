<!-- Port of Args in client-ui-connectors/src/client/ServerDetail.tsx: the command's argument rows. -->
<script>
  import { untrack } from 'svelte';
  import Button from '../../primitives/Button.svelte';
  import Input from '../../primitives/Input.svelte';
  import { IconPlusOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { createRowKeys } from './row-keys.svelte.js';
  import css from '../../ported/packages/experimental/client-ui-connectors/src/client/CustomServers.module.css';
  let { args, t, onChange } = $props();
  const keys = createRowKeys(untrack(() => args.length));
</script>
{#snippet plus()}<IconPlusOutlineRegular size={13} />{/snippet}
<fieldset class={css.rows}><legend class={css.label}>{t('form.args')}</legend>{#each args as arg, index (keys.keys[index])}<div class={css.argRow}><Input aria-label={t('form.argLabel', { index: String(index + 1) })} value={arg} oninput={(event) => { onChange(args.map((value, at) => at === index ? event.target.value : value)); }} /><Button variant="ghost" size="sm" aria-label={t('form.removeRow')} onClick={() => { keys.remove(args, index, onChange); }}>×</Button></div>{/each}<Button variant="ghost" size="sm" className={css.add} icon={plus} onClick={() => { keys.add(args, '', onChange); }}>{t('form.addArg')}</Button></fieldset>
