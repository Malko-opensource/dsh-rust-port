<script>
// Port of ViewerBrandMark (viewer-brand.tsx): the shipped Harness logo at the shell's requested size.
import FishLogo from '../../shell-views/FishLogo.svelte';
let { size } = $props();
</script>
<FishLogo {size} />
