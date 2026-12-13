// @vitest-environment jsdom
// Port check of the ui-sidebar-terminal plugin (packages/client/ui-sidebar-terminal/src/client/index.ts @ 841f76d)
// against app/src/sidebar-terminal-plugin.js: tests/apply.client.spec.ts runs unchanged with the plugin, its registered
// components and the locales replaced by their ports (sidebar-terminal-swap.js). The spec mocks terminal.tsx with a
// recorder its lazy-loading case expects the body wrapper to render; the port's lazily imported body is mocked here to a
// probe that renders that recorder (sidebar-terminal-lazy-probe.svelte).
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/sidebar-terminal-apply.test.js
// Baseline: TERMINAL_ORIGINAL=1 npx vitest run --config ... sidebar-terminal-apply.test.js
import {describe,expect,test,vi} from 'vitest';
const baseline=process.env.TERMINAL_ORIGINAL==='1';
const swap=(importOriginal,factory)=>baseline?importOriginal():import('./sidebar-terminal-swap.js').then(factory);
vi.mock('../../../app/src/sidebar-terminal/TerminalBody.svelte',()=>import('./sidebar-terminal-lazy-probe.svelte'));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/index.ts',importOriginal=>swap(importOriginal,m=>m.index()));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/index.ts',importOriginal=>swap(importOriginal,m=>m.hostIndex()));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/TerminalGuide.tsx',importOriginal=>swap(importOriginal,m=>m.terminalGuide()));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/LazyTerminalBody.tsx',importOriginal=>swap(importOriginal,m=>m.lazyTerminalBody()));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/TerminalTitle.tsx',importOriginal=>swap(importOriginal,m=>m.terminalTitle()));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/AgentTerminalOpener.tsx',importOriginal=>swap(importOriginal,m=>m.agentTerminalOpener()));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/locales.ts',importOriginal=>swap(importOriginal,m=>m.locales()));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./sidebar-terminal-swap.js').then(m=>m.testing(importOriginal)));

// The original's client test runtime (a large module graph) is loaded before any swapped module, during collection:
// loaded after them, in the middle of a spec's imports, its evaluation stalled the worker in this harness.
let runtime;
const preload=()=>runtime??=import('../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/index.ts');

test('the spec reaches the ports',async()=>{
  const index=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/index.ts');
  const plugin=await import('../../../app/src/sidebar-terminal-plugin.js');
  expect(index.inject===plugin.inject).toBe(!baseline);
});
const specs=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/tests/apply.client.spec.ts');
for(const [path,load] of Object.entries(specs)) describe(path.split('/').at(-1),async()=>{await preload();await load();});
