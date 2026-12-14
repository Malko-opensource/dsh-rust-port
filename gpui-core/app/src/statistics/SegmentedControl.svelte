<script>
import {untrack} from "svelte";
import Nodes from "../markdown/Nodes.svelte";
import {element,Fragment,svelteControl} from "../markdown/elements.svelte.js";
import clsx from "clsx";
import css from "../ported/packages/client/ui-primitives/src/client/SegmentedControl.module.css";
function isWalkKey(key) {
    return key === 'ArrowLeft' || key === 'ArrowRight' || key === 'ArrowUp' || key === 'ArrowDown'
        || key === 'Home' || key === 'End';
}
function walk(options, from, key) {
    const enabled = options.filter(option => option.disabled !== true);
    if (key === 'Home')
        return enabled[0];
    if (key === 'End')
        return enabled[enabled.length - 1];
    const step = key === 'ArrowRight' || key === 'ArrowDown' ? 1 : -1;
    const count = options.length;
    for (let offset = 1; offset < count; offset += 1) {
        const candidate = options[((from + step * offset) % count + count) % count];
        if (candidate !== undefined && candidate.disabled !== true)
            return candidate;
    }
    return undefined;
}
let { id, value, options, onChange, label, disabled = false, className, }=$props();
const list={current:untrack(()=>null)};
const selected=$derived(options.findIndex(option => option.value === value));
const _dependency0=$derived(value);
$effect(()=>{const values=[_dependency0];return untrack(()=>((value)=>(() => {
        const root = list.current;
        if (root === null)
            return;
        if (!root.contains(document.activeElement))
            return;
        root.querySelector('[role="tab"][aria-selected="true"]')?.focus();
    })())(...values));});
const onKeyDown = (event) => {
        if (!isWalkKey(event.key))
            return;
        event.preventDefault();
        const target = walk(options, selected, event.key);
        if (target !== undefined && target.value !== value)
            onChange(target.value);
    };
const indicator=$derived({
        '--dsh-segment-count': String(options.length),
        '--dsh-segment-index': String(selected),
    });
const rendered=$derived((element("div", { ref: list, role: "tablist", "aria-label": label, className: clsx(css.control, className), style: indicator },
        element("span", { "aria-hidden": "true", className: css.indicator }),
        options.map((option) => {
            const active = option.value === value;
            return (element("button", { key: option.value, id: `${id}-${option.value}`, type: "button", role: "tab", "aria-selected": active, "aria-controls": `${id}-${option.value}-panel`, tabIndex: active ? 0 : -1, disabled: disabled || option.disabled === true, title: option.title, className: css.tab, onClick: () => {
                    if (!active)
                        onChange(option.value);
                }, onKeyDown: onKeyDown }, option.label));
        }))));
</script>
<Nodes node={rendered} />
