import {mountApp, createDocumentPortal, bindRendererDisposal} from './renderer-host.js';
import {bindDocumentViewport} from './renderer-viewport.js';
import {buildRenderApp} from './slot-assembly.js';
import {DocumentStyles} from './client-modules/packages/client/ui-renderer/src/client/styles/document-styles.js';
import {RootErrorCapture} from './client-modules/packages/client/ui-renderer/src/client/root-errors.js';
export class UiRenderer {
    ctx;
    styleModules;
    current;
    disposed = false;
    constructor(ctx, styleModules = ctx.modules) {
        this.ctx = ctx;
        this.styleModules = styleModules;
    }
    mount(container, app = undefined) {
        if (this.disposed)
            throw new Error('renderer: cannot mount a disposed renderer');
        if (this.current !== undefined)
            throw new Error('renderer: application is already mounted');
        const page = container.ownerDocument;
        const mounted = { styles: new DocumentStyles(page.head, this.styleModules), errors: new RootErrorCapture() };
        this.current = mounted;
        try {
            mounted.styles.mount();
            const Portal = createDocumentPortal(page);
            mounted.releaseDocumentProps = this.ctx.slots.provideRoot({
                props: { useDocumentPortal: () => Portal, useDocumentViewport: bindDocumentViewport(page) },
            });
            const root = mountApp(container, app ?? buildRenderApp({ ctx: this.ctx }), mounted.errors);
            if (this.current !== mounted) {
                mounted.errors.run(() => { root.unmount(); });
                throw new Error('renderer: disposed during application mount');
            }
            mounted.root = root;
        }
        catch (error) {
            try {
                this.unmount(mounted);
            }
            catch (cleanupError) {
                throw new AggregateError([error, cleanupError], 'renderer: mount and cleanup failed', { cause: error });
            }
            throw error;
        }
        return () => { this.unmount(mounted); };
    }
    dispose() {
        if (this.disposed)
            return;
        this.disposed = true;
        if (this.current !== undefined)
            this.unmount(this.current);
    }
    unmount(mounted) {
        if (this.current !== mounted || mounted.releasing)
            return;
        mounted.releasing = true;
        const failures = [];
        try {
            const root = mounted.root;
            if (root !== undefined)
                mounted.errors.run(() => { root.unmount(); });
        }
        catch (error) {
            failures.push(error);
        }
        try {
            try {
                mounted.releaseDocumentProps?.();
            }
            finally {
                mounted.styles.dispose();
            }
        }
        catch (error) {
            failures.push(error);
        }
        finally {
            this.current = undefined;
        }
        if (failures.length > 0)
            throw new AggregateError(failures, 'renderer: unmount cleanup failed');
    }
}
export function installRenderer(ctx, renderSlots, styleModules = ctx.modules) {
    ctx.slots.install(renderSlots);
    const renderer = new UiRenderer(ctx, styleModules);
    const dispose = bindRendererDisposal(ctx, renderer);
    ctx.effect(function* () {
        yield ctx.effect(() => dispose, 'ui-renderer: application lifetime');
        yield ctx.reflect.provide('uiRenderer', renderer);
    }, 'ui-renderer: service lifetime');
}
