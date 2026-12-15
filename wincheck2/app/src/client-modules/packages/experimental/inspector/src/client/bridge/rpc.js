import { InspectorQueryConnection } from "../../shared/bridge/rpc.js";
export class ClientBridgeRpc extends InspectorQueryConnection {
    connectSocket(source, socket) {
        this.connect(source.sourceId, source.generation, {
            send: (frame) => {
                if (socket.readyState !== WebSocket.OPEN)
                    throw new Error('Inspector Client query socket is not connected');
                socket.send(JSON.stringify(frame));
            },
        });
    }
}
