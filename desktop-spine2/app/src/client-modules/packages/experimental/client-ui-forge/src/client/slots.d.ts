/// <reference types="mdast-util-math" preserve="true" />
/// <reference types="react" preserve="true" />
import type { WorkspaceSelectedHandler } from "../../../../client/ui-conversation/src/client/contract/slots.js";
import type { ChangeRequestRef, ChangeRequestState } from "../../../../../../client-types/packages/experimental/forge/src/types.js";
import type { ForgeLensFile } from "../../../../../../gateway/declarations/packages/experimental/client-ui-forge/src/types.js";
import type { ChangesTarget } from "./changes-address.js";
import type { ForgeLineAnnotation } from "./changes-service.js";
export interface ForgeChangesToolbarProps {
    readonly target: ChangesTarget;
    readonly form: 'bar' | 'menu';
    readonly close: () => void;
}
export interface ForgeChangesFileMenuProps {
    readonly target: ChangesTarget;
    readonly file: ForgeLensFile;
    readonly dismiss: () => void;
}
export interface ForgeLineAnnotationProps {
    readonly target: ChangesTarget;
    readonly path: string;
    readonly annotation: ForgeLineAnnotation;
}
export interface ForgeCommentActionsProps {
    readonly target: ChangesTarget;
    readonly selection: {
        readonly path: string;
        readonly side: 'L' | 'R';
        readonly startLine: number;
        readonly endLine: number;
    };
    readonly empty: boolean;
    readonly busy: boolean;
    readonly send: (deliver: (body: string) => Promise<string | undefined>) => void;
}
export interface ForgeChangeRequestCardActionsProps {
    readonly url: string;
    readonly ref: ChangeRequestRef | null;
    readonly headSha: string | null;
    readonly state: ChangeRequestState | null;
}
export interface ForgeReviewConversationProps {
    readonly headline: string;
    readonly onWorkspaceSelected: WorkspaceSelectedHandler;
}
declare module "../../../../client/ui-slots/src/client/index.js" {
    interface SlotMap {
        'forge.review.conversation': {
            kind: 'single';
            scope: 'session';
            owner: ForgeReviewConversationProps;
        };
        'forge.changes.toolbar': {
            kind: 'list';
            scope: 'session';
            owner: ForgeChangesToolbarProps;
        };
        'forge.changes.file.menu': {
            kind: 'list';
            scope: 'session';
            owner: ForgeChangesFileMenuProps;
        };
        'forge.diff.line.annotation': {
            kind: 'keyed';
            scope: 'session';
            owner: ForgeLineAnnotationProps;
        };
        'forge.diff.comment.actions': {
            kind: 'list';
            scope: 'session';
            owner: ForgeCommentActionsProps;
        };
        'forge.change-request.card.actions': {
            kind: 'list';
            scope: 'session';
            owner: ForgeChangeRequestCardActionsProps;
        };
    }
}
