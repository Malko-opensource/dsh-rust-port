<script>
import MessageImage from "../MessageImage.svelte";
import css from "../ported/packages/client/ui-attachment/src/MessageImage.module.css";
let { images, load, align, compact = false, thumbnail = false, labels, fileDrag, getTriggerProps }=$props();

let variant = $derived(thumbnail ? 'thumbnail' : compact || images.length > 1 ? 'tile' : 'single');
</script>
{#if images.length === 0}{:else}<div class={css.gallery} data-align={align}>{#each images as image, index (`${'attachment' in image ? image.attachment.attachmentId : image.preview.url}:${index}`)}<MessageImage image={image} load={load} variant={variant} fileDrag={fileDrag} labels={labels} getTriggerProps={getTriggerProps}></MessageImage>{/each}</div>{/if}
