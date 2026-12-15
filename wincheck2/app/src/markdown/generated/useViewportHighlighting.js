import { element, observeOnce } from "../elements.svelte.js";
import { supportsHighlighting } from "./highlight.js";
const noop = () => { };
class HighlightViewport {
    observer;
    activators = new Map();
    observe(element, activate) {
        if (typeof IntersectionObserver === 'undefined') {
            activate();
            return noop;
        }
        this.observer ??= new IntersectionObserver((entries) => {
            for (const entry of entries) {
                if (!entry.isIntersecting)
                    continue;
                const current = this.activators.get(entry.target);
                if (current === undefined)
                    continue;
                this.activators.delete(entry.target);
                this.observer?.unobserve(entry.target);
                current();
            }
            this.releaseEmptyObserver();
        });
        this.activators.set(element, activate);
        this.observer.observe(element);
        return () => {
            this.activators.delete(element);
            this.observer?.unobserve(element);
            this.releaseEmptyObserver();
        };
    }
    releaseEmptyObserver() {
        if (this.activators.size > 0)
            return;
        this.observer?.disconnect();
        this.observer = undefined;
    }
}
const highlightViewport = new HighlightViewport();
export function viewportReader() { return observeOnce(supportsHighlighting, (el, activate) => highlightViewport.observe(el, activate)); }
