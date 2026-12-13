import { CORDIS_TREE_TOPIC } from "../bridge/messages/cordis.js";
import { observeCordisTree } from "./observer.js";
export function publishCordisTree(ctx, publisher, limits) {
    return observeCordisTree(ctx, (snapshot) => {
        publisher.setState(CORDIS_TREE_TOPIC, snapshot);
    }, limits);
}
