/**
 * Command UI plugin, browser half: CommandUiRuntime (`ctx.commandUi`) owning the
 * capability-keyed directory cache, the '/' command source, the client
 * contribution registry, and the per-session popupSelect controllers; the
 * popupSelect shell self-registers into conversation.input.overlay with
 * per-session resolution.
 *
 * Port of packages/client/ui-commands/src/client/index.ts (package '@deepseek-ai/dsh-client-ui-commands', client
 * entry). Same value exports (CommandUiRuntime, CommandDirectory, filterOptions, PopupSelectController, inject,
 * apply) and the same registration; PopupSelectView is the Svelte port (./PopupSelectView.svelte).
 */
import { CommandUiRuntime } from './service.js';
import PopupSelectView from './PopupSelectView.svelte';
import { en, ja, es, fr, de, ru, pt, zh } from './locales.js';
export { CommandUiRuntime } from './service.js';
export { CommandDirectory } from './directory.js';
export { filterOptions, PopupSelectController } from './popup.js';
/** Dictionary namespace owned by this plugin. */
const NS = 'command';
/** Required services: the '/' source registry, session scopes, commands Remote, and locale registry. */
export const inject = ['inputTriggers', 'sessions', 'remote', 'remote.commands', 'locale'];
/**
 * Mount the command service and its per-session popupSelect overlay.
 * @param ctx - client root context.
 */
export function apply(ctx) {
    ctx.effect(() => ctx.locale.register(NS, { zh, en, ja, es, fr, de, ru, pt }), 'ui-commands: dictionaries');
    ctx.plugin(CommandUiRuntime);
    ctx.inject(['slots', 'commandUi', 'sessions'], (scope) => {
        const command = scope.commandUi;
        const sessions = scope.get('sessions');
        scope.slots.inject('conversation.input.overlay', () => scope.slots.register({
            name: 'conversation.input.overlay',
            id: 'command-popup',
            order: 1,
            locale: NS,
            inject: (sessionId) => {
                const actx = sessions.scope(sessionId);
                if (actx === undefined)
                    throw new Error(`ui-commands: session "${String(sessionId)}" resolved no scope`);
                return { popup: command.popupFor(actx) };
            },
        }, PopupSelectView));
    });
}
