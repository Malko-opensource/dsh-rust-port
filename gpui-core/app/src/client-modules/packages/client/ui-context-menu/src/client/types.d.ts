/// <reference types="react" preserve="true" />
import type { ShortcutCommandId } from "../../../../../../client-types/packages/client/shortcuts/src/client/index.js";
import type { ObservableSnapshot } from "../../../../../../ported/packages/client/store/src/client/contract.ts";
import type { SessionId } from "../../../../../../gateway/declarations/packages/core/session/src/types.js";
import type { PaneId, TabRecord } from "../../../ui-dockkit/src/client/contract/types.js";
import type { HTMLAttributes } from "../../../../../../presentation-types.js";
export type ContextMenuTriggerProps = Pick<HTMLAttributes<HTMLElement>, 'onContextMenu' | 'onKeyDown' | 'tabIndex'>;
export interface ContextMenuBindings {
    getTriggerProps: (target: ContextMenuTarget | (() => ContextMenuTarget) | undefined, handlers?: ContextMenuTriggerProps, opener?: string) => ContextMenuTriggerProps;
}
export type UseContextMenu = () => ContextMenuBindings;
export interface ContextMenuTargetMap {
    session: {
        readonly sessionId: SessionId;
        readonly displayTitle: string;
    };
    file: {
        readonly sessionId: SessionId;
        readonly path: string;
        readonly line?: number;
        readonly paneId?: PaneId;
    };
    directory: {
        readonly sessionId: SessionId;
        readonly path: string;
    };
    url: {
        readonly sessionId: SessionId;
        readonly url: string;
    };
    image: {
        readonly sessionId?: SessionId;
        readonly url: string;
        readonly name?: string;
        readonly mediaType?: string;
        readonly path?: string;
    };
    tab: {
        readonly sessionId: SessionId;
        readonly paneId: PaneId;
        readonly tab: TabRecord;
    };
}
export type ContextMenuTarget = {
    [K in keyof ContextMenuTargetMap]: {
        readonly kind: K;
        readonly value: ContextMenuTargetMap[K];
    };
}[keyof ContextMenuTargetMap];
export interface ContextMenuButtonProps {
    readonly target: ContextMenuTarget;
    readonly label: string;
    readonly size?: 'sm' | 'row';
    readonly opener?: string | undefined;
}
export interface MenuPoint {
    readonly x: number;
    readonly y: number;
}
export interface ContextMenuIcon {
    readonly key: string;
    readonly src?: string;
}
export interface MenuActionView {
    readonly id: string;
    readonly label: string;
    readonly commandId?: ShortcutCommandId;
    readonly disabled?: boolean;
    readonly icon?: ContextMenuIcon;
    readonly danger?: boolean;
    readonly separatorBefore?: boolean;
    readonly afterContent?: boolean;
    readonly children?: readonly MenuActionView[];
}
export interface MenuAction extends Omit<MenuActionView, 'children'> {
    readonly children?: readonly MenuAction[];
    readonly failureLabel?: string;
    readonly run?: () => void | Promise<void>;
}
export interface MenuContribution<K extends keyof ContextMenuTargetMap> {
    readonly id: string;
    readonly target: K;
    readonly order: number;
    observe?(target: ContextMenuTargetMap[K]): readonly ObservableSnapshot<unknown>[];
    resolve(target: ContextMenuTargetMap[K], signal: AbortSignal): readonly MenuAction[] | Promise<readonly MenuAction[]>;
}
export interface MenuResolution {
    readonly source: ObservableSnapshot<readonly MenuActionView[]>;
    readonly ready: Promise<void>;
    select(id: string): void;
    dispose(): void;
}
export interface ContextMenus {
    readonly active: ObservableSnapshot<ContextMenuTarget | null>;
    readonly opener: ObservableSnapshot<string | null>;
    readonly registeredKinds: ObservableSnapshot<readonly (keyof ContextMenuTargetMap)[]>;
    register<K extends keyof ContextMenuTargetMap>(contribution: MenuContribution<K>): () => void;
    open(target: ContextMenuTarget, point: MenuPoint, options?: {
        readonly opener: string;
    }): void;
    resolve(target: ContextMenuTarget): MenuResolution;
    close(): void;
    notify(text: string, success?: boolean, action?: {
        readonly label: string;
        readonly run: () => void | Promise<void>;
        readonly failureLabel: string;
    }): void;
}
