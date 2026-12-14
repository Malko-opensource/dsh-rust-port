import remote from "../../../../../../gateway/remotes/owners/dsh-frame-forwarding.js";
import { mountFrameForwarding } from "./mount.js";
export { inject } from "./mount.js";
export function apply(ctx) {
    return mountFrameForwarding(ctx, remote);
}
