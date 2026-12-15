<!-- Test root for permission-presets-registration.test.js: the product settings Display group host
     (app/src/settings-views/GeneralGroup/DisplayGroup.svelte), which renders the `settings.general.group.display.item`
     list, mounted as the registry root with the same child declaration settings-views/plugin.js gives it. -->
<script>
  import DisplayGroup from '../../../../app/src/settings-views/GeneralGroup/DisplayGroup.svelte';
  let {renderSlot} = $props();
</script>
<div data-display-group=""><DisplayGroup {renderSlot} /></div>
