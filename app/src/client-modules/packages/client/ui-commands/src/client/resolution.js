import { builtinCommandName } from "../../../../interaction/commands/src/builtin.js";
export function claimToken(descriptor, t) {
    const name = builtinCommandName(descriptor);
    return name === undefined ? descriptor.name : t(`token.${name}`);
}
