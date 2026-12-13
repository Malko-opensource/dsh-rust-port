<!-- Port of client-ui-connectors/src/client/ConnectorsTab.tsx: the Plugins page's Connectors tab. -->
<script module>
  import dingtalk from './assets/dingtalk.svg';
  import feishu from './assets/feishu.svg';
  import linear from './assets/linear.svg';
  import notion from './assets/notion.svg';
  import tencentDocs from './assets/tencent-docs.svg';
  import tencentMeeting from './assets/tencent-meeting.svg';
  import wecom from './assets/wecom.svg';
  /** Each connector's brand icon, the same file its bundle declares. */
  const ICONS = { 'feishu': feishu, 'wecom': wecom, 'dingtalk': dingtalk, 'tencent-meeting': tencentMeeting, 'notion': notion, 'tencent-docs': tencentDocs, 'linear': linear };
  /** The tab's own pages as the Plugins page keys them. */
  const NEW_PAGE = 'new';
  const SERVER_PAGE = 'server:';
  /** The custom servers view a page key of the Plugins page names; no key is the lists. */
  function viewOf(page) {
    if (page === undefined) return { kind: 'list' };
    return page.startsWith(SERVER_PAGE) ? { kind: 'server', id: page.slice(SERVER_PAGE.length) } : { kind: 'new' };
  }
</script>
<script>
  import Button from '../../primitives/Button.svelte';
  import Switch from '../../primitives/Switch.svelte';
  import ForwardSlot from '../../ForwardSlot.svelte';
  import { CONNECTORS } from '../../ported/packages/experimental/client-ui-connectors/src/client/connectors.ts';
  import css from '../../ported/packages/experimental/client-ui-connectors/src/client/ConnectorsTab.module.css';
  let props = $props();
  const t = $derived(props.t);
  const state = $derived(props.useConnectors(snapshot => snapshot));
  $effect(() => { props.ensure(); });
  const customView = $derived(viewOf(props.page));
  function setCustomView(view) {
    switch (view.kind) {
      case 'list': props.closePage(); return;
      case 'new': props.openPage(NEW_PAGE); return;
      case 'server': props.openPage(SERVER_PAGE + view.id); return;
      default: throw new Error('unexpected view ' + JSON.stringify(view));
    }
  }
  const custom = $derived(props.renderSlot('connectors.custom', { view: customView, setView: setCustomView }));
  const failed = $derived(CONNECTORS.find(connector => connector.packageName === state.failed));
</script>
{#snippet row(connector, status, busy)}{@const title = t(connector.id + '.title')}{@const installed = status === 'installed' || status === 'enabled'}<li class={installed ? css.row + ' ' + css.link : css.row} data-connector={connector.id}><span class={css.icon} aria-hidden="true"><img src={ICONS[connector.id]} width={36} height={36} alt="" /></span><div class={css.main}>{#if installed}<button type="button" class={css.title + ' ' + css.open} aria-label={t('openTitle', { name: title })} onclick={() => { props.openPackage(connector.packageName); }}>{title}</button>{:else}<span class={css.title}>{title}</span>{/if}<span class={css.description}>{t(connector.id + '.description')}</span></div><div class={css.end}>{#if installed}<Switch checked={status === 'enabled'} label={title} disabled={busy} onChange={(enabled) => { props.setEnabled(connector.packageName, enabled); }} />{/if}{#if status === 'missing' && props.version !== undefined}<Button variant="outline" size="sm" aria-label={t('installTitle', { name: title })} onClick={() => { props.install({ spec: connector.packageName + '@' + props.version, title, version: props.version }); }}>{t('install')}</Button>{/if}</div></li>{/snippet}
{#if customView.kind !== 'list'}<section class={css.section} data-connectors="true"><ForwardSlot request={custom} /></section>{:else}<section class={css.section} data-connectors="true"><div class={css.headingRow}><h3 class={css.heading}>{t('official')}</h3><div class={css.actions}><ForwardSlot request={props.renderSlot('connectors.actions', { setView: setCustomView })} /></div></div>{#if state.status === 'error'}<p class={css.notice} role="alert">{t('loadFailed')}<Button variant="ghost" size="sm" onClick={props.retry}>{t('retry')}</Button></p>{/if}{#if failed !== undefined}<p class={css.notice} role="alert">{t('switchFailed', { name: t(failed.id + '.title') })}</p>{/if}<ul class={css.list} aria-busy={state.status === 'loading'}>{#each CONNECTORS as connector (connector.id)}{@render row(connector, state.connectors[connector.packageName], state.busy.includes(connector.packageName))}{/each}</ul><ForwardSlot request={custom} /></section>{/if}
