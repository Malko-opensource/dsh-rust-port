<script>
import ReferenceIconArtwork from "./ReferenceIconArtwork.svelte";
import { ICON_MEDIUM_STROKE as ICON_MEDIUM_STROKE } from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/artwork.ts";
let props = $props();
</script>

<ReferenceIconArtwork {...props} strokeWidth={ICON_MEDIUM_STROKE}></ReferenceIconArtwork>
