<script>
import WorkspaceWriteArtwork from "./WorkspaceWriteArtwork.svelte";
import { ICON_MEDIUM_STROKE as ICON_MEDIUM_STROKE } from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/artwork.ts";
let props = $props();
</script>

<WorkspaceWriteArtwork {...props} strokeWidth={ICON_MEDIUM_STROKE}></WorkspaceWriteArtwork>
