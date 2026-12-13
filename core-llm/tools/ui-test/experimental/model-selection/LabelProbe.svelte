<!-- The model-select spec's conversation.input.model.label occupant. -->
<script>
  let {provider, model, placement, selected} = $props();
</script>
<span data-testid={`${placement}-${provider.id}`} data-selected={selected} title={provider.name}>{provider.id}: {model.name}</span>
