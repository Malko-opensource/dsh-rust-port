<script>
import FileTypeIcon from "../primitives/FileTypeIcon.svelte";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/TextPreview.module.css";
let { t } = $props();


</script>

<FileTypeIcon kind={"markdown"} size={16} className={css.titleIcon}></FileTypeIcon>{t('summary.title')}
