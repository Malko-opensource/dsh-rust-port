import type {} from "../../../ui-slots/src/client/locale-types.js";
declare module "../../../ui-slots/src/client/locale-types.js" {
  interface LocaleNamespaceMap {
    "schedule.catalog": import("./locales.ts").ScheduleCatalogKey;
    "schedule.manager": import("./task-manager-locales.ts").TaskManagerKey;
  }
}
