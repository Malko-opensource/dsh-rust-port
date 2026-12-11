import type { Branded } from "../../../../../client-types/packages/util/brand/src/index.js";
export type DesktopBrowserLeaseId = Branded<'DesktopBrowserLeaseId'>;
export interface DesktopBrowserReservation {
    readonly lease: DesktopBrowserLeaseId;
    readonly partition: string;
}
export interface DesktopBrowserOpenRequest {
    readonly lease: DesktopBrowserLeaseId;
    readonly url: string;
}
export interface DesktopBrowserBridge {
    acquire(workspace: string): Promise<DesktopBrowserReservation>;
    release(lease: DesktopBrowserLeaseId): Promise<void>;
    onOpenRequested(lease: DesktopBrowserLeaseId, listener: (url: string) => void): () => void;
}
