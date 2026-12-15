<!-- A slot entry for the ui2-core parity tests that reports which registration-kit seats it received (scoped-slots.tsx
     :646-661): renderSlot for declared children, and SessionProvider when a declared child is Session-scoped. -->
<script>
  let props = $props();
  const kit = $derived(JSON.stringify({renderSlot:typeof props.renderSlot, SessionProvider:typeof props.SessionProvider}));
</script>
<i data-kit-probe={kit}></i>
