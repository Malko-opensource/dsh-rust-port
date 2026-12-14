<!-- Port of ReferenceChip (packages/client/ui-conversation/src/client/input/editor/ReferenceChip.tsx): the
     ReferenceChipNode's face. Pure display; identity, invalidation and lifecycle live on the node. -->
<script>
  import clsx from 'clsx';
  import {ReferenceIconRegular} from '../../../projected-ui/packages/client/ui-primitives/src/client/ReferenceIcon/index.js';
  import css from '../../../ported/packages/client/ui-conversation/src/client/input/editor/ReferenceChip.module.css';
  import referenceCss from '../../../ported/packages/client/ui-conversation/src/client/input/editor/composer-editor.module.css';
  let {label, appearance, invalid} = $props();
</script>
<span class={clsx(referenceCss.reference, css.chip, appearance === 'file' && !invalid && referenceCss.openable, invalid && css.invalid)}
  title={label}>{#if appearance === undefined}<span class={css.marker} aria-hidden="true">@</span>{:else}<ReferenceIconRegular
  kind={appearance} size={14} className={css.icon} />{/if}<span class={css.label}>{label}</span></span>
