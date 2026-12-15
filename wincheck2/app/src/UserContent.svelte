<script>
  import FileTypeIcon from './primitives/FileTypeIcon.svelte';
  import UserMessageBubble from './primitives/UserMessageBubble.svelte';
  import JsonBlock from './primitives/JsonBlock.svelte';
  import { fileExtension } from './ported/packages/client/ui-primitives/src/client/file-classification.js';
  import { fileSizeText } from './ported/packages/client/ui-primitives/src/client/file-size.ts';
  import css from './ported/packages/client/ui-chat/src/client/chat/MessageItem.module.css';
  let { content, words, imageSlot, textSlot, loadImage, facts, interactive = false, ellipsis = false } = $props();
  const compact = $derived(content.attachments.length > 1);
</script>

<div class={css.userStack}>
  {#if content.attachments.length}
    <div class={css.attachmentRow} data-message-attachments="true">
      {#each content.attachments as attachment, index (attachment.type + ':' + index)}
        {#if attachment.type === 'image'}
          {@render imageSlot({ images: [attachment.image], loadImage, align: 'end', compact })}
        {:else}
          {@const file = attachment.file}
          <span class={css.fileCard} title={file.name}>
            <FileTypeIcon path={file.name} className={css.fileIcon} />
            <span class={css.fileContent}>
              <span class={css.fileName}>{file.name}</span>
              <span class={css.fileMeta}>{[fileExtension(file.name).toUpperCase().slice(0, 8), fileSizeText(file.bytes)].filter(Boolean).join(' ')}</span>
            </span>
          </span>
        {/if}
      {/each}
    </div>
  {/if}
  {#if content.text !== '' || content.extraBlocks.length > 0}
    <UserMessageBubble data-message-bubble="" data-text-interaction-source="">
      {@render textSlot({ text: content.text, facts, interactive, ellipsis })}
      {#each content.extraBlocks as block}
        <JsonBlock label={words['message.extraBlock']} payload={block} truncatedLabel={total => words['json.truncated'].replace('{total}', String(total))} />
      {/each}
    </UserMessageBubble>
  {/if}
  {#if content.referenceLabels?.length}
    <div class={css.referenceSummary}>{words['message.referenceSummary'].replace('{labels}', () => content.referenceLabels.join(words['message.referenceSeparator']))}</div>
  {/if}
</div>
