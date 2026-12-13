<script>
import css from "../ported/packages/client/ui-sidebar/src/client/HeaderLeadingControls.module.css";
import Tooltip from "../primitives/Tooltip.svelte";
import {IconPanelLeftOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconNewChatOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {primaryClick} from "../primitives/control-dom.js";
let { toggleSidebar, startSession, trackEntryClick, useRemoteAccess, useShortcuts, t, }=$props();
let canStartSession = $derived(useRemoteAccess('session/create'));
let desktop = $derived(document.documentElement.hasAttribute('data-platform'));
let shortcut = $derived(useShortcuts(rows => rows.find(row => row.id === 'sidebar.left.toggle')));
let newShortcut = $derived(useShortcuts(rows => rows.find(row => row.id === 'session.new')));

</script>

<div class={css.controls}><Tooltip label={t('toggle.open')} shortcutKeys={shortcut?.keys} delayMs={500}>{#snippet children(attach,anchorEvents)}<button data-sidebar-opener={true} type={"button"} class={css.iconButton} aria-label={t('toggle.open')} aria-keyshortcuts={shortcut?.aria} use:attach {...anchorEvents({"onclick": primaryClick(() => { toggleSidebar(); })})}><IconPanelLeftOutlineRegular size={16}></IconPanelLeftOutlineRegular></button>{/snippet}</Tooltip>{#if desktop && canStartSession}<Tooltip label={t('session.new.label')} shortcutKeys={newShortcut?.keys} delayMs={500}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={css.iconButton} aria-label={t('session.new.label')} aria-keyshortcuts={newShortcut?.aria} use:attach {...anchorEvents({"onclick": primaryClick(() => {
                trackEntryClick({ menu_name: 'new_session', position: 'titlebar' });
                startSession();
            })})}><IconNewChatOutlineRegular size={16}></IconNewChatOutlineRegular></button>{/snippet}</Tooltip>{/if}</div>
