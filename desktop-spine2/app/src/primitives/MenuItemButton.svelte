<script>
import MenuRow from "./MenuRow.svelte";
let { onSelect, ...props }=$props();
</script>
<MenuRow {...props} decorativeIcon={false} onClick={onSelect}/>
