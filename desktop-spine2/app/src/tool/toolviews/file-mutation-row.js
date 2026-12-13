// Port of packages/client/ui-tool/src/client/tool/toolviews/file-mutation-row.tsx: file-mutation conversation rows
// (FileMutationRow.svelte) and their registrant plugin.
import FileMutationRow from './FileMutationRow.svelte';
import {toolFileInject} from '../../client-modules/packages/client/ui-tool/src/client/tool/file-menu.js';
import {CONVERSATION_NS as NS} from '../../ported/packages/client/ui-tool/src/client/locale.ts';

export {FileMutationRow};

/** Registers file-mutation conversation rows. */
export const fileMutationToolview = {
  name:'file-mutation-toolview',
  inject:['slots', 'sessions'],
  apply(ctx) {
    ctx.slots.inject('tool.call.toolview', function* () {
      yield ctx.slots.register({name:'tool.call.toolview', key:'apply_patch', locale:NS, inject:toolFileInject(ctx)}, FileMutationRow);
      yield ctx.slots.register({name:'tool.call.toolview', key:'edit', locale:NS, inject:toolFileInject(ctx)}, FileMutationRow);
      yield ctx.slots.register({name:'tool.call.toolview', key:'write', locale:NS, inject:toolFileInject(ctx)}, FileMutationRow);
    });
  },
};
