// Port of packages/client/ui-tool/src/client/tool/toolviews/bash-sample.tsx: the Bash row (BashRow.svelte) and its
// registrant plugin.
import BashRow from './BashRow.svelte';
import {CONVERSATION_NS as NS} from '../../ported/packages/client/ui-tool/src/client/locale.ts';

export {BashRow};

/** Registers the standalone Bash conversation-row sample. */
export const bashToolviewSample = {
  name:'bash-toolview-sample',
  inject:['slots'],
  apply(ctx) {
    ctx.slots.inject('tool.call.toolview', () =>
      ctx.slots.register({name:'tool.call.toolview', key:'bash', locale:NS}, BashRow));
  },
};
