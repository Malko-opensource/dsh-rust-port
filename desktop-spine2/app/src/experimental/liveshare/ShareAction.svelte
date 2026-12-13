<script>
// Port of LiveshareShareAction (ShareAction.tsx): the Session header's Share utility and the share / manage
// dialogs it opens.
import { untrack } from 'svelte';
import { IconShareOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
import { openManagedSession, rememberManagedShare, takeManagedShare } from '../../ported/packages/experimental/liveshare/src/client/share-navigation.ts';
import ManageSharesDialog from './ManageSharesDialog.svelte';
import ShareDialog from './ShareDialog.svelte';
import css from '../../ported/packages/experimental/liveshare/src/client/ShareAction.module.css';
let { sessionId, useSessions, shares, t } = $props();
let view = $state('closed');
let managedShare = $state.raw();
let defaultRelay = $state('');
const sessionTitle = $derived(useSessions(state => state.byId[sessionId]?.displayTitle) ?? sessionId);

$effect(() => {
  const id = sessionId;
  untrack(() => { if (takeManagedShare(id)) view = 'share'; });
});

$effect(() => {
  const relay = defaultRelay, open = view, source = shares;
  if (open === 'closed' || relay !== '') return;
  let cancelled = false;
  untrack(() => {
    void source.relay()
      .then((result) => {
        if (cancelled || !result.ok) return;
        defaultRelay = result.value.effective ?? '';
      })
      .catch(() => { /* Dialog accepts a typed relay when the host read fails. */ });
  });
  return () => { cancelled = true; };
});
</script>
<button type="button" class={css.trigger} aria-label={t('header.action')} onclick={() => { managedShare = undefined; view = 'share'; }}><span>{t('header.action')}</span><IconShareOutlineRegular size={12} /></button>{#if view === 'share'}<ShareDialog sessionId={managedShare?.sessionId ?? sessionId} sessionTitle={managedShare?.sessionTitle ?? sessionTitle} {defaultRelay} {shares} onManage={() => { view = 'manage'; }} onClose={() => { managedShare = undefined; view = 'closed'; }} {t} />{/if}{#if view === 'manage'}<ManageSharesDialog {shares} onOpenShare={(target, title) => {
  const selected = { sessionId: target, sessionTitle: title };
  if (target !== sessionId) {
    rememberManagedShare(target);
    openManagedSession(target);
  }
  managedShare = selected;
  view = 'share';
}} onClose={() => { view = 'closed'; }} {t} />{/if}
