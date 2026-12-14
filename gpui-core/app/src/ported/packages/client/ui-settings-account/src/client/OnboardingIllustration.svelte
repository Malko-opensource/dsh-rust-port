<script>
  import css from "./DesktopOnboarding.module.css";
  let { className = "", src, darkSrc, colorScheme } = $props();
</script>

<div class={`${css.illustration} ${className}`} aria-hidden="true"><img src={(colorScheme === 'dark' ? darkSrc : src) || null} alt="" /></div>
