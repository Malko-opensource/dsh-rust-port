import type { RemoteResult } from "../../../../../../gateway/declarations/packages/typert/protocol/src/index.js";
import type { ForgePanelKey } from "./locales.js";
import type { NoticeSource } from "./source.js";
import type { ChangeRequestEntry } from "./status.js";
export interface ActionNoticeKeys {
    readonly done: ForgePanelKey;
    readonly stale?: ForgePanelKey;
    readonly failed: ForgePanelKey;
}
export type ActionReporter = (entry: ChangeRequestEntry, result: RemoteResult<unknown>, keys: ActionNoticeKeys, params?: Readonly<Record<string, string>>) => void;
export declare function actionReporter(notices: NoticeSource, nameOf: (entry: ChangeRequestEntry) => string): ActionReporter;
