<!-- Port of ComposerContentEditable (packages/client/ui-conversation/src/client/input/editor/ComposerContentEditable.tsx):
     the composer's contenteditable host. Binds one shell-owned Lexical editor to the resident div (setRootElement);
     a null editor renders the same div unbound and inert (the no-Session Workspace-trigger state), so switching between
     the two never swaps the element. Editability has one writer: this component reflects `editable` onto the editor. -->
<script>
  let {editor, editable, ...rest} = $props();
  let element = $state(null);
  $effect.pre(() => {
    if (!editor || element === null) return;
    editor.setRootElement(element);
    return () => { editor.setRootElement(null); };
  });
  $effect.pre(() => {
    if (editor) editor.setEditable(editable);
  });
</script>
<!-- Lexical's setRootElement never touches contenteditable; the binding renders it. -->
<div bind:this={element} contenteditable={editor ? (editable ? 'true' : 'false') : undefined} role="textbox" aria-multiline="true"
  data-composer-input="true" {...rest}></div>
