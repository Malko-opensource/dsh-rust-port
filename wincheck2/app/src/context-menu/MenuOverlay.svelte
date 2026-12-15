<script module>
export {menuEntries} from "./menu-entries.js";
</script>
<script>
import Menu from "../primitives/Menu.svelte";
import Toast from "../primitives/Toast.svelte";
import ForwardSlot from "../ForwardSlot.svelte";
import {menuEntries} from "./menu-entries.js";
import {isContextMenuTrigger} from "../ported/packages/client/ui-context-menu/src/client/external-trigger.ts";
let { useStore, actions, renderSlot, close, select, returnFocus, useCatalog, t } = $props();
let catalog = $derived(useCatalog(value => value));
let { target, point, items, notice, occurrence, closing, replacing } = $derived(useStore(s => s));
</script>
{#key occurrence}<Menu open={target !== null} anchor={null} portal={true} autoFocus={true} contextual={true} returnFocus={returnFocus} submenuBackLabel={t('back')} isExternalTrigger={isContextMenuTrigger} exiting={closing ? replacing ? 'replace' : 'dismiss' : undefined} anchorPoint={point} items={menuEntries(items.filter(item => !item.afterContent), catalog, renderSlot)} footer={menuEntries(items.filter(item => item.afterContent), catalog, renderSlot)} onClose={close} onSelect={select}>{#if target !== null}<ForwardSlot request={renderSlot('contextMenu.content', { target, dismiss: close }, { entryKey: target.kind })} />{/if}</Menu>{/key}{#if notice !== null}{#key notice.id}<Toast text={notice.text} {...notice.action === undefined ? {} : { actions: [notice.action] }} {...notice.success ? { tone: 'success' } : {}} onDone={() => { actions.notify(null); }}></Toast>{/key}{/if}
