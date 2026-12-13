<script>
import FullAccessArtwork from "./FullAccessArtwork.svelte";
import { ICON_REGULAR_STROKE as ICON_REGULAR_STROKE } from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/artwork.ts";
let props = $props();
</script>

<FullAccessArtwork {...props} strokeWidth={ICON_REGULAR_STROKE}></FullAccessArtwork>
