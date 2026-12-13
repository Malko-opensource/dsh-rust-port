<script>
import {pathPartsOf} from "../ported/packages/util/workspace-path/src/index.ts";
import css from "../ported/packages/client/ui-primitives/src/client/PathLabel.module.css";
import clsx from "clsx";
import {untrack} from "svelte";
import {popupRef} from "../primitives/popup-dom.svelte.js";
import {nativeControlProps} from "../primitives/control-dom.js";
let { path, className, ...attributes } = $props();
const boxRef = popupRef(untrack(() => null));
const textRef = popupRef(untrack(() => null));
let { directory, name } = $derived(pathPartsOf(path));
let effectInput3_0 = $derived(path);
$effect(() => { void effectInput3_0; return untrack(() => (((boxRef, textRef) => () => {
        const outer = boxRef.current;
        const inner = textRef.current;
        const apply = () => {
            outer.toggleAttribute('data-path-clipped', inner.offsetWidth > outer.clientWidth);
        };
        apply();
        const observer = typeof ResizeObserver === 'undefined' ? undefined : new ResizeObserver(apply);
        observer?.observe(outer);
        observer?.observe(inner);
        return () => { observer?.disconnect(); };
    })(boxRef, textRef))()); });

</script>

<span {...nativeControlProps(attributes ?? {})} bind:this={boxRef.current} class={clsx(css.path, className)} title={path} data-path-label={true}><span bind:this={textRef.current} class={css.text}>{#if directory !== ''}<span class={css.directory}>{directory}</span>{/if}<span class={css.name}>{name}</span></span></span>
