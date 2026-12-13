import type {} from "../../../ui-slots/src/client/locale-types.js";
declare module "../../../ui-slots/src/client/locale-types.js" {
  interface LocaleNamespaceMap {
    "settings.sessionLog": keyof typeof import("./locales.ts").en;
  }
}
