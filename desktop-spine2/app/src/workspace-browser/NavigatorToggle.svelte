<script>
import {selectSessionDirectory} from "../client-modules/packages/api/session-controller/src/client/sessions/directories.js";
import {untrack} from "svelte";
import {controlRef} from "../primitives/control-dom.js";
import {primaryClick} from "../primitives/control-dom.js";
import css from "../ported/packages/client/ui-sidebar-files/src/client/FilesBody.module.css";
import Tooltip from "../primitives/Tooltip.svelte";
import {IconFolderOpenRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconFolderCloseRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
let { useTabInfo, sessionId, useSessions, useStore, actions, toggleDrawn, t }=$props();
let { panel } = $derived(useTabInfo());
let cwd = $derived(useSessions(sessions => selectSessionDirectory(sessions, sessionId)));
let open = $derived(useStore(store => store.byPane[panel.id]?.open) === true);
let toggleRef = $derived.by(() => { void (toggleDrawn); void (panel.id); return untrack(() => ((toggleDrawn, panel) => (button) => { toggleDrawn(panel.id, button); })(toggleDrawn, panel)); });
let label = $derived(t(open ? 'navigator.hide' : 'navigator.show'));
</script>
{#if cwd === undefined}{:else}<Tooltip label={label} side={"bottom"} delayMs={500}>{#snippet children(attach,anchorEvents)}<button {@attach controlRef(toggleRef)} type={"button"} class={css.tool} aria-label={label} aria-expanded={open} data-files-navigator-toggle={true} use:attach {...anchorEvents({"onclick": primaryClick(() => { actions.shown(panel.id, !open); })})}>{#if open}<IconFolderOpenRegular></IconFolderOpenRegular>{:else}<IconFolderCloseRegular></IconFolderCloseRegular>{/if}</button>{/snippet}</Tooltip>{/if}
