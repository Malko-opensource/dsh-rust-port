import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
function associationKey(path) {
    const name = path.slice(Math.max(path.lastIndexOf('/'), path.lastIndexOf('\\')) + 1);
    const dot = name.lastIndexOf('.');
    return dot > 0 && dot < name.length - 1 ? `extension:${name.slice(dot)}` : `path:${path}`;
}
const APPLICATION_FIELDS = Object.keys({
    id: true, name: true, default: true, icon: true,
});
function sameApplications(left, right) {
    return left.length === right.length && left.every((app, index) => {
        const other = right[index];
        return other !== undefined && APPLICATION_FIELDS.every(field => app[field] === other[field]);
    });
}
export class OpenInAppPathController {
    remote;
    desktop = createSnapshotStore(null);
    answers = createSnapshotStore(new Map());
    associations = this.answers;
    loading;
    lifetime = new AbortController();
    refresh;
    answeredBy = new Map();
    icons = new Map();
    queries = 0;
    constructor(remote) {
        this.remote = remote;
    }
    load() {
        this.loading ??= this.run();
        return this.loading;
    }
    async openPath(path, action, application) {
        const request = action === 'reveal' ? { path, action } : { path, ...(application === undefined ? {} : { application }) };
        let ok = false;
        try {
            ok = (await this.remote.session.openWorkspacePath(request)).ok;
        }
        catch (_hostUnreachable) {
        }
        if (ok)
            return { kind: action === 'reveal' ? 'revealed' : 'opened' };
        const failure = action === 'open' ? 'openError' : 'revealError';
        return { kind: 'failed', failure };
    }
    async applications(path, signal) {
        const order = ++this.queries;
        let result;
        try {
            result = await this.remote.session.workspacePathApplications({ path }, signal);
        }
        catch (_error) {
            return null;
        }
        if (!result.ok)
            return null;
        this.record(associationKey(path), order, result.value);
        return result.value;
    }
    cachedApplications(path) {
        return this.answers.getSnapshot().get(associationKey(path));
    }
    refreshApplications(path) {
        if (this.lifetime.signal.aborted)
            return Promise.resolve();
        this.refresh?.abort();
        const refresh = new AbortController();
        this.refresh = refresh;
        return this.applications(path, AbortSignal.any([this.lifetime.signal, refresh.signal])).then(() => { });
    }
    dispose() {
        this.lifetime.abort();
    }
    record(key, order, applications) {
        if ((this.answeredBy.get(key) ?? 0) > order)
            return;
        this.answeredBy.set(key, order);
        const answers = this.answers.getSnapshot();
        const previous = answers.get(key);
        if (previous !== undefined && sameApplications(previous, applications))
            return;
        const next = new Map(answers);
        next.set(key, applications.map((app) => {
            if (app.icon === null)
                return app;
            const icon = this.icons.get(app.id);
            if (icon === app.icon)
                return { ...app, icon };
            this.icons.set(app.id, app.icon);
            return app;
        }));
        this.answers.set(next);
    }
    async run() {
        let result;
        try {
            result = await this.remote.session.canOpenWorkspacePath();
        }
        catch (_hostUnreachable) {
        }
        this.desktop.set(result?.ok === true && result.value);
    }
}
