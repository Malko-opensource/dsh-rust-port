import { sanitizeInstallInput } from "../../../../../../ported/packages/client/ui-plugin-manager/src/client/sanitize-install-input.ts";
import { randomUUID } from "../../../../../../ported/packages/util/crypto/src/browser-base64.js";
import { normalizeRegistry, NPMMIRROR_REGISTRY, OFFICIAL_NPM_REGISTRY, REGISTRY_URL } from "../../../../boot/plugin-manager/src/registry.js";
import { createSnapshotStore } from "../../../../../../ported/packages/client/store/src/index.ts";
import { shortName } from "./presentation.js";
import { BundleDetailController } from "./detail-store.js";
export function bundleBusy(state, packageName) {
    return state.busy.includes(packageName) || state.update?.packageName === packageName
        || (state.install.subject?.name === packageName && (isInstallPending(state.install.phase) || state.install.phase === 'checking'));
}
const OFFICIAL_REGISTRY = { kind: 'offered', registry: null };
const REFRESH_SPINNER_MIN_MS = 400;
export function registryKey(registry, resolved) {
    const url = registry ?? resolved;
    if (url === null)
        return '';
    try {
        return normalizeRegistry(url);
    }
    catch {
        return url;
    }
}
export function offeredRegistries(registries) {
    const offered = [];
    const keys = [];
    for (const registry of [...registries === null ? [] : [registries.registry, ...registries.fallbackRegistries], null]) {
        const key = registryKey(registry, registries?.resolved ?? null);
        if (keys.includes(key))
            continue;
        offered.push(registry);
        keys.push(key);
    }
    return offered;
}
export function isInstallPending(phase) {
    return phase === 'starting' || phase === 'running' || phase === 'cancelling' || phase === 'applying' || phase === 'unconfirmed';
}
export function githubRecoveryRegistry(install) {
    if (install.confirmed !== undefined || install.phase !== 'failed' || install.failure?.failedAt !== 'spec-host'
        || (install.failure.kind !== 'network' && install.failure.kind !== 'timeout'))
        return undefined;
    const host = install.subject?.host?.toLowerCase().split(':')[0];
    if (host !== 'github.com' && !host?.endsWith('.github.com'))
        return undefined;
    const resolved = install.registries?.resolved ?? null;
    return offeredRegistries(install.registries).find(registry => registryKey(registry, resolved) === NPMMIRROR_REGISTRY);
}
export function asksMirror(install) {
    const choice = install.registry;
    return registryKey(choice.kind === 'custom' ? choice.url.trim() : choice.registry, install.registries?.resolved ?? null) === NPMMIRROR_REGISTRY;
}
export function updateCandidate(list) {
    if (list.status !== 'listed')
        return undefined;
    return list.versions.find(version => installable(version) && version.deprecated === undefined && !version.prerelease);
}
export function installable(version) {
    return version.bundle && version.incompatible === undefined;
}
export function pendingUpdateBuilds(update) {
    const result = update.phase === 'done' ? update.result : null;
    if (result?.step !== 'install' || !failedChange(result.result) || (result.restore !== undefined && failedChange(result.restore)))
        return [];
    return result.result.pendingBuilds ?? [];
}
export function failedChange(change) {
    return change.application === 'failed' || change.application === 'cancelled';
}
class RemoteAnswerError extends Error {
    reason;
    error;
    constructor(reason, error) {
        super(reason);
        this.reason = reason;
        this.error = error;
        this.name = 'RemoteAnswerError';
    }
}
function failureOf(error, kind, pendingBuilds, failedAt, stage, enabled) {
    return {
        reason: error?.diagnostic ?? '',
        ...error === undefined ? {} : { error },
        ...kind === undefined ? {} : { kind },
        stage,
        ...enabled === undefined ? {} : { enabled },
        ...failedAt === undefined ? {} : { failedAt },
        ...pendingBuilds === undefined || pendingBuilds.length === 0 ? {} : { pendingBuilds },
    };
}
function failedNotice(error, subject, seq) {
    const refusal = error instanceof RemoteAnswerError ? error.error : undefined;
    return { kind: 'failed', reason: reasonOf(error), ...refusal === undefined ? {} : { error: refusal }, ...subject, seq };
}
function settledRuns(runs, exitCode) {
    return runs.map(run => run.exitCode === undefined ? { ...run, exitCode } : run);
}
export function rowKey(entryId) {
    return `row:${entryId}`;
}
export function packageView(bundle, plugins) {
    const rows = bundle.rows.map((row) => {
        const live = row.entryId === undefined ? undefined : plugins.find(plugin => plugin.entryId === row.entryId);
        return {
            rowId: row.rowId,
            moduleName: row.moduleName,
            enabled: live?.enabled ?? false,
            phase: live?.fiberPhase ?? null,
            ...live?.diagnostic === undefined ? {} : { diagnostic: live.diagnostic },
            ...row.meta === undefined ? {} : { meta: row.meta },
            ...row.entryId === undefined ? {} : { entryId: row.entryId },
            ...live?.readOnlyReason === undefined ? {} : { readOnlyReason: live.readOnlyReason },
        };
    });
    return {
        name: bundle.name,
        official: bundle.official,
        availability: bundle.availability,
        ...bundle.installTarget === undefined ? {} : { installTarget: bundle.installTarget },
        installed: bundle.installed,
        ...bundle.listedByDefault === undefined ? {} : { listedByDefault: bundle.listedByDefault },
        optional: bundle.optional,
        removable: bundle.removable,
        ...bundle.update === undefined ? {} : { update: bundle.update },
        enabled: bundle.enabled,
        rows,
        ...bundle.version === undefined ? {} : { version: bundle.version },
        ...bundle.source === undefined ? {} : { source: bundle.source },
        ...bundle.description === undefined ? {} : { description: bundle.description },
        ...bundle.meta === undefined ? {} : { meta: bundle.meta },
        ...bundle.readOnlyReason === undefined ? {} : { readOnlyReason: bundle.readOnlyReason },
        ...bundle.error === undefined ? {} : { error: bundle.error },
    };
}
export function sortPackages(packages) {
    return [...packages].sort((a, b) => shortName(a.name).localeCompare(shortName(b.name)));
}
const IDLE_INSTALL = {
    open: false, spec: '', registries: null, registry: OFFICIAL_REGISTRY, registryOpen: false, registryError: false, attempts: null,
    phase: 'idle', inputError: null, subject: null, runs: [], detailsOpen: false, logPath: null,
    installed: null, installedVersion: null, restartRequired: false, failure: null, approvedBuilds: [], enabling: false,
};
function specAgain(install) {
    const { open, spec, registries, registry, mirrorRecovery, confirmed } = install;
    return {
        ...IDLE_INSTALL, open, spec, registries, registry,
        ...install.subject?.selection === undefined ? {} : { subject: install.subject },
        ...mirrorRecovery === undefined ? {} : { mirrorRecovery }, ...confirmed === undefined ? {} : { confirmed },
    };
}
function reconciled(remembered, registries) {
    if (remembered === null)
        return { kind: 'offered', registry: registries.registry };
    if (remembered.kind === 'custom' || remembered.registry === null)
        return remembered;
    const key = registryKey(remembered.registry, registries.resolved);
    const offered = offeredRegistries(registries)
        .find(registry => registryKey(registry, registries.resolved) === key);
    return offered === undefined ? { kind: 'custom', url: remembered.registry } : { kind: 'offered', registry: offered };
}
function eligibleMirror(registries) {
    if (registries.registry !== null || registries.resolved === null)
        return undefined;
    let resolved;
    try {
        resolved = normalizeRegistry(registries.resolved);
    }
    catch (_error) {
        return undefined;
    }
    if (resolved !== OFFICIAL_NPM_REGISTRY)
        return undefined;
    return registries.fallbackRegistries.find(registry => registry === NPMMIRROR_REGISTRY);
}
export class PluginManagerController {
    ctx;
    store;
    inFlight;
    versionChecks = new Map();
    rerun = false;
    generation = 0;
    disposed = false;
    hasCachedInventory = false;
    pendingConfirm;
    inspectAbort;
    request;
    noticeSeq = 0;
    analyticsAttempt;
    registryRead;
    transientRegistry = false;
    details;
    registryMemory = createSnapshotStore(null, {
        persist: { name: 'dsh.plugin-manager.install-registry' },
    });
    constructor(ctx) {
        this.ctx = ctx;
        this.details = new BundleDetailController(ctx, () => document.baseURI);
        this.store = createSnapshotStore({
            status: 'idle', refreshStatus: 'idle', refreshProgress: null, packages: [], busy: [], notice: null,
            install: IDLE_INSTALL, confirm: null, highlight: null, versions: {}, update: null,
        });
    }
    getSnapshot() {
        return this.store.getSnapshot();
    }
    observeChanges(packageName) {
        return {
            getSnapshot: () => {
                const state = this.getSnapshot();
                return bundleBusy(state, packageName) || (state.packages.find(pkg => pkg.name === packageName)?.rows.some(row => row.entryId !== undefined && state.busy.includes(rowKey(row.entryId))) ?? false);
            },
            subscribe: listener => this.store.subscribe(listener),
        };
    }
    dispose() {
        this.disposed = true;
        this.details.dispose();
        this.registryRead = undefined;
        this.request = undefined;
        this.generation += 1;
    }
    inject(configLedger, pluginTabs, resolveText) {
        const details = this.details;
        return {
            resolveText,
            hooks: {
                pluginManager: this.store, configLedger, pluginTabs, configurations: this.ctx.configForms.describe(),
                bundleDetails: details.store, locale: this.ctx.locale,
            },
            loadDetail: (name, version, language, fromNpm) => { details.load(name, version, language, fromNpm); },
            retryDetail: (name, version, language, fromNpm) => { details.retry(name, version, language, fromNpm); },
            detailImage: (name, document, destination, fromNpm) => details.image(name, document, destination, fromNpm),
            configForm: id => this.ctx.configForms.get(id),
            ensure: () => { if (this.getSnapshot().status === 'idle')
                void this.load(); },
            refresh: () => { void this.refresh(); },
            openInstall: () => {
                this.ctx.get('productAnalytics')?.track('plugin_add_button_click', {});
                this.openDialog();
            },
            installFrom: ({ spec, registry, title, version }) => {
                if (!this.openDialog())
                    return;
                this.transientRegistry = registry !== undefined;
                this.patchInstall({ spec, confirmed: { title, version }, ...registry === undefined ? {} : { registry: { kind: 'custom', url: registry } } });
                void this.runInstall();
            },
            closeInstall: () => {
                if (isInstallPending(this.getSnapshot().install.phase)) {
                    this.patchInstall({ open: false });
                    void this.cancelInstall();
                    return;
                }
                if (this.getSnapshot().install.phase === 'checking' || this.getSnapshot().install.subject?.bundled)
                    this.finishAnalytics('cancelled');
                this.abortInspect();
                this.registryRead = undefined;
                this.patch({ install: IDLE_INSTALL });
            },
            editInstallSpec: (text) => {
                const install = this.getSnapshot().install;
                if (install.phase === 'checking' || isInstallPending(install.phase))
                    return;
                this.patchInstall(install.phase === 'idle' ? { spec: text, inputError: null, subject: null }
                    : { ...specAgain(install), spec: text, subject: null });
            },
            runInstall: () => { void this.runInstall(); },
            toggleRegistryOptions: () => { this.patchInstall({ registryOpen: !this.getSnapshot().install.registryOpen }); },
            chooseRegistry: (choice) => {
                if (this.getSnapshot().install.phase !== 'idle')
                    return;
                this.transientRegistry = false;
                this.patchInstall({ registry: choice, registryError: false });
            },
            changeRegistry: () => {
                const install = this.getSnapshot().install;
                if (install.phase === 'failed')
                    this.patch({ install: { ...specAgain(install), registryOpen: true } });
            },
            useGithubMirror: () => {
                const install = this.getSnapshot().install;
                const mirror = githubRecoveryRegistry(install);
                if (mirror === undefined)
                    return;
                const recovered = { ...specAgain(install), spec: '', mirrorRecovery: true };
                if (asksMirror(install)) {
                    this.patch({ install: recovered });
                    return;
                }
                const registry = { kind: 'offered', registry: mirror };
                this.registryMemory.set(registry);
                this.patch({ install: { ...recovered, registry } });
            },
            approveBuildsAndRetry: () => { void this.approveBuildsAndRetry(); },
            cancelInstall: () => { void this.cancelInstall(); },
            reconcileInstall: () => { void this.reconcileInstall(); },
            toggleInstallDetails: () => { this.patchInstall({ detailsOpen: !this.getSnapshot().install.detailsOpen }); },
            enableInstalled: () => { void this.enableInstalled(); },
            clearHighlight: () => { if (this.getSnapshot().highlight !== null)
                this.patch({ highlight: null }); },
            setEnabled: (packageName, enabled) => {
                const pkg = this.getSnapshot().packages.find(pkg => pkg.name === packageName);
                if (enabled && pkg?.availability === 'missing' && pkg.installTarget !== undefined) {
                    this.openCatalogInstall(pkg, pkg.installTarget, true);
                    return;
                }
                void this.run(packageName, { packageName, action: enabled ? 'enable' : 'disable' }, async () => {
                    const result = await this.ctx.remote.pluginManager.setBundleEnabled(packageName, enabled);
                    this.applied(result, packageName);
                    if (result.ok && (result.value.application === 'applied' || result.value.application === 'restart-required'))
                        this.trackToggle(packageName, enabled);
                });
            },
            update: (packageName) => {
                const pkg = this.getSnapshot().packages.find(pkg => pkg.name === packageName);
                const target = pkg?.installTarget;
                if (pkg === undefined || target === undefined || pkg.availability === 'installation')
                    return;
                if (!pkg.installed) {
                    this.openCatalogInstall(pkg, target, pkg.enabled);
                    return;
                }
                void this.run(packageName, { packageName, action: 'uninstall' }, async () => {
                    const removed = await this.ctx.remote.pluginManager.removeBundle(packageName);
                    if (removed.ok && removed.value.error?.code === 'stop-profile') {
                        this.openCatalogInstall(pkg, target, pkg.enabled);
                        return;
                    }
                    this.applied(removed, packageName);
                    this.openCatalogInstall(pkg, target, pkg.enabled);
                });
            },
            uninstall: (packageName) => {
                this.pendingConfirm = () => this.run(packageName, { packageName, action: 'uninstall' }, async () => {
                    this.ctx.get('productAnalytics')?.track('confirm_uninstall_plugin', { plugin_name: packageName });
                    this.applied(await this.ctx.remote.pluginManager.removeBundle(packageName), packageName);
                });
                this.patch({ confirm: { action: 'uninstall', packageName } });
            },
            confirm: () => { void this.confirm(); },
            cancelConfirm: () => { this.pendingConfirm = undefined; this.patch({ confirm: null }); },
            setRowEnabled: (entryId, enabled) => {
                void this.run(rowKey(entryId), { packageName: entryId, action: enabled ? 'rowEnable' : 'rowDisable' }, async () => {
                    const result = await this.ctx.remote.pluginManager.setPluginEnabled(entryId, enabled);
                    this.applied(result, entryId);
                    if (result.ok && (result.value.application === 'applied' || result.value.application === 'restart-required'))
                        this.trackToggle(entryId, enabled, true);
                });
            },
            dismissNotice: () => { this.patch({ notice: null }); },
            checkVersions: (packageName) => { void this.checkVersions(packageName); },
            ensureVersions: (packageName) => {
                if (this.getSnapshot().versions[packageName] === undefined)
                    void this.checkVersions(packageName);
            },
            openUpdate: (packageName, version) => {
                const check = this.getSnapshot().versions[packageName];
                if (this.getSnapshot().update?.phase === 'running' || check?.phase !== 'done' || check.list.status !== 'listed')
                    return;
                this.openUpdateDialog(packageName, check.list.installed, version, { kind: 'registry', registry: check.list.registry });
            },
            openGitUpdate: ({ packageName, version, spec }) => {
                const { packages, update } = this.getSnapshot();
                const pkg = packages.find(item => item.name === packageName);
                if (update?.phase === 'running' || pkg?.update !== 'git' || pkg.version === undefined)
                    return;
                this.openUpdateDialog(packageName, pkg.version, version, { kind: 'git', spec });
            },
            runUpdate: () => { void this.runUpdate(); },
            approveUpdateBuildsAndRetry: () => {
                const update = this.getSnapshot().update;
                const pending = update === null ? [] : pendingUpdateBuilds(update);
                if (pending.length > 0)
                    void this.runUpdate(pending);
            },
            closeUpdate: () => { if (this.getSnapshot().update?.phase !== 'running')
                this.patch({ update: null }); },
            toggleUpdateOutput: () => {
                const update = this.getSnapshot().update;
                if (update !== null)
                    this.patch({ update: { ...update, outputOpen: !update.outputOpen } });
            },
        };
    }
    openDialog() {
        const started = this.getSnapshot().install.requestId === undefined;
        if (started) {
            this.transientRegistry = false;
            this.patch({ install: { ...IDLE_INSTALL, open: true, registry: this.registryMemory.getSnapshot() ?? OFFICIAL_REGISTRY } });
            const read = { choice: this.getSnapshot().install.registry };
            this.registryRead = read;
            read.done = this.readRegistries(read).finally(() => { delete read.done; });
        }
        else {
            this.patchInstall({ open: true });
        }
        void this.reconcileInstall();
        return started;
    }
    openUpdateDialog(packageName, from, to, source) {
        this.patch({ update: { packageName, from, to, source, phase: 'confirm', steps: [], result: null, outputOpen: false } });
    }
    updateProgress(progress) {
        const update = this.getSnapshot().update;
        if (update?.phase !== 'running' || update.requestId !== progress.requestId || update.steps.includes(progress.step))
            return;
        this.patch({ update: { ...update, steps: [...update.steps, progress.step] } });
    }
    checkVersions(packageName) {
        const inFlight = this.versionChecks.get(packageName);
        if (inFlight !== undefined)
            return inFlight;
        const { update } = this.getSnapshot();
        if (this.disposed || (update?.phase === 'running' && update.packageName === packageName))
            return Promise.resolve();
        this.patchVersions(packageName, { phase: 'checking' });
        const check = (async () => {
            const answer = await this.ctx.remote.pluginManager.listVersions(packageName, {});
            const list = answer.ok ? answer.value : { status: 'refused', problem: 'unknown', reason: answer.error.message, attempts: [] };
            this.patchVersions(packageName, { phase: 'done', list, checkedAt: Date.now() });
        })().finally(() => { this.versionChecks.delete(packageName); });
        this.versionChecks.set(packageName, check);
        return check;
    }
    async checkAllVersions(report) {
        const registry = this.getSnapshot().packages.filter(item => item.update === 'registry');
        for (const [index, pkg] of registry.entries()) {
            report(index + 1, registry.length);
            await this.checkVersions(pkg.name);
        }
    }
    async runUpdate(approvedBuilds) {
        const update = this.getSnapshot().update;
        if (this.disposed || update === null || update.phase !== (approvedBuilds === undefined ? 'confirm' : 'done'))
            return;
        const requestId = randomUUID();
        const running = { ...update, phase: 'running', steps: [], requestId, result: null, outputOpen: false };
        this.patch({ update: running });
        const { source } = update;
        const approval = approvedBuilds === undefined ? {} : { approvedBuilds: [...approvedBuilds] };
        const answer = await this.ctx.remote.pluginManager.updateBundle(update.packageName, update.to, source.kind === 'registry' ? { registry: source.registry, requestId, ...approval } : { spec: source.spec, requestId, ...approval });
        const current = this.getSnapshot().update;
        this.patch({ update: { ...current, phase: 'done', ...answer.ok ? { result: answer.value } : { lost: answer.error.message } } });
        await this.load();
        if (source.kind === 'registry')
            await this.checkVersions(update.packageName);
    }
    dropStaleVersions() {
        const { packages, versions } = this.getSnapshot();
        const current = Object.fromEntries(Object.entries(versions).filter(([name, check]) => {
            const pkg = packages.find(item => item.name === name);
            return pkg?.update === 'registry' && (check.phase === 'checking' || check.list.status !== 'listed' || check.list.installed === pkg.version);
        }));
        if (Object.keys(current).length !== Object.keys(versions).length)
            this.patch({ versions: current });
    }
    patchVersions(packageName, check) {
        this.patch({ versions: { ...this.getSnapshot().versions, [packageName]: check } });
    }
    installProgress(progress) {
        const install = this.getSnapshot().install;
        if (install.requestId !== progress.requestId || !isInstallPending(install.phase))
            return;
        const request = this.request;
        if (request === undefined)
            return;
        request.acknowledged = true;
        if (install.phase === 'applying')
            return;
        if (progress.phase === 'installing' && request.cancellation !== undefined) {
            if (request.cancellation.waitingForStart)
                void this.sendCancellation(request, request.cancellation);
            return;
        }
        const attempt = progress.attempt;
        this.patchInstall({
            phase: progress.phase === 'installing' ? 'running' : progress.phase,
            ...attempt === undefined
                ? {}
                : { attempts: { registries: [...install.attempts?.registries ?? [], attempt.registry], total: attempt.total } },
        });
    }
    currentRegistryRead(read) {
        return !this.disposed && this.registryRead === read;
    }
    async readRegistries(read) {
        const answer = await this.ctx.remote.pluginManager.registries();
        const install = this.getSnapshot().install;
        if (!this.currentRegistryRead(read) || !install.open || !answer.ok)
            return;
        const remembered = this.registryMemory.getSnapshot();
        const untouched = install.registry === read.choice && (install.phase === 'idle' || install.phase === 'checking');
        if (untouched)
            read.choice = reconciled(remembered, answer.value);
        this.patchInstall({ registries: answer.value, ...untouched ? { registry: read.choice } : {} });
        const mirror = eligibleMirror(answer.value);
        if (!untouched || remembered !== null || mirror === undefined)
            return;
        const fastest = await this.ctx.remote.pluginRegistryProbe.fastest();
        const current = this.getSnapshot().install;
        if (!this.currentRegistryRead(read) || !current.open || (current.phase !== 'idle' && current.phase !== 'checking')
            || current.registry !== read.choice || !fastest.ok || fastest.value !== mirror)
            return;
        read.choice = { kind: 'offered', registry: mirror };
        this.patchInstall({ registry: read.choice });
    }
    appendLog(chunk) {
        const install = this.getSnapshot().install;
        if (chunk.requestId !== install.requestId)
            return;
        if (install.requestId !== undefined && (install.phase === 'starting' || install.phase === 'cancelling' || install.phase === 'unconfirmed')) {
            this.installProgress({ requestId: install.requestId, phase: 'installing' });
        }
        const index = install.runs.findIndex(run => run.jobId === chunk.jobId);
        const settled = chunk.exitCode === undefined ? {} : { exitCode: chunk.exitCode };
        const settledRun = install.phase === 'failed' || install.phase === 'done';
        if (index === -1 && !isInstallPending(install.phase) && !settledRun)
            return;
        const runs = index === -1
            ? [...install.runs, {
                    jobId: chunk.jobId, command: chunk.argv.join(' '), cwd: chunk.cwd, output: chunk.text,
                    ...settledRun && chunk.exitCode === undefined ? { exitCode: null } : settled,
                }]
            : install.runs.map((run, at) => at === index ? { ...run, output: run.output + chunk.text, ...settled } : run);
        this.patchInstall({ runs });
    }
    load() {
        if (this.disposed)
            return Promise.resolve();
        void this.reconcileInstall();
        if (this.inFlight !== undefined) {
            this.rerun = true;
            return this.inFlight;
        }
        const run = Promise.resolve().then(() => this.read());
        this.inFlight = run;
        return run;
    }
    async refresh() {
        if (this.disposed || this.getSnapshot().refreshStatus === 'refreshing')
            return;
        const startedAt = Date.now();
        this.patch({
            refreshStatus: 'refreshing',
            refreshProgress: { phase: 'loading' },
            ...this.getSnapshot().notice?.kind === 'refresh-failed' ? { notice: null } : {},
        });
        try {
            await this.load();
            if (this.getSnapshot().status !== 'error')
                await this.checkAllVersions((current, total) => { this.patch({ refreshProgress: { phase: 'checking', current, total } }); });
        }
        catch (_error) {
            this.patch({ status: 'error' });
        }
        finally {
            this.patch({ refreshProgress: null });
            const remaining = REFRESH_SPINNER_MIN_MS - (Date.now() - startedAt);
            if (remaining > 0)
                await new Promise((resolve) => { setTimeout(resolve, remaining); });
            this.settleRefresh();
        }
    }
    settleRefresh() {
        if (this.disposed)
            return;
        const failed = this.getSnapshot().status === 'error';
        this.patch(failed && this.hasCachedInventory
            ? { status: 'ready', refreshStatus: 'idle', notice: { kind: 'refresh-failed', seq: ++this.noticeSeq } }
            : { refreshStatus: failed ? 'failed' : 'idle' });
    }
    async read() {
        try {
            do {
                this.rerun = false;
                const generation = ++this.generation;
                if (this.getSnapshot().status === 'idle')
                    this.patch({ status: 'loading' });
                const inventory = await this.ctx.remote.pluginInventory.list();
                if (generation !== this.generation)
                    return;
                if (!inventory.ok) {
                    this.patch({ status: 'error' });
                    continue;
                }
                if (inventory.value.managementAvailable !== true) {
                    this.hasCachedInventory = false;
                    this.patch({ status: 'unavailable', packages: [] });
                    continue;
                }
                const [bundles, plugins] = await Promise.all([
                    this.ctx.remote.pluginManager.listBundles(),
                    this.ctx.remote.pluginManager.listPlugins(),
                ]);
                if (generation !== this.generation)
                    return;
                if (!bundles.ok || !plugins.ok) {
                    this.patch({ status: 'error' });
                    continue;
                }
                this.hasCachedInventory = true;
                this.patch({
                    status: 'ready',
                    refreshStatus: this.getSnapshot().refreshStatus === 'refreshing' ? 'refreshing' : 'idle',
                    packages: sortPackages(bundles.value.map(bundle => packageView(bundle, plugins.value))),
                });
                this.dropStaleVersions();
            } while (this.shouldRerun());
        }
        finally {
            this.inFlight = undefined;
        }
    }
    shouldRerun() {
        return this.rerun;
    }
    async confirm() {
        const pending = this.pendingConfirm;
        this.pendingConfirm = undefined;
        this.patch({ confirm: null });
        if (pending !== undefined)
            await pending();
    }
    abortInspect() {
        this.inspectAbort?.abort();
        this.inspectAbort = undefined;
    }
    gone(signal) {
        return this.disposed || signal.aborted;
    }
    openCatalogInstall(pkg, target, enabled) {
        if (this.disposed)
            return;
        const { phase } = this.getSnapshot().install;
        if (phase === 'checking' || isInstallPending(phase)) {
            this.patchInstall({ open: true });
            return;
        }
        this.abortInspect();
        const registry = this.registryMemory.getSnapshot() ?? OFFICIAL_REGISTRY;
        const local = target.spec.startsWith('link:');
        const subject = {
            status: 'accepted', kind: local ? 'path' : 'registry', name: pkg.name, version: target.version, bundle: true,
            spec: target.spec, registry: registry.kind === 'custom' ? registry.url : registry.registry,
            selection: enabled, ...local ? {} : { saveExact: true },
        };
        this.patch({ install: { ...IDLE_INSTALL, open: true, spec: subject.spec, registry, subject } });
        const read = { choice: registry };
        this.registryRead = read;
        read.done = this.readRegistries(read).finally(() => { delete read.done; });
        void this.runInstall();
    }
    async runInstall() {
        const state = this.getSnapshot();
        const install = state.install;
        const spec = install.spec.trim();
        if (install.phase === 'checking' || isInstallPending(install.phase) || spec === '')
            return;
        const listed = state.packages.find(pkg => pkg.name === spec);
        let catalogSubject = install.subject?.selection === undefined || install.subject.spec !== spec ? undefined : install.subject;
        if (listed?.availability === 'missing' && listed.installTarget !== undefined
            && listed.error === undefined && catalogSubject === undefined) {
            const target = listed.installTarget;
            const local = target.spec.startsWith('link:');
            catalogSubject = {
                status: 'accepted', kind: local ? 'path' : 'registry', name: listed.name, version: target.version, bundle: true,
                spec: target.spec, registry: null, ...local ? {} : { saveExact: true },
            };
        }
        if (this.ctx.get('productAnalytics')?.enabled) {
            this.analyticsAttempt = { input: sanitizeInstallInput(spec), started: Date.now() };
            this.ctx.get('productAnalytics')?.track('plugin_install_click', { input_value: sanitizeInstallInput(spec) });
        }
        if (listed?.availability === 'installation' && listed.optional && listed.listedByDefault === false
            && !listed.enabled && listed.error === undefined && listed.readOnlyReason === undefined) {
            this.abortInspect();
            this.patch({ install: {
                    ...IDLE_INSTALL, open: true, spec, registries: install.registries, registry: install.registry,
                    phase: 'done', installed: listed.name, installedVersion: listed.version ?? null,
                    subject: { status: 'accepted', kind: 'registry', bundle: true, name: listed.name, spec, registry: null, bundled: true,
                        ...listed.version === undefined ? {} : { version: listed.version },
                        ...listed.description === undefined ? {} : { description: listed.description } },
                } });
            return;
        }
        if (listed !== undefined && listed.availability !== 'missing' && catalogSubject === undefined) {
            this.finishAnalytics('failed', 'already-installed');
            this.patchInstall({ phase: 'idle', inputError: { problem: listed.availability === 'installation' ? 'shipped' : 'already-installed', reason: spec } });
            return;
        }
        const choice = install.registry;
        const typed = choice.kind === 'custom' ? choice.url.trim() : undefined;
        if (typed !== undefined && !REGISTRY_URL.test(typed)) {
            this.finishAnalytics('failed', 'invalid-registry');
            this.patchInstall({ phase: 'idle', registryError: true, registryOpen: true });
            return;
        }
        this.abortInspect();
        const controller = new AbortController();
        this.inspectAbort = controller;
        this.patchInstall({
            phase: 'checking', inputError: null, subject: catalogSubject ?? null, runs: [], detailsOpen: false, attempts: null, registryOpen: false,
            installed: null, installedVersion: null, restartRequired: false, failure: null, approvedBuilds: [], logPath: null,
        });
        const read = this.registryRead;
        if (read !== undefined && choice === read.choice && read.done !== undefined) {
            await read.done;
            if (this.gone(controller.signal) || this.registryRead !== read)
                return;
        }
        const currentChoice = this.getSnapshot().install.registry;
        const selected = currentChoice.kind === 'custom' ? { ...currentChoice, url: currentChoice.url.trim() } : currentChoice;
        const registry = selected.kind === 'custom' ? selected.url : selected.registry;
        if (!this.transientRegistry)
            this.registryMemory.set(selected);
        if (catalogSubject !== undefined) {
            this.inspectAbort = undefined;
            await this.startInstall({ ...catalogSubject, registry });
            return;
        }
        const inspected = await this.ctx.remote.pluginManager.inspect(spec, { registry }, controller.signal);
        if (this.gone(controller.signal))
            return;
        this.inspectAbort = undefined;
        if (!inspected.ok) {
            this.finishAnalytics('failed', inspected.error.code);
            this.patchInstall({ phase: 'idle', inputError: { problem: 'unknown', reason: inspected.error.message } });
            return;
        }
        if (inspected.value.status === 'refused') {
            const { problem, reason, registries } = inspected.value;
            this.finishAnalytics('failed', problem);
            this.patchInstall({ phase: 'idle', inputError: { problem, reason, ...registries === undefined ? {} : { registries } } });
            return;
        }
        await this.startInstall({ spec, ...inspected.value });
    }
    async startInstall(subject, approvedBuilds) {
        const { spec, registry } = subject;
        const requestId = randomUUID();
        const request = { requestId, acknowledged: false, replyLost: false, recovering: false };
        this.request = request;
        this.patchInstall({
            phase: 'starting', requestId, subject, runs: [], attempts: null, failure: null, installed: null, installedVersion: null,
            approvedBuilds: [], logPath: null,
        });
        const result = await this.ctx.remote.pluginManager.installBundle(spec, {
            enabled: subject.selection ?? false, requestId, registry,
            ...subject.saveExact === undefined ? {} : { saveExact: subject.saveExact },
            ...approvedBuilds === undefined ? {} : { approvedBuilds: [...approvedBuilds] },
        });
        if (this.disposed || this.request !== request)
            return;
        if (!result.ok) {
            request.replyLost = true;
            this.installUncertain('result', result.error.message);
            void this.reconcileInstall();
            return;
        }
        this.settleInstall(result.value);
    }
    async reconcileInstall() {
        const request = this.request;
        if (request === undefined || !request.replyLost || request.recovering)
            return;
        request.recovering = true;
        const result = await this.ctx.remote.pluginManager.waitForInstall(request.requestId);
        if (this.disposed || this.request !== request)
            return;
        request.recovering = false;
        if (!result.ok) {
            this.installUncertain('result', result.error.message);
            return;
        }
        if (result.value !== null) {
            this.settleInstall(result.value);
            return;
        }
        this.request = undefined;
        this.finishAnalytics('unknown');
        this.patchInstall({ phase: 'unknown', failure: null, runs: settledRuns(this.getSnapshot().install.runs, null) });
        this.notifyHiddenInstall('unknown');
        void this.load();
    }
    settleInstall(result) {
        this.finishAnalytics(result.application === 'failed' ? 'failed' : result.application === 'cancelled' ? 'cancelled' : 'success', result.application === 'failed' ? result.error?.code : undefined, result.bundle);
        const { runs, attempts } = this.getSnapshot().install;
        this.request = undefined;
        const asked = result.registries === undefined
            ? {}
            : { attempts: { registries: result.registries, total: Math.max(attempts?.total ?? 0, result.registries.length) } };
        if (result.application === 'cancelled') {
            this.offerSpecAgain({ kind: 'cancelled', seq: ++this.noticeSeq });
        }
        else if (result.application === 'failed') {
            const packages = result.packageResult;
            this.patchInstall({
                phase: 'failed', runs: settledRuns(runs, packages?.exitCode ?? null),
                failure: failureOf(result.error, packages?.kind, result.pendingBuilds, result.failedAt, result.stage, result.enabled),
                logPath: result.packageResult?.logPath ?? null,
                ...asked,
            });
        }
        else {
            this.patchInstall({
                phase: 'done', runs: settledRuns(runs, 0), failure: null,
                installed: result.bundle ?? null,
                installedVersion: result.version ?? null,
                restartRequired: result.application === 'restart-required',
                ...result.restartReason === undefined ? {} : { restartReason: result.restartReason },
                logPath: result.packageResult?.logPath ?? null,
                approvedBuilds: result.approvedBuilds ?? [],
                ...asked,
            });
        }
        const completed = this.getSnapshot().install;
        if (completed.phase === 'done' && completed.subject?.selection !== undefined && result.bundle !== undefined) {
            this.applied({ ok: true, value: result }, result.bundle);
            this.patch({ highlight: result.bundle });
            if (completed.subject.selection)
                this.trackToggle(result.bundle, true);
        }
        const phase = this.getSnapshot().install.phase;
        if (phase === 'done' || phase === 'failed')
            this.notifyHiddenInstall(phase);
        void this.load();
    }
    installUncertain(uncertainty, reason) {
        this.patchInstall({
            phase: this.getSnapshot().install.phase === 'applying' ? 'applying' : 'unconfirmed',
            failure: { reason, uncertainty },
        });
        this.notifyHiddenInstall('unconfirmed');
    }
    async approveBuildsAndRetry() {
        const install = this.getSnapshot().install;
        const pending = install.failure?.pendingBuilds;
        if (install.phase !== 'failed' || install.subject === null || pending === undefined || pending.length === 0)
            return;
        if (this.ctx.get('productAnalytics')?.enabled)
            this.analyticsAttempt = { input: sanitizeInstallInput(install.subject.spec), started: Date.now() };
        await this.startInstall(install.subject, pending);
    }
    async cancelInstall() {
        const install = this.getSnapshot().install;
        if (install.phase === 'checking' || install.phase === 'failed' || install.phase === 'unknown') {
            if (install.phase === 'checking')
                this.finishAnalytics('cancelled');
            this.abortInspect();
            this.offerSpecAgain();
            return;
        }
        const request = this.request;
        if ((install.phase !== 'starting' && install.phase !== 'running' && install.phase !== 'unconfirmed') || request === undefined)
            return;
        if (request.cancellation !== undefined && !request.cancellation.waitingForStart)
            return;
        const cancellation = { waitingForStart: false };
        request.cancellation = cancellation;
        await this.sendCancellation(request, cancellation);
    }
    async sendCancellation(request, cancellation) {
        const acknowledged = request.acknowledged;
        cancellation.waitingForStart = false;
        this.patchInstall({ phase: 'cancelling', failure: null });
        const result = await this.ctx.remote.pluginManager.cancelInstall(request.requestId);
        if (this.disposed || this.request !== request || request.cancellation !== cancellation)
            return;
        if (!result.ok) {
            cancellation.waitingForStart = !request.acknowledged;
            if (request.acknowledged)
                request.cancellation = undefined;
            this.installUncertain(request.replyLost ? 'result' : 'cancellation', result.error.message);
            return;
        }
        if (result.value.status === 'cancelled') {
            this.finishAnalytics('cancelled');
            this.offerSpecAgain({ kind: 'cancelled', seq: ++this.noticeSeq });
            void this.load();
        }
        else if (result.value.status === 'too-late') {
            request.acknowledged = true;
            request.cancellation = undefined;
            this.patchInstall({ phase: 'applying' });
            this.notifyHiddenInstall('applying');
            void this.reconcileInstall();
        }
        else if (request.replyLost) {
            request.cancellation = undefined;
            this.installUncertain('result', '');
            void this.reconcileInstall();
        }
        else if (!acknowledged && this.getSnapshot().install.phase !== 'applying') {
            if (request.acknowledged) {
                await this.sendCancellation(request, cancellation);
            }
            else {
                cancellation.waitingForStart = true;
                this.installUncertain('acceptance', '');
            }
        }
        else {
            request.cancellation = undefined;
            this.installUncertain('cancellation', '');
        }
    }
    notifyHiddenInstall(outcome) {
        if (!this.getSnapshot().install.open)
            this.patch({ notice: { kind: 'install', outcome, seq: ++this.noticeSeq } });
    }
    offerSpecAgain(notice = null) {
        this.request = undefined;
        this.patch({ install: specAgain(this.getSnapshot().install), ...notice === null ? {} : { notice } });
    }
    async enableInstalled() {
        const install = this.getSnapshot().install;
        if (install.phase !== 'done' || install.enabling)
            return;
        const name = install.installed;
        this.patchInstall({ enabling: true });
        if (name !== null) {
            const result = await this.ctx.remote.pluginManager.setBundleEnabled(name, true);
            if (this.disposed)
                return;
            this.finishAnalytics(result.ok && result.value.application !== 'failed' ? 'success' : 'failed', result.ok ? result.value.error?.code : result.error.code, name);
            try {
                this.applied(result, name);
                if (result.ok && (result.value.application === 'applied' || result.value.application === 'restart-required'))
                    this.trackToggle(name, true);
            }
            catch (error) {
                this.patch({ notice: failedNotice(error, { packageName: name, action: 'enable' }, ++this.noticeSeq) });
            }
        }
        this.patch({ install: IDLE_INSTALL, highlight: name });
        await this.load();
    }
    async run(key, subject, action) {
        if (this.disposed || this.getSnapshot().busy.includes(key))
            return;
        this.patch({ busy: [...this.getSnapshot().busy, key], notice: null });
        try {
            await action();
        }
        catch (error) {
            this.patch({ notice: failedNotice(error, subject, ++this.noticeSeq) });
        }
        try {
            await this.load();
        }
        finally {
            this.patch({ busy: this.getSnapshot().busy.filter(entry => entry !== key) });
        }
    }
    applied(answer, packageName) {
        if (!answer.ok)
            throw new RemoteAnswerError(answer.error.message);
        const result = answer.value;
        switch (result.application) {
            case 'failed':
                throw new RemoteAnswerError(result.error?.diagnostic ?? '', result.error);
            case 'cancelled':
                this.patch({ notice: { kind: 'cancelled', seq: ++this.noticeSeq } });
                return;
            case 'restart-required':
                this.patch({ notice: { kind: 'restart', packageName, reason: result.restartReason, seq: ++this.noticeSeq } });
                return;
            case 'overridden':
                this.patch({ notice: { kind: 'overridden', packageName, seq: ++this.noticeSeq } });
                return;
            case 'applied':
                return;
        }
    }
    trackToggle(name, enabled, row = false) {
        const bundle = this.getSnapshot().packages.find(pkg => row ? pkg.rows.some(item => item.entryId === name) : pkg.name === name);
        const pluginName = row ? bundle?.rows.find(item => item.entryId === name)?.moduleName : name;
        if (bundle === undefined || pluginName === undefined)
            return;
        this.ctx.get('productAnalytics')?.track('plugin_toggle', {
            plugin_name: pluginName, plugin_type: row ? 'plugin' : 'bundle', is_enabled: enabled, is_builtin: bundle.availability === 'installation',
        });
    }
    finishAnalytics(status, reason, name) {
        const attempt = this.analyticsAttempt;
        this.analyticsAttempt = undefined;
        if (attempt === undefined || this.disposed)
            return;
        const errorReason = status === 'cancelled' ? 'user_cancelled' : status === 'unknown' ? 'unknown_result' : reason;
        this.ctx.get('productAnalytics')?.track('install_plugin_result', {
            input_value: attempt.input, is_success: status === 'success',
            duration: Math.max(0, Date.now() - attempt.started),
            ...errorReason === undefined ? {} : { error_reason: errorReason }, ...name === undefined ? {} : { plugin_name: name },
        });
    }
    patch(next) {
        if (this.disposed)
            return;
        this.store.set({ ...this.getSnapshot(), ...next });
    }
    patchInstall(next) {
        this.patch({ install: { ...this.getSnapshot().install, ...next } });
    }
}
function reasonOf(error) {
    return error instanceof Error ? error.message : String(error);
}
