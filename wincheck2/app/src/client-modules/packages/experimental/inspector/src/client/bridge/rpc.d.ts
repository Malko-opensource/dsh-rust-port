import type { InspectorSourceDescriptor } from "../../../../../../../client-types/packages/experimental/inspector/src/shared/bridge/messages/observation.js";
import { InspectorQueryConnection } from "../../shared/bridge/rpc.js";
export declare class ClientBridgeRpc extends InspectorQueryConnection {
    connectSocket(source: InspectorSourceDescriptor, socket: WebSocket): void;
}
