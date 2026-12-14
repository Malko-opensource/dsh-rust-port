<script>
import {messageImageLabels} from "./labels.js";
import ImageGallery from "./ImageGallery.svelte";
let { images, loadImage, align, compact = false, thumbnail = false, labels, t, fileDrag, useContextMenu }=$props();

let { getTriggerProps } = $derived(useContextMenu());
let resolved = $derived.by(() => labels ?? messageImageLabels(t));
</script>
<ImageGallery images={images} load={loadImage} align={align} compact={compact} thumbnail={thumbnail} labels={resolved} fileDrag={fileDrag} getTriggerProps={getTriggerProps}></ImageGallery>
