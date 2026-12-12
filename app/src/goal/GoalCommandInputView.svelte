<!-- Port of GoalCommandInputView (packages/client/ui-goal/src/client/GoalCommandInputView.tsx @ 841f76d): the keyed
     `conversation.chat.node` renderer 'command-input'. Right-aligned `/goal` input bubble without ordinary message
     actions. The echoed line decorates its leading `/goal` token as a command chip — the run this Node projects is the
     fact that that token was a command — and keeps the objective, `/goal` mentions included, as plain text. -->
<script module>
  import {GOAL_COMMAND} from '../client-modules/packages/client/ui-goal/src/client/goal-command-input.js';

  const GOAL_COMMANDS = [{start:0, end:GOAL_COMMAND.length + 1, name:GOAL_COMMAND}];
</script>

<script>
  import FactoryOutlet from '../FactoryOutlet.svelte';
  import css from '../ported/packages/client/ui-goal/src/client/GoalCommandInputView.module.css';

  let {node, t, renderFactorySlot} = $props();
  const data = $derived(node.data);
</script>

<div class={css.row} data-command-input="" role="group" aria-label={t('commandInput.aria')}><div class={css.stack}><div
  class={css.bubble}><FactoryOutlet request={renderFactorySlot('conversation.user.text', {
    text:data.text,
    facts:{commands:GOAL_COMMANDS},
    interactive:false,
  })} /></div></div></div>
