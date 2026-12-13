<script>
import css from "../ported/packages/client/ui-sidebar-files/src/client/FilesBody.module.css";
import FileTypeIcon from "../primitives/FileTypeIcon.svelte";
let { useTabInfo }=$props();
let { tab } = $derived(useTabInfo());
</script>
<FileTypeIcon kind={"folder"} size={16} className={css.titleIcon}></FileTypeIcon>{tab.title}
