<script>
import {UploadDisabledIllustration} from "../projected-ui/packages/client/ui-attachment/src/DropOverlay/mounted.js";
import {UploadIllustration} from "../projected-ui/packages/client/ui-attachment/src/DropOverlay/mounted.js";
import css from "../ported/packages/client/ui-attachment/src/DropOverlay.module.css";
let { disabled, labels, Portal }=$props();


</script>
<Portal><div class={css.mask} role={"status"}><div class={css.wrap}><div class={css.illustration} aria-hidden={"true"}>{#if disabled}<UploadDisabledIllustration></UploadDisabledIllustration>{:else}<UploadIllustration></UploadIllustration>{/if}</div><div class={css.title}>{labels.title}</div>{#if !disabled && labels.desc !== undefined}<div class={css.desc}>{labels.desc}</div>{/if}</div></div></Portal>
