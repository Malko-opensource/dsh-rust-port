import type { Branded } from "../../../../../client-types/packages/util/brand/src/index.js";
export type PairingRequestId = Branded<'PairingRequestId'>;
export interface PairingCredential {
    readonly id: PairingRequestId;
    readonly secret: string;
}
export interface PendingPairingRequest {
    readonly id: PairingRequestId;
    readonly code: string;
    readonly authority: string;
    readonly sourceIp: string | null;
    readonly expiresInMs: number;
}
export interface PairingTicket extends PendingPairingRequest, PairingCredential {
    readonly pollIntervalMs: number;
}
export type PairingDecision = 'allow' | 'deny';
export type PairingDecisionResult = 'approved' | 'denied' | 'unavailable';
export interface PairingRequestsValue {
    readonly requests: readonly PendingPairingRequest[];
    readonly pollIntervalMs: number;
}
export type PairingStatus = 'pending' | 'denied' | 'cancelled' | 'expired' | 'slow-down' | 'completed' | 'unavailable';
