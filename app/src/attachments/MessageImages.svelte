<script>
import FactoryOutlet from "../FactoryOutlet.svelte";
let { images, loadImage, align, compact, thumbnail, renderFactorySlot }=$props();


</script>
<FactoryOutlet request={renderFactorySlot('conversation.images.content', {
        images, loadImage, align,
        ...compact === undefined ? {} : { compact },
        ...thumbnail === undefined ? {} : { thumbnail },
    })}/>
