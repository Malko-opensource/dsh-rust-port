<!-- Port of FrameForwardingAttempt in client-ui-office-frame-forwarding/src/client/Preview.tsx: one native attempt per
     source revision; an opening or rendering failure is reported once to the document preview, which then renders the
     format-specific fallback. Props as the original's PreviewProps. -->
<script>
  import View from './View.svelte';
  const props = $props();
  let failed = $state(false);
  let reported = false;
  // An in-flight open keeps the callback it started with; the owner's callback is fixed for one tab occurrence and revision.
  const reportFailure = $derived.by(() => {
    const notify = props.onNativeUnavailable;
    return (error) => {
      if (reported) return;
      reported = true;
      console.warn('Office FrameForwarding preview failed; using format-specific fallback.', error);
      failed = true;
      notify();
    };
  });
  const loaded = $derived.by(() => {
    const content = props.content;
    return (version) => { if (content.kind === 'renderer') content.loaded(version); };
  });
  const registerPresentation = $derived.by(() => {
    const actions = props.actions;
    return (tab, action) => {
      actions.present(tab, action);
      return () => { actions.retire(tab, action.play); };
    };
  });
</script>
{#if !failed}<View {...props} revision={props.content.kind === 'renderer' ? props.content.revision : 0} connection={props.office.connection}
  {registerPresentation} onFailure={reportFailure} onLoaded={loaded} />{/if}
