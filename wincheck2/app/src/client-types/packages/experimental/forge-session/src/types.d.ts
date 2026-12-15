import type { ChangeRequestRef, ChangeRequestUpdate } from "../../forge/src/types.js";
import type { SessionSeq } from "../../../../../gateway/declarations/packages/core/session/src/types.js";
export type BindingOrigin = 'created' | 'referenced' | 'discovered' | 'tracked';
export interface ForgeCommandRule {
    readonly id: string;
    readonly version: number;
    readonly executable: string;
    readonly creates: readonly (readonly string[])[];
    readonly references: ForgeCommandGroup;
    readonly apiRequests: ForgeCommandGroup;
    readonly changeRequestPath: string;
    readonly urlMembers: readonly string[];
    select(command: ForgeCommandArguments, environment: Readonly<Record<string, string>>): ForgeCommandSelection | undefined;
}
export interface ForgeCommandGroup {
    readonly subcommands: readonly (readonly string[])[];
    readonly valueOptions: readonly string[];
    readonly flagOptions: readonly string[];
}
export interface ForgeCommandArguments {
    readonly kind: 'reference' | 'api-request';
    readonly subcommand: readonly string[];
    readonly operands: readonly string[];
    readonly values: readonly (readonly [option: string, value: string])[];
}
export type ForgeCommandSelection = {
    readonly url: string;
} | {
    readonly lookup: readonly string[];
};
export interface CommandEvidence {
    readonly urls: 'created' | 'referenced' | null;
    readonly pushes: boolean;
    readonly named: readonly string[];
    readonly rules: readonly string[];
}
export interface BindingRecord {
    readonly action: 'track' | 'dismiss' | 'discover' | 'reference';
    readonly url: string;
}
export interface PendingCommand extends CommandEvidence {
    readonly callId: string;
}
export interface BindingState {
    readonly url: string;
    readonly origin: BindingOrigin;
    readonly dismissed: boolean;
}
export interface PushedBranch {
    readonly remote: string;
    readonly branch: string;
    readonly seq: SessionSeq;
}
export interface ForgeChangeRequestsState {
    readonly pending: readonly PendingCommand[];
    readonly bindings: readonly BindingState[];
    readonly pushes: readonly PushedBranch[];
}
export interface SessionChangeRequest {
    readonly url: string;
    readonly origin: BindingOrigin;
    readonly ref: ChangeRequestRef | null;
    readonly update: ChangeRequestUpdate | null;
}
export type SessionChangeRequestsListener = (changeRequests: readonly SessionChangeRequest[]) => void;
export interface Config {
    discoveryTimeoutMs?: number;
}
declare module "../../../../../gateway/declarations/packages/core/session/src/types.js" {
    interface PluginRecordMap {
        'plugin:forge-session/binding': BindingRecord;
    }
}
declare module "../../../../../gateway/declarations/packages/session/session-projection/src/types.js" {
    interface SessionProjectionMap {
        forgeChangeRequests: readonly BindingState[];
    }
}
