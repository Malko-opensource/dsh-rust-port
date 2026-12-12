/** Command identity and localized input spelling over the effective Host catalog. */
import { builtinCommandName } from '../client-modules/packages/interaction/commands/src/builtin.js';
/**
 * Select the input spelling for a menu-picked command.
 * @param descriptor - effective Host descriptor.
 * @param t - command-namespace translator.
 * @returns localized spelling for a known definition, otherwise its registered name.
 */
export function claimToken(descriptor, t) {
    const name = builtinCommandName(descriptor);
    return name === undefined ? descriptor.name : t(`token.${name}`);
}
