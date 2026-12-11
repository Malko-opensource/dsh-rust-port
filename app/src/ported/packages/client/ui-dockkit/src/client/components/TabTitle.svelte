<script>
  import css from "./dockkit.module.css";
  let { children } = $props();
</script>

<span class={css.tabTitle} data-dockkit-tab-title="true">{@render children?.()}</span>
