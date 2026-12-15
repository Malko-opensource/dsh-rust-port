<!-- Port of ReviewChanges in client-ui-forge/src/client/review-page/ReviewPage.tsx: the changes view of one change request,
     kept while its URL stays shown, without lenses, extensions, plugin slots or a target. -->
<script module>
  /** The quote copy of the review page, which quotes into the change request's conversation. */
  const CHAT_QUOTE_COPY = { add: 'reviewPage.addToChat', added: 'reviewPage.addedToChat', failed: 'reviewPage.addToChatFailed' };
  /** Selector hooks over a fixed value, for the parts of the changes view the review page does not offer. */
  const fixedHook = value => selector => selector(value);
  const NO_LENSES = fixedHook([]);
  const NO_EXTENSIONS = fixedHook({ state: null, disconnected: false });
  const NO_BINDING = () => () => {};
  const NO_SLOT = () => null;
</script>
<script>
  import ChangesView from '../ChangesView.svelte';
  import { changesTabOf } from './review-store.js';
  let { frame, visible, changes, useStore, actions, t } = $props();
  const url = $derived(frame.url);
  // Pending review comments live as long as this signal: until the page shows another change request or unmounts.
  let lifetime = $state.raw(null);
  $effect(() => {
    void url;
    const controller = new AbortController();
    lifetime = controller;
    return () => { controller.abort(); };
  });
  const tab = $derived(lifetime === null ? null : {
    id: changesTabOf(url), visible, navigation: { address: url, params: undefined, revision: 1 }, signal: lifetime.signal,
    actions: { bindCommands: NO_BINDING },
  });
  const source = $derived({ kind: 'change', url });
  const snapshot = $derived({
    state: { checkout: { state: 'none' }, repository: frame.ref.repository, local: null, changeRequests: [frame] }, disconnected: false,
  });
</script>
{#if tab !== null}<ChangesView {...changes} {tab} {source} target={null} {snapshot} annotations={undefined} openFile={undefined}
  quoteCopy={CHAT_QUOTE_COPY} reconnect={NO_BINDING} useLenses={NO_LENSES} useExtensions={NO_EXTENSIONS} renderSlot={NO_SLOT}
  {useStore} {actions} {t} />{/if}
