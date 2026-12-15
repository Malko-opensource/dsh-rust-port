<script>
// One Svelte $props.id() per control id. The original hooks (useShareCreateForm, useShareEdit) take each control
// id from its own useId() call; a component has one $props.id(), so ShareDialog renders one of these per id and
// binds the result into the state factories' options. Renders nothing.
let { id = $bindable() } = $props();
const own = $props.id();
id = own;
</script>
