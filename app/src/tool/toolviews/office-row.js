// Port of packages/client/ui-tool/src/client/tool/toolviews/office-row.tsx: the Office rows (OfficeRow.svelte) and
// their registrant plugin under the current and earlier tool names.
import OfficeRow from './OfficeRow.svelte';
import {toolFileInject} from '../../client-modules/packages/client/ui-tool/src/client/tool/file-menu.js';
import {CONVERSATION_NS as NS} from '../../ported/packages/client/ui-tool/src/client/locale.ts';

export {OfficeRow};

/** Registers the Office toolviews under the current and earlier tool names. */
export const officeToolview = {
  name:'office-toolview',
  inject:['slots', 'sessions'],
  /**
   * Register Office rows into the Tool-owned keyed view slot.
   * @param ctx - registrant context (disposal rides ctx.effect inside slots.register).
   */
  apply(ctx) {
    ctx.slots.inject('tool.call.toolview', function* () {
      yield ctx.slots.register({name:'tool.call.toolview', key:'document_render', locale:NS, inject:toolFileInject(ctx)}, OfficeRow);
      yield ctx.slots.register({name:'tool.call.toolview', key:'document_convert', locale:NS, inject:toolFileInject(ctx)}, OfficeRow);
      yield ctx.slots.register({name:'tool.call.toolview', key:'document_recalculate', locale:NS, inject:toolFileInject(ctx)}, OfficeRow);
      // The `office_*` keys are the earlier tool names, kept so calls in older Sessions keep the Office row.
      yield ctx.slots.register({name:'tool.call.toolview', key:'office_render', locale:NS, inject:toolFileInject(ctx)}, OfficeRow);
      yield ctx.slots.register({name:'tool.call.toolview', key:'office_convert', locale:NS, inject:toolFileInject(ctx)}, OfficeRow);
      yield ctx.slots.register({name:'tool.call.toolview', key:'office_recalculate', locale:NS, inject:toolFileInject(ctx)}, OfficeRow);
    });
  },
};
