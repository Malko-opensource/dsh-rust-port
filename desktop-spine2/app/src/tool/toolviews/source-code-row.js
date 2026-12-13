// Port of packages/client/ui-tool/src/client/tool/toolviews/source-code-row.tsx: the source rows of the program tools
// (SourceCodeRow.svelte) and their registrant plugin.
import SourceCodeRow from './SourceCodeRow.svelte';
import {CONVERSATION_NS as NS} from '../../ported/packages/client/ui-tool/src/client/locale.ts';

export {SourceCodeRow};

/** Registers the source rows of the program tools. */
export const sourceCodeToolview = {
  name:'source-code-toolview',
  inject:['slots'],
  apply(ctx) {
    ctx.slots.inject('tool.call.toolview', function* () {
      yield ctx.slots.register({name:'tool.call.toolview', key:'run_code', locale:NS}, SourceCodeRow);
      yield ctx.slots.register({name:'tool.call.toolview', key:'cua_run_code', locale:NS}, SourceCodeRow);
    });
  },
};
