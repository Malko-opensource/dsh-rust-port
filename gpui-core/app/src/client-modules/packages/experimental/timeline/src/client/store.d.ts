import type { EngineStoreHandle } from "../../../../../../ported/packages/client/store/src/client/index.ts";
import type { IntervalReport, Task, Tree } from "../../../../../../client-types/packages/experimental/timeline/src/records.js";
import type { EditableSettings } from "../../../../../../client-type-fragments/packages/experimental/timeline/src/client/Settings.js";
import type { DetailTarget } from "./navigation.js";
export interface AnnotationDraft {
    open: boolean;
    text: string;
    id: string | null;
    busy: boolean;
    messageKey: 'annotationSaved' | 'annotationNotifyFailed' | 'annotationSaveFailed' | null;
}
export declare const emptyDraft: AnnotationDraft;
export interface AnnotationDraftControl {
    draft: AnnotationDraft;
    update: (patch: Partial<AnnotationDraft>) => void;
}
export interface ViewState {
    tree: Tree['id'] | null;
    collapsed: Record<string, Task['id'][]>;
    zoom: number | null;
    level: number | 'all' | null;
    scrollMs: number;
    scrollLeft: number;
    anchor: number | null;
    historyReport: IntervalReport['id'] | null | undefined;
    tab: 'tasks' | 'timeline';
    historyOpen: boolean;
    details: Record<'tasks' | 'timeline', {
        target: DetailTarget;
        scrollTop: number;
    }[]>;
    drafts: Record<string, AnnotationDraft>;
}
export declare function createViewStore(): EngineStoreHandle<ViewState, {
    open: (state: ViewState, tree: Tree['id'], task?: Task['id']) => void;
    forgetTree: (state: ViewState, tree: Tree['id']) => void;
    update: (state: ViewState, patch: Partial<ViewState>) => void;
    toggle: (state: ViewState, tree: Tree['id'], id: Task['id']) => void;
    draft: (state: ViewState, key: string, patch: Partial<AnnotationDraft>) => void;
}>;
export interface SettingsState {
    draft: EditableSettings | null;
    revision: number | undefined;
    level: number;
    units: ('minute' | 'hour')[];
    saving: boolean;
    messageKey: 'saved' | 'saveFailed' | null;
}
export declare function createSettingsStore(): EngineStoreHandle<SettingsState, {
    update: (state: SettingsState, patch: Partial<SettingsState>) => void;
}>;
