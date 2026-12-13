import type {} from "../../../ui-slots/src/client/locale-types.js";
declare module "../../../ui-slots/src/client/locale-types.js" {
  interface LocaleNamespaceMap {
    "common": import("../locales/index.ts").CommonKey;
    "settings.locale": import("../locales/settings.ts").SettingsLocaleKey;
  }
}
