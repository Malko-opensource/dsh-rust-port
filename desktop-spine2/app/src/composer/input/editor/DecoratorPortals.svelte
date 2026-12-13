<!-- Port of DecoratorPortals (packages/client/ui-conversation/src/client/input/editor/DecoratorPortals.tsx): mounts the
     bound editor's decorator faces into their host elements (decorator-mounts.svelte.js); a null editor mounts none. -->
<script>
  import {mountDecorators} from './decorator-mounts.svelte.js';
  let {editor} = $props();
  $effect(() => editor ? mountDecorators(editor) : undefined);
</script>
