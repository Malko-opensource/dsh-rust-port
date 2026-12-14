<!-- Port of WebRow (packages/client/ui-tool/src/client/tool/toolviews/web-row.tsx:37-67): lets users expand a completed
     web search or fetch result. A classified web_fetch transport failure leads with its localized summary; the expanded
     output keeps the code and detail. -->
<script module>
  const WEB_TITLE_KEYS = {web_search:'tool.title.webSearch', web_fetch:'tool.title.webFetch'};
  /** Collapsed-row summaries for the transport failure codes of `dsh-web-fetch-http` (`src/transport-failure.ts`). */
  const WEB_FETCH_FAILURE_KEYS = {
    WEB_FETCH_DNS_FAILED:'tool.webFetch.failure.dns',
    WEB_FETCH_CONNECTION_REFUSED:'tool.webFetch.failure.refused',
    WEB_FETCH_CONNECTION_TIMEOUT:'tool.webFetch.failure.connectionTimeout',
    WEB_FETCH_CERTIFICATE_INVALID:'tool.webFetch.failure.certificate',
    WEB_FETCH_CONNECTION_INTERRUPTED:'tool.webFetch.failure.interrupted',
    WEB_FETCH_NETWORK_UNREACHABLE:'tool.webFetch.failure.unreachable',
    WEB_FETCH_NETWORK_ERROR:'tool.webFetch.failure.network',
  };
  /** Whether a recorded error code is a web_fetch transport failure code. */
  function isFetchFailureCode(code) {
    return Object.hasOwn(WEB_FETCH_FAILURE_KEYS, code);
  }
</script>
<script>
  import ToolRow from '../components/ToolRow.svelte';
  import {IconBrowseOutlineRegular, IconGlobeOutlineRegular} from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import {webCardModel, webFetchHref} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/web-card-model.js';
  import {toolRowModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/tool-call-model.js';
  let {toolName, block, useContextMenu, sessionId, inspect, useDisclosure, t} = $props();
  const getTriggerProps = $derived(useContextMenu().getTriggerProps);
  const href = $derived(webFetchHref(block));
  const model = $derived(toolRowModel(toolName, block));
  const web = $derived(webCardModel(block));
  const code = $derived('kind' in block ? block.error?.code : undefined);
  const failureKey = $derived(model.state === 'error' && toolName === 'web_fetch' && code !== undefined && isFetchFailureCode(code)
    ? WEB_FETCH_FAILURE_KEYS[code] : undefined);
</script>
{#snippet icon()}{#if toolName === 'web_fetch'}<IconBrowseOutlineRegular size={14} />{:else}<IconGlobeOutlineRegular size={14} />{/if}{/snippet}
<ToolRow urlContextMenuProps={getTriggerProps(href === undefined ? undefined : {kind:'url', value:{sessionId, url:href}})} {useDisclosure} {t}
  variant={model.variant} {toolName} {icon}
  title={t(toolName === 'web_search' ? WEB_TITLE_KEYS.web_search : toolName === 'web_fetch' ? WEB_TITLE_KEYS.web_fetch : model.titleKey)}
  summary={model.summary} output={model.output} errorSummary={failureKey === undefined ? model.errorSummary : t(failureKey)} {web} {href}
  state={model.state} {inspect} />
