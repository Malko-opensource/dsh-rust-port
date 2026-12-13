// The original runs its DOM specs with scripts/test-dom-environment.ts. Its hooks register with the original checkout's
// own copy of vitest, which this runner does not run, so importing that file installs nothing here. This module
// installs the same initial-size ResizeObserver with this runner's hooks; tooltips and popovers need its first report to
// place and show their bubbles. It is installed over parity.js's inert observer, which never reports.
import { afterAll, beforeEach } from 'vitest';

/** ResizeObserver reporting each target's jsdom offset size once, when it starts observing it (as the original's). */
class TestResizeObserver {
  constructor(callback) { this.callback = callback; this.targets = new Set(); }
  observe(target) {
    if (this.targets.has(target)) return;
    this.targets.add(target);
    const width = target instanceof HTMLElement ? target.offsetWidth : 0;
    const height = target instanceof HTMLElement ? target.offsetHeight : 0;
    const size = [{ inlineSize: width, blockSize: height }];
    this.callback([{ target, contentRect: new DOMRectReadOnly(0, 0, width, height), borderBoxSize: size, contentBoxSize: size, devicePixelContentBoxSize: size }], this);
  }
  unobserve(target) { this.targets.delete(target); }
  disconnect() { this.targets.clear(); }
}

/** Install the original's DOM test environment for every test of the calling test file. */
export function useOriginalDomEnvironment() {
  const previous = Object.getOwnPropertyDescriptor(globalThis, 'ResizeObserver');
  beforeEach(() => { Object.defineProperty(globalThis, 'ResizeObserver', { configurable: true, writable: true, value: TestResizeObserver }); });
  afterAll(() => {
    if (previous === undefined) Reflect.deleteProperty(globalThis, 'ResizeObserver');
    else Object.defineProperty(globalThis, 'ResizeObserver', previous);
  });
}
