<!-- HeldAttempt of client-ui-office-frame-forwarding/src/client/RetainedViews.tsx: one retained Office occurrence, shown
     visible only while its body is attached, remounted when its resource or revision changes. -->
<script>
  import FrameForwardingAttempt from './FrameForwardingAttempt.svelte';
  let { view } = $props();
  const useTabInfo = $derived.by(() => {
    const read = view.props.useTabInfo, attached = view.attached;
    return (select) => {
      const info = read();
      const value = { ...info, tab: { ...info.tab, visible: attached && info.tab.visible } };
      return select ? select(value) : value;
    };
  });
  const revision = $derived(view.props.content.kind === 'renderer' ? view.props.content.revision : 0);
  const key = $derived(`${view.props.resourceAddress}:${revision}`);
</script>
{#key key}<FrameForwardingAttempt {...view.props} {useTabInfo} />{/key}
