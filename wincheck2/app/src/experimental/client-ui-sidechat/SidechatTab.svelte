<script>
// Port of SidechatTab (packages/experimental/client-ui-sidechat/src/client/views.tsx).
import ForwardSlot from '../../ForwardSlot.svelte';
import css from '../../ported/packages/experimental/client-ui-sidechat/src/client/views.module.css';
let { useResource, useTabInfo, SessionProvider, renderSlot, t } = $props();
const tab = $derived(useTabInfo().tab);
const resource = $derived(useResource(tab.contentId));
</script>
<div class={css.root} data-sidechat="" data-sidebar-chat="">{#if resource.value === undefined}<p class={css.notice} role={resource.status === 'failed' ? 'alert' : 'status'}>{t(resource.status === 'failed' ? 'openFailed' : 'loading')}</p>{:else}<SessionProvider session={resource.value}><ForwardSlot request={renderSlot('sidechat.conversation', {})} /></SessionProvider>{/if}</div>
