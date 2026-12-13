<!-- Stand-in for the port's lazily imported TerminalBody.svelte in sidebar-terminal-apply.test.js: renders the recorder
     the apply spec mocks terminal.tsx with, as the original's lazy wrapper renders the mocked TerminalBody. -->
<script>
  import { TerminalBody } from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/terminal.tsx';
  let props = $props();
  TerminalBody({ ...props });
</script>
