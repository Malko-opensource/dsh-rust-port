<script>
// One Svelte $props.id() per control id (copy of the liveshare ControlId pattern). The original TranslationSettings
// takes its provider and language ids from two useId() calls in the component itself; a Svelte component has one
// $props.id(), so TranslationSettings renders one of these outside its SettingsForm branch and binds the second id,
// which then survives the form becoming unavailable and available again. Renders nothing.
let { id = $bindable() } = $props();
const own = $props.id();
id = own;
</script>
