<script>
// Port of ViewerPermissionSeat (viewer-permission.tsx): the tier the share carries, stated, never selectable.
import { snapshot } from '../../sidebar-snapshot.js';
import ViewerSeat from './ViewerSeat.svelte';
let { capabilities, t } = $props();
const page = $derived(snapshot(capabilities));
const value = $derived(page.unconfirmed === true ? t('viewer.permission.unconfirmed') : t(`dialog.sessionMode.${page.mode}`));
</script>
<ViewerSeat kind="permission" {value} title={t('viewer.permission.title')} note={t('viewer.permission.locked')} readOnly />
