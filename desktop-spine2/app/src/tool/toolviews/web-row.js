// Port of packages/client/ui-tool/src/client/tool/toolviews/web-row.tsx: the web search and fetch rows (WebRow.svelte)
// and their registrant plugin.
import WebRow from './WebRow.svelte';
import {CONVERSATION_NS as NS} from '../../ported/packages/client/ui-tool/src/client/locale.ts';

export {WebRow};

/** Registers the web search and fetch conversation rows. */
export const webToolview = {
  name:'web-toolview',
  inject:['slots'],
  apply(ctx) {
    ctx.slots.inject('tool.call.toolview', function* () {
      yield ctx.slots.register({name:'tool.call.toolview', key:'web_search', locale:NS}, WebRow);
      yield ctx.slots.register({name:'tool.call.toolview', key:'web_fetch', locale:NS}, WebRow);
    });
  },
};
