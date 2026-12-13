<script>
// Port of SharedSessionOrigin (user-origin.tsx): the reader attribution line above a share-viewer message.
import { snapshot } from '../../sidebar-snapshot.js';
import { ownerDisplay } from './owner-display.js';
import css from '../../ported/packages/experimental/liveshare/src/client/user-origin.module.css';
let { matched: author, t } = $props();
const owner = $derived(snapshot(ownerDisplay));
const shown = $derived(author.displayName
  ?? (owner.subjectId === author.subjectId ? owner.displayName : undefined)
  ?? author.subjectId);
const label = $derived(t('inputOrigin.sharedSession', { subjectId: shown }));
</script>
<span class={css.origin} data-liveshare-origin={author.subjectId} title={label}>{label}</span>
