<!-- Test probe of a rune module ported from a React hook: `create(() => input)` builds it once, as a component's
     initialization does; `show` projects what it returns for the record, and `expose` hands it to the test's steps. -->
<script>
  let { create, input, show, expose } = $props();
  // The factory is called once, at initialization, as the component that owns a ported hook calls it.
  // svelte-ignore state_referenced_locally
  const result = create(() => input);
  $effect.pre(() => { expose(result); });
</script>
<pre>{JSON.stringify(show(result))}</pre>
