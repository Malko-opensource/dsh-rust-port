import type {} from "../../../../../../gateway/declarations/packages/api/workspace-files/src/__generated_remote_client__.js";
import type { ClientRemote } from "../../../../../../gateway/declarations/packages/api/gateway/src/client/index.js";
export interface SupervisedStreamItem<Item> {
    readonly value: Item;
    accept(): void;
}
export interface SupervisedStream<Item> extends AsyncIterable<SupervisedStreamItem<Item>> {
    dispose(): Promise<void>;
}
export interface SupervisedStreamOptions<Item> {
    readonly name: string;
    readonly open: (signal: AbortSignal) => AsyncIterable<Item>;
    readonly ended: (accepted: boolean) => Error;
}
export type WorkspaceFilesNamespace = Pick<ClientRemote['workspaceFiles'], 'stat' | 'changes'>;
export interface WorkspaceFilesRemote {
    $stream<Item>(options: SupervisedStreamOptions<Item>): SupervisedStream<Item>;
    readonly workspaceFiles: WorkspaceFilesNamespace;
}
