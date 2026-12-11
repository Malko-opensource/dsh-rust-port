import type { Component } from "svelte";
import type { PropsRenderSlots } from "../../../../../../../../client-modules/packages/client/ui-slots/src/client/index.js";
declare module "../../../../../../../../client-modules/packages/client/ui-slots/src/client/index.js" {
  interface SlotMap {
    'conversation.chat.aside': {
    kind: 'single';
    scope: 'session';
};
  }
}
export declare const ChatAside: Component<Pick<PropsRenderSlots<"conversation.chat.aside">, "renderSlot">>;
