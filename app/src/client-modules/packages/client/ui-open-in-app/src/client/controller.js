import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import { OPEN_IN_APP_APPS_ROUTE, OPEN_IN_APP_OPEN_ROUTE, } from "../../../../host/open-in-app/src/shared.js";
import { APP_LABEL_KEY } from "../../../../../../ported/packages/client/ui-open-in-app/src/client/applications.ts";
export class OpenInAppController {
    fetcher;
    apps = createSnapshotStore(null);
    choice = createSnapshotStore('', {
        persist: { name: 'dsh.open-in-app.choice' },
    });
    operation = createSnapshotStore({ phase: 'idle', path: null });
    currentApp() {
        const apps = (this.apps.getSnapshot() ?? []).filter(id => APP_LABEL_KEY[id] !== undefined);
        const choice = this.choice.getSnapshot();
        return apps.includes(choice) ? choice : apps[0];
    }
    loading;
    constructor(fetcher = (input, init) => fetch(input, init)) {
        this.fetcher = fetcher;
    }
    load() {
        this.loading ??= this.run();
        return this.loading;
    }
    choose(appId) {
        if (this.operation.getSnapshot().phase !== 'busy')
            this.choice.set(appId);
    }
    async launch(appId, path) {
        if (this.operation.getSnapshot().phase === 'busy')
            return { kind: 'skipped' };
        this.operation.set({ phase: 'busy', path });
        const body = { app: appId, path };
        try {
            const response = await this.fetcher(OPEN_IN_APP_OPEN_ROUTE, {
                method: 'POST',
                headers: { 'content-type': 'application/json' },
                body: JSON.stringify(body),
            });
            if (!response.ok)
                throw new Error(`open failed: HTTP ${String(response.status)}`);
            this.operation.set({ phase: 'idle', path });
            return { kind: 'opened' };
        }
        catch (_error) {
            this.operation.set({ phase: 'error', path });
            return { kind: 'failed', failure: 'openError' };
        }
    }
    async run() {
        let apps = [];
        let payload;
        try {
            payload = await this.readAppsPayload();
        }
        catch (_appsUnavailable) {
        }
        if (Array.isArray(payload?.apps))
            apps = payload.apps.filter(id => typeof id === 'string');
        this.apps.set(apps);
    }
    async readAppsPayload() {
        const response = await this.fetcher(OPEN_IN_APP_APPS_ROUTE, { headers: { accept: 'application/json' } });
        return response.ok ? await response.json() : undefined;
    }
}
