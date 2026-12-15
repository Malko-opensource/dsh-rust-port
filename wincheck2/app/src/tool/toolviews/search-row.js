// Port of packages/client/ui-tool/src/client/tool/toolviews/search-row.tsx: the grep and glob rows (SearchRow.svelte)
// and their registrant plugin.
import SearchRow from './SearchRow.svelte';
import {CONVERSATION_NS as NS} from '../../ported/packages/client/ui-tool/src/client/locale.ts';

export {SearchRow};

/** Registers the grep and glob conversation rows. */
export const searchToolview = {
  name:'search-toolview',
  inject:['slots'],
  apply(ctx) {
    ctx.slots.inject('tool.call.toolview', function* () {
      yield ctx.slots.register({name:'tool.call.toolview', key:'grep', locale:NS}, SearchRow);
      yield ctx.slots.register({name:'tool.call.toolview', key:'glob', locale:NS}, SearchRow);
    });
  },
};
