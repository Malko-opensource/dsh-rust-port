import type {} from "../../../../../../ported/packages/client/locale/src/client/index.locale.js";
import type {} from "../../../../../../ported/packages/client/ui-schedule/src/client/index.locale.js";
declare module "../../../ui-slots/src/client/index.js" {
    interface LocaleNamespaceMap {
        "common": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["common"];
        "schedule.manager": import("../../../../../../ported/packages/client/ui-slots/src/client/locale-types.js").LocaleNamespaceMap["schedule.manager"];
    }
}
import type { TranslateNS } from "../../../../../../client-types/packages/client/locale/src/client/index.js";
import type { SidebarRightTabDefinition, SidebarRightTabParamsMap, SidebarRightNavigationParams } from "../../../../../../client-types/packages/client/ui-sidebar-right/src/client/index.js";
import type { ScheduleId } from "../../../../../../gateway/declarations/packages/schedule/schedule/src/types.js";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
export declare const SCHEDULE_TASK_ID = "@deepseek-ai/dsh-client-ui-schedule/task";
export declare const SCHEDULE_TASK_KIND = "scheduleTask";
declare module "../../../../../../client-types/packages/client/ui-sidebar-right/src/client/index.js" {
    interface SidebarRightTabParamsMap {
        scheduleTask: {
            sessionId: SessionId;
            id: ScheduleId;
        };
    }
}
export declare function scheduleTaskDefinition(t: TranslateNS<'schedule.manager'>): SidebarRightTabDefinition;
export declare function scheduleTaskParams(params: SidebarRightNavigationParams): SidebarRightTabParamsMap['scheduleTask'] | undefined;
