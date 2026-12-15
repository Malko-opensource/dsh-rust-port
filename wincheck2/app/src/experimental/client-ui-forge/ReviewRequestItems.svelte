<!-- Port of ReviewRequestItems in client-ui-forge/src/client/ChangeRequestOverview.tsx: ask again, then search for someone else. -->
<script>
  import MenuItemButton from '../../primitives/MenuItemButton.svelte';
  import { IconPlusOutlineRegular, IconRefreshOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  let { again, separated, onRequest, onSearch, t } = $props();
</script>
{#snippet refreshIcon()}<IconRefreshOutlineRegular size={14} />{/snippet}
{#snippet plusIcon()}<IconPlusOutlineRegular size={14} />{/snippet}
{#each again as reviewer, index (`${reviewer.kind}:${reviewer.login}`)}<MenuItemButton separatorBefore={separated && index === 0} icon={refreshIcon} onSelect={() => { onRequest(reviewer); }}>{t('reviewers.rerequestAria', { login: reviewer.login })}</MenuItemButton>{/each}<MenuItemButton separatorBefore={separated && again.length === 0} icon={plusIcon} onSelect={onSearch}>{t('reviewers.requestMore')}</MenuItemButton>
