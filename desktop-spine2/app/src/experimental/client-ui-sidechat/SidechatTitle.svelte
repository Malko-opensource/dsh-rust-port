<script>
// Port of SidechatTitle (views.tsx): live child title with the side glyph; the localized type title as fallback.
import { IconCompareSplitOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
import { parseSidechatAddress } from '../../client-modules/packages/experimental/client-ui-sidechat/src/client/resource.js';
import css from '../../ported/packages/experimental/client-ui-sidechat/src/client/views.module.css';
let { useTabInfo, useSessions, t } = $props();
const id = $derived(parseSidechatAddress(useTabInfo().tab.contentId));
const listed = $derived(useSessions(value => (id === undefined ? undefined : value.byId[id]?.displayTitle)));
</script>
<IconCompareSplitOutlineRegular size={16} className={css.titleIcon} />{listed ?? t('title')}
