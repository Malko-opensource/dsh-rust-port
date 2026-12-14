// Port of registerFenceLayers (packages/client/ui-chat/src/client/fence/register.ts @841f76d): Chat's language layers
// in the flow's language-keyed 'conversation.chat.markdown.fence' hoc Slot (display math, unified-diff rows). They
// follow the Slot's declaration and the plugin's lifetime; ids stay literal so the slot catalog can name each layer.
import MathFenceLayer from './MathFenceLayer.svelte';
import DiffFenceLayer from './DiffFenceLayer.svelte';

/**
 * Register Chat's fence layers.
 * @param ctx - the Chat plugin context.
 * @param NS - the Chat locale namespace.
 */
export function registerFenceLayers(ctx, NS) {
  const {slots} = ctx;
  slots.inject('conversation.chat.markdown.fence', () => slots.register({
    name:'conversation.chat.markdown.fence', key:'math', id:'@deepseek-ai/dsh-client-ui-chat/fence/math',
  }, MathFenceLayer));
  slots.inject('conversation.chat.markdown.fence', () => slots.register({
    name:'conversation.chat.markdown.fence', key:'diff', id:'@deepseek-ai/dsh-client-ui-chat/fence/diff', locale:NS,
  }, DiffFenceLayer));
  slots.inject('conversation.chat.markdown.fence', () => slots.register({
    name:'conversation.chat.markdown.fence', key:'patch', id:'@deepseek-ai/dsh-client-ui-chat/fence/diff', locale:NS,
  }, DiffFenceLayer));
}
