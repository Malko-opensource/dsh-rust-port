<!-- Port of CommandChip (packages/client/ui-conversation/src/client/input/editor/CommandChip.tsx): the claimed command
     chip's face, with the reference chip's treatment. -->
<script>
  import clsx from 'clsx';
  import css from '../../../ported/packages/client/ui-conversation/src/client/input/editor/ReferenceChip.module.css';
  import referenceCss from '../../../ported/packages/client/ui-conversation/src/client/input/editor/composer-editor.module.css';
  let {token} = $props();
</script>
<span class={clsx(referenceCss.reference, css.chip)}><span class={css.label}>{token}</span></span>
