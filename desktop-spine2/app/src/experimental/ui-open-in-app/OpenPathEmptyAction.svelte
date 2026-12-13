<!-- Port of OpenPathEmptyAction.tsx: the shared file opening menu with a larger labeled main button, in an
     unpreviewable document's empty state. -->
<script>
  import FileOpenTarget from './FileOpenTarget.svelte';

  let props = $props();
</script>

<FileOpenTarget {...props} empty />
