<!-- Port of client-ui-connectors/src/client/CustomServersSection.tsx: the custom MCP servers list and one server's page. -->
<script module>
  function summary(server, t) {
    if (server.raw === undefined) return t('custom.unreadable');
    const target = server.raw.transport === 'stdio' ? server.raw.command : server.raw.url;
    return typeof target === 'string' ? target : '';
  }
</script>
<script>
  import Button from '../../primitives/Button.svelte';
  import RiskConfirmation from '../../primitives/RiskConfirmation.svelte';
  import Switch from '../../primitives/Switch.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { PluginArtworkDefault } from '../../projected-ui/packages/client/ui-primitives/src/client/plugin-artwork/index.js';
  import { IconSettingsOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import FactoryOutlet from '../../FactoryOutlet.svelte';
  import ServerDetail from './ServerDetail.svelte';
  import { draftFromEntry, emptyDraft } from './server-form.js';
  import css from '../../ported/packages/experimental/client-ui-connectors/src/client/CustomServers.module.css';
  let props = $props();
  const t = $derived(props.t);
  const view = $derived(props.view);
  const state = $derived(props.useCustomServers(snapshot => snapshot));
  let enabling = $state.raw(null);
  let acknowledged = $state(false);
  $effect(() => { props.ensure(); });
  const open = $derived(view.kind === 'server' ? state.servers.find(server => server.id === view.id) : undefined);
  const raw = $derived(open?.raw);
  // The manager holds only a server that is on, so only that one has an account and a connection to test.
  const running = $derived(open?.state === 'on' ? open : undefined);
  function onSave(draft) {
    void props.save(draft, open?.id).then((saved) => { if (saved) props.setView({ kind: 'list' }); });
  }
  function switchServer(server, next) {
    // Switching a local command on runs it, so the switch asks first.
    if (next && server.raw?.transport === 'stdio') {
      acknowledged = false;
      enabling = server;
      return;
    }
    props.setEnabled(server.id, next);
  }
  const accountSection = $derived(running === undefined || raw?.oauth === undefined ? null
    : props.renderFactorySlot('connector.account', { account: 'mcp:' + running.name, presentation: 'section' }));
</script>
{#snippet notices()}{#if state.status === 'error'}<p class={css.notice} role="alert">{t('custom.loadFailed')}<Button variant="ghost" size="sm" className={css.noticeAction} onClick={props.retry}>{t('retry')}</Button></p>{/if}{#if state.failure !== undefined}<p class={css.notice} role="alert">{state.failure.kind === 'conflict' ? t('custom.conflict') : t('custom.refused', { message: state.failure.message })}<Button variant="ghost" size="sm" className={css.noticeAction} onClick={props.dismissFailure}>{t('close')}</Button></p>{/if}{/snippet}
{#snippet settingsIcon()}<IconSettingsOutlineRegular size={14} />{/snippet}
{#if state.status === 'unavailable'}{:else if view.kind !== 'list'}{#if view.kind === 'server' && raw === undefined}<section class={css.page} data-custom-servers="true">{@render notices()}{#if state.status === 'ready'}<p class={css.notice} role="alert">{t('custom.gone')}</p>{/if}</section>{:else}<section class={css.page} data-custom-servers="true">{@render notices()}{#key open?.id ?? ''}<ServerDetail initial={open === undefined || raw === undefined ? emptyDraft() : draftFromEntry(open.name, raw)} status={open} entry={raw} taken={state.servers.filter(server => server !== open).map(server => server.name)} saving={state.saving} {t} account={accountSection} probe={running === undefined ? undefined : state.probes[running.name]} onProbe={running === undefined ? undefined : () => { props.probe(running.name); }} onDelete={open === undefined || open.inherited ? undefined : () => { props.remove(open.id); props.setView({ kind: 'list' }); }} {onSave} />{/key}</section>{/if}{:else}<section class={css.section} data-custom-servers="true"><h3 class={css.heading}>{t('custom.title')}</h3>{@render notices()}{#if state.status === 'ready' && state.servers.length === 0}<p class={css.empty}>{t('custom.empty')}</p>{/if}<ul class={css.list}>{#each state.servers as server (server.id)}<li class={css.server} data-custom-server={server.name}><span class={css.icon} aria-hidden="true"><PluginArtworkDefault size={36} /></span><div class={css.main}><span class={css.name}>{server.name}</span><span class={css.summary}>{summary(server, t)}</span>{#if server.state === 'failed'}<span class={css.reason}>{t('custom.failed', { message: server.error })}</span>{/if}</div><div class={css.actions}>{#if server.raw?.oauth !== undefined && server.state === 'on'}<FactoryOutlet request={props.renderFactorySlot('connector.account', { account: 'mcp:' + server.name, presentation: 'status' })} />{/if}<Tooltip label={t('custom.settings')} side="bottom" portal delayMs={300} disabled={server.raw === undefined}>{#snippet children(attach, events)}<Button variant="ghost" size="sm" icon={settingsIcon} aria-label={t('custom.settingsLabel', { name: server.name })} disabled={server.raw === undefined} {attach} {...events({ onclick: () => { props.setView({ kind: 'server', id: server.id }); } })} />{/snippet}</Tooltip><Switch checked={server.state !== 'off'} disabled={server.raw === undefined} label={t('custom.enableLabel', { name: server.name })} onChange={(next) => { switchServer(server, next); }} /></div></li>{/each}</ul>{#if enabling !== null}<RiskConfirmation open title={t('stdio.title')} description={t('stdio.enableBody', { command: summary(enabling, t) })} acknowledgeLabel={t('stdio.acknowledge')} cancelLabel={t('form.cancel')} closeLabel={t('close')} confirmLabel={t('stdio.enableConfirm')} {acknowledged} onAcknowledgedChange={(value) => { acknowledged = value; }} onCancel={() => { enabling = null; }} onConfirm={() => { const server = enabling; enabling = null; props.setEnabled(server.id, true); }} />{/if}</section>{/if}
