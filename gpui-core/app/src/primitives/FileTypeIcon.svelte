<script>
  import CodeFileIcon from './CodeFileIcon.svelte';
  import TraditionalGlyph from '../ported/packages/client/ui-primitives/src/client/TraditionalGlyph.svelte';
  import { classifyFileType } from '../ported/packages/client/ui-primitives/src/client/file-classification.js';
  import { isCodeFileType } from '../ported/packages/client/ui-primitives/src/client/code-file-types.ts';
  import css from '../ported/packages/client/ui-primitives/src/client/FileTypeIcon.module.css';
  let props = $props();
  const type = $derived('path' in props ? classifyFileType(props.path, props.context) : props.kind);
  const size = $derived(props.size === undefined ? 28 : props.size);
</script>

{#if isCodeFileType(type)}
  <CodeFileIcon {type} {size} className={props.className} />
{:else}
  <TraditionalGlyph {type} {size} className={[css.icon, css[type], props.className].filter(Boolean).join(' ')} />
{/if}
