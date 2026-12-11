import type {} from "../../../ui-slots/src/client/locale-types.js";
declare module "../../../ui-slots/src/client/locale-types.js" {
  interface LocaleNamespaceMap {
    "shortcuts.layout": keyof typeof import("./shortcut-locales.ts").zh;
  }
}
