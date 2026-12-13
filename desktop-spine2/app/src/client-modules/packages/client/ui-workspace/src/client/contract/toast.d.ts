import type { FactoryComponentPropsOf, InjectFace, PropsLocale, PropsRenderFactories, PropsRuntime, PropsStore } from "../../../../ui-slots/src/client/index.js";
import type { RowToastState, WorkspaceViewStoreHandle } from "./slots.js";
export type ToastKind = RowToastState['kind'];
export type ToastNotice<K extends ToastKind> = Extract<RowToastState, {
    kind: K;
}>;
export interface ToastDisplay {
    text: string;
    tone: 'plain' | 'warning' | 'success';
    holdMs?: number;
    actions?: readonly {
        label: string;
        prefix?: string;
        onClick: () => void;
    }[];
}
export interface ToastOccurrence extends ToastDisplay {
    seq: number;
    onDone: () => void;
}
export interface ToastDisplayInjected<K extends ToastKind> {
    display: (notice: ToastNotice<K>, t: PropsLocale<'workspace'>['t'], dismiss: () => void) => ToastDisplay;
}
export type ToastEntryProps<P extends PropsRuntime<'workspace.toast'>> = P & PropsLocale<'workspace'> & PropsRenderFactories & InjectFace<{
    display: (notice: P, t: PropsLocale<'workspace'>['t'], dismiss: () => void) => ToastDisplay;
}>;
export interface ArchiveToastInjected extends ToastDisplayInjected<'archived' | 'stoppedAndArchived'> {
    filterAction: (t: PropsLocale<'workspace'>['t'], dismiss: () => void) => NonNullable<ToastDisplay['actions']>[number];
}
export type ArchiveToastEntryProps = PropsRuntime<'workspace.toast', 'archived' | 'stoppedAndArchived'> & PropsLocale<'workspace'> & PropsRenderFactories & PropsStore<WorkspaceViewStoreHandle> & InjectFace<ArchiveToastInjected>;
export type WorkspaceToastProps = FactoryComponentPropsOf<'workspace.toast.content'>;
export interface WorkspaceToastOwnerProps {
    dismissToast: () => void;
}
declare module "../../../../ui-slots/src/client/index.js" {
    interface SlotMap {
        'workspace.toast': {
            kind: 'keyed';
            scope: 'root';
            owner: WorkspaceToastOwnerProps;
            keyProps: {
                [K in ToastKind]: ToastNotice<K>;
            };
        };
    }
    interface SlotFactoryMap {
        'workspace.toast.content': {
            scope: 'root';
            props: ToastOccurrence;
        };
    }
}
