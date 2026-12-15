// Port of packages/client/ui-tool/src/client/tool/toolviews/read-image-row.tsx: the read_image row (ReadImageRow.svelte)
// and its registrant plugin. Declaring `tool.call.images` as a child slot authorizes this entry's `renderSlot` to
// dispatch the gallery; the attachment presentation plugin fills that slot.
import ReadImageRow from './ReadImageRow.svelte';
import {toolFileInject} from '../../client-modules/packages/client/ui-tool/src/client/tool/file-menu.js';
import {CONVERSATION_NS as NS} from '../../ported/packages/client/ui-tool/src/client/locale.ts';

export {ReadImageRow};

/**
 * The read_image row as a plain registrant plugin following the atomic Tool-view declaration across independent
 * activation and reload lifetimes.
 */
export const readImageToolview = {
  name:'read-image-toolview',
  inject:['slots', 'sessions'],
  /**
   * Register the read_image row into the Tool-owned keyed view slot.
   * @param ctx - registrant context (disposal rides ctx.effect inside slots.register).
   */
  apply(ctx) {
    ctx.slots.inject('tool.call.toolview', () =>
      ctx.slots.register({
        name:'tool.call.toolview',
        key:'read_image',
        locale:NS,
        inject:toolFileInject(ctx),
        children:{'tool.call.images':{kind:'single', scope:'session'}},
      }, ReadImageRow));
  },
};
