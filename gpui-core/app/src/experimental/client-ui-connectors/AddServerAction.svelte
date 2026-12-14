<!-- Port of client-ui-connectors/src/client/AddServerAction.tsx: the action that opens a new custom MCP server's form. -->
<script>
  import Button from '../../primitives/Button.svelte';
  import { IconPlusOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-connectors/src/client/CustomServers.module.css';
  let props = $props();
  const unavailable = $derived(props.useCustomServers(state => state.status === 'unavailable'));
</script>
{#snippet icon()}<IconPlusOutlineRegular size={13} />{/snippet}
{#if !unavailable}<Button variant="primary" size="sm" className={css.addServer} {icon} onClick={() => { props.setView({ kind: 'new' }); }}>{props.t('custom.add')}</Button>{/if}
