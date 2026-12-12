<script>
import clsx from "clsx";
import css from "../ported/packages/client/ui-primitives/src/client/Marquee.module.css";
import {controlRef,nativeControlProps} from "./control-dom.js";
let {className,children,ref,...attributes}=$props();
</script>
{#snippet renderValue(node)}{#if typeof node === "function"}{@render node()}{:else if node != null && typeof node === "object" && Symbol.iterator in node}{#each Array.from(node) as part}{@render renderValue(part)}{/each}{:else if node != null && typeof node.then === "function"}{#await node then part}{@render renderValue(part)}{/await}{:else if typeof node === "number" || typeof node === "bigint" || typeof node === "string"}{node}{/if}{/snippet}
<span {...nativeControlProps(attributes ?? {})} {@attach controlRef(ref)} class={clsx(css.text, className)}><span class={css.travel}>{@render renderValue(children)}</span></span>
