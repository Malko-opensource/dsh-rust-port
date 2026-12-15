import type {} from "../../../ui-slots/src/client/locale-types.js";
declare module "../../../ui-slots/src/client/locale-types.js" {
  interface LocaleNamespaceMap {
    "shortcuts": keyof typeof import("./locales.ts").zh;
  }
}
