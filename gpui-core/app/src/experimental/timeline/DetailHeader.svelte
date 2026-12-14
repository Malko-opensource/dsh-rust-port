<script>
// Port of DetailHeader (DetailHeader.tsx): compact back control beside the detail title.
import Button from '../../primitives/Button.svelte';
import { IconChevronLeftOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
let { title, back, children, t } = $props();
</script>
<header class="timeline-detail-header"><Button className="timeline-icon-button" aria-label={t('back')} title={t('back')} data-detail-back="true" onClick={back}><IconChevronLeftOutlineRegular size={18} /></Button><h2>{title}</h2>{@render children?.()}</header>
