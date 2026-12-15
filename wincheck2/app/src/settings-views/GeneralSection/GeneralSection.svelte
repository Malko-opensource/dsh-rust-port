<script>
import css from "../../ported/packages/client/ui-settings-general/src/client/GeneralSection.module.css";
import ForwardSlot from "../../ForwardSlot.svelte";
let { renderSlot, useGroups, t } = $props();
let groups = $derived(useGroups(value => value));
const headingId = $props.id();
</script>
<div class={css.section}><h2 class={css.title}>{t('general.nav')}</h2>{#each groups as group (group.id)}{@const id = `${headingId}-${encodeURIComponent(group.id)}`}<section class={css.group} aria-labelledby={id}><h3 id={id} class={css.groupTitle}>{group.label}</h3><div class={css.card}><ForwardSlot slot={renderSlot('settings.general.group', {}, { only: group.id })}/></div></section>{/each}</div>
