<script>
import ChatLinesOutlineArtwork from "../icons/shared-artwork/ChatLinesOutlineArtwork.svelte";
import BrowseOutlineArtwork from "../icons/shared-artwork/BrowseOutlineArtwork.svelte";
import FolderCloseArtwork from "../icons/shared-artwork/FolderCloseArtwork.svelte";
let { kind, size = 16, className, strokeWidth } = $props();
</script>

{#each [kind] as switchValue}{#if switchValue === 'session'}<ChatLinesOutlineArtwork size={size} className={className} strokeWidth={strokeWidth}></ChatLinesOutlineArtwork>{:else if switchValue === 'file'}<BrowseOutlineArtwork size={size} className={className} strokeWidth={strokeWidth}></BrowseOutlineArtwork>{:else if switchValue === 'folder'}<FolderCloseArtwork size={size} className={className} strokeWidth={strokeWidth}></FolderCloseArtwork>{/if}{/each}
