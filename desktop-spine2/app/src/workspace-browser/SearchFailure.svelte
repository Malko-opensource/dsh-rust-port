<script>
import {failureLine} from "../client-modules/packages/client/ui-sidebar-files/src/client/workspace-tree.js";
import css from "../ported/packages/client/ui-sidebar-files/src/client/FilesBody.module.css";
import Button from "../primitives/Button.svelte";
let { failure, onRetry, t }=$props();

</script>
<div class={css.searchFailure} data-files-row={"search-failed"}><p class={css.note} role={"alert"}>{t('search.failed', { message: failureLine(t, failure) })}</p><Button variant={"outline"} size={"sm"} className={css.searchRetry} data-files-search-retry={true} onClick={onRetry}>{t('search.retry')}</Button></div>
