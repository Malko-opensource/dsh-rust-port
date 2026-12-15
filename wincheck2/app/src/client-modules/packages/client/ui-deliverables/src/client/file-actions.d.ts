import type { PresentedOpenOutcome } from "./present-open.js";
import type { PresentedAction } from "../presented.js";
declare module "../../../ui-slots/src/client/index.js" {
    interface SlotMap {
        'deliverables.file.actions': {
            kind: 'list';
            scope: 'session';
            owner: {
                readonly actionUrl: string;
                readonly available: boolean;
                readonly pending: boolean;
                readonly onAction: (action: PresentedAction, application?: string) => Promise<PresentedOpenOutcome>;
            };
        };
        'deliverables.review.file.actions': {
            kind: 'list';
            scope: 'session';
            owner: SlotMap['deliverables.file.actions']['owner'];
        };
    }
}
