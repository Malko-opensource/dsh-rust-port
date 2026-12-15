<script>
import ReferenceIconArtwork from "./ReferenceIconArtwork.svelte";
import { ICON_REGULAR_STROKE as ICON_REGULAR_STROKE } from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/artwork.ts";
let props = $props();
</script>

<ReferenceIconArtwork {...props} strokeWidth={ICON_REGULAR_STROKE}></ReferenceIconArtwork>
