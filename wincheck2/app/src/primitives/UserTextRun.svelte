<script module lang="ts">
/** Plain text follows the wrapping and typography of its host. */
export interface UserTextRunProps {
  readonly text: string
}
</script>
<script lang="ts">
import css from "../ported/packages/client/ui-primitives/src/client/user-text.module.css";
/** Render an uninterpreted inline text run, without Markdown or reference recognition. */
let { text } = $props();
</script>
<span class={css.plainRun}>{text}</span>
