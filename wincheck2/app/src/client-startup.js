import './ported/packages/client/web/src/base.css';
import { openModules } from './injected-modules.js';
import { Context } from './ported/vendor/cordis/src/index.js';
import { BootPage } from "./ported/packages/client/web/src/boot-page.ts";
import { bootClient } from './boot-audit.js';
import { mountClient } from './client-modules/packages/client/web/src/mount.js';
import { installWindowDragRecall } from "./ported/packages/client/web/src/window-drag/recall.ts";
export class AppWebEntry {
    container;
    seams;
    page;
    ctx;
    stopDragRecall;
    modules;
    manifest;
    /**
     * Draw the boot page; {@link run} starts the loader.
     * @param container - Application mount point.
     * @param seams - Optional module transport replacement.
     */
    constructor(container, seams) {
        this.container = container;
        this.seams = seams;
        this.page = seams?.page ?? new BootPage(container);
    }
    /**
     * Load and activate every client entry, audit activation, then hand the
     * mount point to the UI renderer. A required-entry failure remains visible
     * on the boot page; optional-entry failures are reported to the console and
     * the application mounts without them.
     * @param onFailure - Optional carrier-owned fatal presentation; keeps the boot page visible.
     * @returns Resolves after application mount or failure reporting.
     */
    run(onFailure) { return this.running ??= this.disposed ? Promise.resolve() : this.start(onFailure); }
    async start(onFailure) {
        try {
            // Boot-readiness gate: whichever bootstrap applies the injection table
            // settles this deferred once every row has taken effect — the served
            // index resolves it in the rendered tail, so the await returns on the
            // next microtask; an asynchronous bootstrap resolves it after its last
            // row, or rejects it into the failure rendering below. An absent global
            // means no bootstrap owns the document and there is nothing to wait for.
            await Promise.race([globalThis.__DSH_BOOT_READY__?.promise, new Promise(resolve => { this.stopWaiting = resolve; })]);
            if (this.disposed)
                return;
            this.pendingModules = Promise.resolve().then(() => this.seams?.createModules ? this.seams.createModules() : openModules(globalThis, this.seams));
            const modules = await this.pendingModules;
            if (this.disposed)
                return;
            this.modules = modules;
            this.manifest = modules.manifest;
            const prefetching = this.prefetchImmediateTier(modules);
            const ctx = new Context();
            this.ctx = ctx;
            this.page.setTotal(this.manifest.plugins.length);
            await this.seams?.prepareContext?.(ctx, modules);
            await prefetching;
            if (this.disposed)
                return;
            await bootClient({
                ctx,
                modules,
                manifest: this.manifest,
                // A failed entry may be optional; only the audit decides whether the boot page reports a failure.
                onEntryState: (name, state) => {
                    if (state !== 'failed')
                        this.page.setState(name, state);
                },
            });
            // The shell owns the one watcher that keeps Electron's window drag rects in
            // step with the rows that own them (electron#32341), so no chrome row has to
            // know that trap. It installs before the first mount, so the surface the
            // renderer draws is the one the first frame measures.
            if (this.disposed)
                return;
            this.stopDragRecall = installWindowDragRecall({ document: this.container.ownerDocument });
            await mountClient(ctx, this.container);
        }
        catch (reason) {
            if (this.disposed)
                return;
            console.error(reason);
            if (onFailure !== undefined)
                onFailure(reason);
            else
                this.page.fail(reason instanceof Error ? reason.message : String(reason));
        }
    }
    /** Dispose the client plugin tree and whichever page owns the mount point. */
    dispose() { this.disposed = true; this.stopWaiting?.(); return this.disposal ??= this.finishDispose(); }
    async finishDispose() {
        this.stopDragRecall?.();
        this.stopDragRecall = undefined;
        const ctx = this.ctx;
        this.ctx = undefined;
        try {
            if (ctx !== undefined)
                await ctx.fiber.dispose();
        }
        finally {
            try {
                const modules = await this.pendingModules?.catch(() => undefined);
                if (this.seams?.disposeModules)
                    await this.seams.disposeModules(modules);
                else
                    await modules?.dispose();
            }
            finally {
                this.page.dispose();
            }
        }
    }
    /** Prefetch stage-one bundles and their dynamic requests before concurrent plugin imports. */
    async prefetchImmediateTier(modules) {
        await Promise.all(this.manifest.plugins
            .filter(row => row.immediately)
            .map(row => modules.prefetch(row.id).catch((_prefetchError) => {
            // Prefetch only starts transport early; the Loader import retries and reports this bundle failure.
        })));
    }
}
