<script>
import FactoryOutlet from "../FactoryOutlet.svelte";
import PathLabel from "./PathLabel.svelte";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/TextPreview.module.css";
import {untrack} from "svelte";
import {nativeControlProps} from "../primitives/control-dom.js";
let { path, pathTrigger, banner, tools, handoff, children, useTabInfo, renderFactorySlot, ...data } = $props();

let { tab } = $derived(useTabInfo());
let onOpen = $derived.by(() => { void (tab.actions); return untrack(() => ((tab) => (address) => {
        tab.actions.openResource(address, { replaceTab: true });
    })(tab)); });
</script>

<div class={css.preview} {...nativeControlProps(data ?? {})}>{@render banner?.()}<div class={css.header}><PathLabel path={path} className={css.path} data-textpreview-path={true} {...pathTrigger}></PathLabel>{@render tools?.()}<div class={css.externalActions}>{@render handoff?.()}</div><FactoryOutlet request={renderFactorySlot('sidebar.files.navigator.toggle', { useTabInfo })}/></div><div class={css.content} data-textpreview-content={true}>{@render children?.()}<FactoryOutlet request={renderFactorySlot('sidebar.files.navigator', { useTabInfo, page: false, onOpen })}/></div></div>
