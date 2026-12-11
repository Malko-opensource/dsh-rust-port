<script>
import FileTypeIcon from "../primitives/FileTypeIcon.svelte";
import {classifyFileType} from "../ported/packages/client/ui-primitives/src/client/file-classification.js";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/TextPreview.module.css";
let { useTabInfo } = $props();
let { tab } = $derived(useTabInfo());

</script>

<FileTypeIcon kind={classifyFileType(tab.title)} size={16} className={css.titleIcon}></FileTypeIcon>{tab.title}
