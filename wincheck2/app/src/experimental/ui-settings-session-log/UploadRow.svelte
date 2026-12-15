<!-- Port of UploadRow from packages/client/ui-settings-session-log/src/client/UploadRow.tsx: the General settings row
     showing the Host's accepted API Session-log upload setting; the switch writes it and waits for the Host. -->
<script>
  import Switch from '../../primitives/Switch.svelte';
  import css from '../../ported/packages/client/ui-settings-session-log/src/client/UploadRow.module.css';

  let props = $props();
  const upload = $derived(props.useUpload(value => value));
  const busy = $derived(props.useMutation(value => value.busy));
</script>

<div class={css.row}><div><div class={css.title}>{props.t('title')}</div><div class={css.description}>{props.t('description')}</div></div><Switch checked={upload.value?.enabled === true} label={props.t('title')} disabled={busy || upload.status !== 'ready' || !upload.writable} onChange={(enabled) => { void props.setEnabled(enabled); }} /></div>
