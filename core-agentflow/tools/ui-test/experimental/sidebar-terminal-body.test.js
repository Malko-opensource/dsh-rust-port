// @vitest-environment jsdom
// Port check of TerminalBody and TerminalTitle (packages/client/ui-sidebar-terminal/src/client/terminal.tsx and
// TerminalTitle.tsx @ 841f76d) against app/src/sidebar-terminal: tests/terminal-body.client.spec.tsx runs unchanged with
// the two components and the locales replaced by their ports (sidebar-terminal-swap.js). The spec mocks xterm as the
// original package resolves it; the port imports the product's own @xterm/xterm and @xterm/addon-fit, which are mocked
// here to whatever the original's specifiers resolve to, so the port meets the spec's FakeTerminal and FitAddon.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/sidebar-terminal-body.test.js
// Baseline: TERMINAL_ORIGINAL=1 npx vitest run --config ... sidebar-terminal-body.test.js
import {describe,expect,test,vi} from 'vitest';
const baseline=process.env.TERMINAL_ORIGINAL==='1';
const swap=(importOriginal,factory)=>baseline?importOriginal():import('./sidebar-terminal-swap.js').then(factory);
vi.mock('@xterm/xterm',()=>import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/node_modules/@xterm/xterm'));
vi.mock('@xterm/addon-fit',()=>import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/node_modules/@xterm/addon-fit'));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/terminal.tsx',importOriginal=>swap(importOriginal,m=>m.terminalBody()));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/TerminalTitle.tsx',importOriginal=>swap(importOriginal,m=>m.terminalTitle()));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/locales.ts',importOriginal=>swap(importOriginal,m=>m.locales()));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./sidebar-terminal-swap.js').then(m=>m.testing(importOriginal)));

// The original's client test runtime (a large module graph) is loaded before any swapped module, during collection:
// loaded after them, in the middle of a spec's imports, its evaluation stalled the worker in this harness.
let runtime;
const preload=()=>runtime??=import('../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/index.ts');

test('the spec reaches the ports',async()=>{
  const body=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/terminal.tsx');
  expect(body.TerminalBody.name).toBe('TerminalBody');
  expect(String(body.TerminalBody).includes('svelteReady')).toBe(!baseline);
});
const specs=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/tests/terminal-body.client.spec.tsx');
for(const [path,load] of Object.entries(specs)) describe(path.split('/').at(-1),async()=>{await preload();await load();});
