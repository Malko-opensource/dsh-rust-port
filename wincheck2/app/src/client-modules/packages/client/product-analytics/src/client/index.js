import { Service } from "../../../../../../ported/vendor/cordis/src/index.js";
class DesktopAnalytics extends Service {
    collecting = false;
    submit;
    constructor(ctx) {
        super(ctx, 'productAnalytics');
        this.submit = async (event) => {
            try {
                await ctx.remote.productAnalytics.report(event);
            }
            catch (_error) {
            }
        };
        if (!('dshDesktop' in globalThis))
            return;
        const stream = ctx.remote.$stream({
            name: 'product analytics policy', open: signal => ctx.remote.productAnalytics.watchPolicy(signal),
            ended: () => new Error('product analytics policy stream ended'),
            carrierFailed: () => { this.collecting = false; },
        });
        ctx.effect(() => () => { this.collecting = false; return stream.dispose(); });
        void (async () => {
            for await (const frame of stream) {
                this.collecting = frame.value;
                frame.accept();
            }
        })().catch(() => { this.collecting = false; });
    }
    get enabled() {
        return this.collecting;
    }
    track(name, attributes, timestamp = Date.now()) {
        if (!this.enabled)
            return;
        const event = { eventName: name, attributes, timestamp };
        void this.submit(event);
    }
}
export const inject = ['remote', 'remote.productAnalytics'];
export function apply(ctx) { ctx.plugin(DesktopAnalytics); }
