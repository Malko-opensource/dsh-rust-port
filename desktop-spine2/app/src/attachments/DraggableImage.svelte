<script>
import {imageGestures} from "./image-gestures.svelte.js";
import {nativeControlProps} from "../primitives/control-dom.js";
import {controlRef} from "../primitives/control-dom.js";
let { fileDrag, src, name, original, resourceAddress, ref, ...props }=$props();

const drag=imageGestures(()=>({fileDrag,src,name,original,resourceAddress}));
</script>
<img {...nativeControlProps(props ?? {})} {...nativeControlProps(drag ?? {})} src={src} {@attach controlRef(ref)} draggable={true} />
