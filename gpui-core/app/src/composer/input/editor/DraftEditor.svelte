<!-- Port of DraftEditor (packages/client/ui-conversation/src/client/input/editor/DraftEditor.tsx): the text area over
     the InputBar's borrowed editor — the scrollport, the editable surface, the placeholder (the
     `conversation.input.placeholder` chain for a Session while the empty editor accepts input) and the decorator faces. -->
<script>
  import HoverCardGroup from '../../../primitives/HoverCardGroup.svelte';
  import ForwardSlot from '../../../ForwardSlot.svelte';
  import ComposerContentEditable from './ComposerContentEditable.svelte';
  import DecoratorPortals from './DecoratorPortals.svelte';
  let {classNames:css, editor, scrollElement = $bindable(null), editable, editorDisabled, phase, placeholderText, ariaLabel,
    workspaceTrigger = false, workspacePickerOpen = false, onWorkspaceKeyDown, hint = null, showPlaceholder,
    placeholderSessionId, renderSlotChain} = $props();
  // React's useId counterpart.
  const placeholderId = $props.id();
</script>
<div bind:this={scrollElement} class={css.scroll} data-input-scroll="true"><HoverCardGroup className={css.grow}><ComposerContentEditable
  editor={workspaceTrigger ? null : editor} {editable}
  class={[css.input, editorDisabled && css.inputDisabled]} data-phase={phase}
  aria-disabled={editorDisabled || undefined} data-placeholder={placeholderText} aria-label={ariaLabel}
  aria-labelledby={showPlaceholder && placeholderSessionId !== undefined ? placeholderId : undefined}
  aria-haspopup={workspaceTrigger ? 'menu' : undefined} aria-expanded={workspaceTrigger ? workspacePickerOpen : undefined}
  tabindex={workspaceTrigger ? 0 : undefined} onkeydown={workspaceTrigger ? onWorkspaceKeyDown : undefined}
  style={hint === null ? undefined : `--dsh-composer-hint: ${JSON.stringify(hint)}`} />{#if showPlaceholder}<div
  id={placeholderId} aria-hidden="true" class={css.placeholder} data-composer-placeholder="true">{#if placeholderSessionId === undefined
  || renderSlotChain === undefined}{placeholderText}{:else}{#snippet fallback()}{placeholderText}{/snippet}<ForwardSlot
  request={renderSlotChain('conversation.input.placeholder', {sessionId:placeholderSessionId}, {fallback})} />{/if}</div>{/if}<DecoratorPortals
  editor={workspaceTrigger ? null : editor} /></HoverCardGroup></div>
