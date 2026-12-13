import { selectSessionDirectory } from "../../../../api/session-controller/src/client/sessions/directories.js";
import { OPEN_IN_APP_ICON_PREFIX_ROUTE } from "../../../../host/open-in-app/src/shared.js";
import { APP_LABEL_KEY } from "../../../../../../ported/packages/client/ui-open-in-app/src/client/applications.ts";
export function registerSessionOpenWith(ctx, controller, t, report) {
    const resolve = ({ sessionId }) => {
        const directory = selectSessionDirectory(ctx.sessions.list.getSnapshot(), sessionId);
        const applications = (controller.apps.getSnapshot() ?? []).flatMap((id) => {
            const key = APP_LABEL_KEY[id];
            return key === undefined ? [] : [{ id, name: t(key) }];
        });
        if (!directory || applications.length === 0)
            return [];
        const disabled = controller.operation.getSnapshot().phase === 'busy';
        return [{
                id: 'openWith', label: t('menu.openIn'), icon: { key: 'open-in-app.application' }, disabled,
                children: applications.map(({ id, name }) => ({
                    id: `app:${id}`, label: name, disabled,
                    icon: { key: 'open-in-app.application', src: `${OPEN_IN_APP_ICON_PREFIX_ROUTE}/${id}` },
                    run: async () => {
                        const outcome = await controller.launch(id, directory);
                        if (outcome.kind === 'opened')
                            controller.choose(id);
                        report(outcome);
                    },
                })),
            }];
    };
    for (const target of ['session', 'sessionHeader']) {
        ctx.effect(() => ctx.contextMenus.register({
            id: 'open-in-app.openWith', target, order: 500,
            observe: () => [controller.apps, controller.operation, ctx.sessions.list, ctx.locale],
            resolve: value => resolve(value).map(action => target === 'sessionHeader' ? { ...action, separatorBefore: true } : action),
        }), `open-in-app: ${target} directory menu`);
    }
}
