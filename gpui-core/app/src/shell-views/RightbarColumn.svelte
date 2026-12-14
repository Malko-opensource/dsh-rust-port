<script module>
function inertProps(inert) {
    return inert ? { inert: 'inert' } : {};
}
</script>
<script>
import {nativeControlProps} from "../primitives/control-dom.js";
import css from "../ported/packages/client/ui-layout/src/client/AppFrame.module.css";
let props=$props();


</script>

<div class={css.rightbarCol} data-rightbar-col={true} {...nativeControlProps(inertProps(props.inert) ?? {})}>{@render props.children?.()}</div>
