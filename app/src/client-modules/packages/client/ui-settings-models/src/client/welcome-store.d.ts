import { type SnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import type { ConfigForm } from "../../../../../../client-types/packages/client/ui-settings/src/client/index.js";
export interface WelcomeNoticeState {
    status: 'idle' | 'loading' | 'ready' | 'saving' | 'error';
    acknowledged: boolean;
    error: string | null;
}
export type WelcomeSection = Record<string, unknown>;
export declare function decodeWelcomeSection(section: unknown): WelcomeSection;
export declare class WelcomeNoticeStore {
    private readonly scope;
    readonly store: SnapshotStore<WelcomeNoticeState>;
    private saving;
    private following;
    constructor(scope: ConfigForm<WelcomeSection>);
    load(): Promise<void>;
    acknowledge(): Promise<boolean>;
    dispose(): void;
    private derive;
}
