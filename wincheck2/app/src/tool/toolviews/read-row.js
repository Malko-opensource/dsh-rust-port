// Port of packages/client/ui-tool/src/client/tool/toolviews/read-row.tsx: the read row (ReadRow.svelte) and its
// registrant plugin.
import ReadRow from './ReadRow.svelte';
import {toolFileInject} from '../../client-modules/packages/client/ui-tool/src/client/tool/file-menu.js';
import {CONVERSATION_NS as NS} from '../../ported/packages/client/ui-tool/src/client/locale.ts';

export {ReadRow};

/** Registers the read tool's conversation row. */
export const readToolview = {
  name:'read-toolview',
  inject:['slots', 'sessions'],
  apply(ctx) {
    ctx.slots.inject('tool.call.toolview', () =>
      ctx.slots.register({name:'tool.call.toolview', key:'read', locale:NS, inject:toolFileInject(ctx)}, ReadRow));
  },
};
