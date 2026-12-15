// @vitest-environment jsdom
// Port check of ui-sidebar-terminal (packages/client/ui-sidebar-terminal @ 841f76d) against app/src/sidebar-terminal:
// the guide, cleanup, recovery, theme and cursor specs run unchanged with every module they reach replaced by its port
// (sidebar-terminal-swap.js); each spec file in its own describe. terminal-body and apply mock modules of their own
// (xterm, terminal.tsx) and run in sidebar-terminal-body.test.js and sidebar-terminal-apply.test.js. bundle-split checks
// the original's built lib/ chunks and has no port counterpart here (sidebar-terminal-parity.test.js checks that the
// plugin module reaches xterm only through the lazily imported body).
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/sidebar-terminal-specs.test.js
// Baseline: TERMINAL_ORIGINAL=1 npx vitest run --config ... sidebar-terminal-specs.test.js
import {describe,expect,test,vi} from 'vitest';
const baseline=process.env.TERMINAL_ORIGINAL==='1';
const swap=(importOriginal,factory)=>baseline?importOriginal():import('./sidebar-terminal-swap.js').then(factory);
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/TerminalGuide.tsx',importOriginal=>swap(importOriginal,m=>m.terminalGuide()));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/TerminalCleanup.tsx',importOriginal=>swap(importOriginal,m=>m.terminalCleanup()));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/TerminalRecovery.tsx',importOriginal=>swap(importOriginal,m=>m.terminalRecovery()));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/terminal-theme.ts',importOriginal=>swap(importOriginal,m=>m.terminalTheme()));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/terminal-cursor.ts',importOriginal=>swap(importOriginal,m=>m.terminalCursor()));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/locales.ts',importOriginal=>swap(importOriginal,m=>m.locales()));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./sidebar-terminal-swap.js').then(m=>m.testing(importOriginal)));

// The original's client test runtime (a large module graph) is loaded before any swapped module, during collection:
// loaded after them, in the middle of a spec's imports, its evaluation stalled the worker in this harness.
let runtime;
const preload=()=>runtime??=import('../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/index.ts');

test('the specs reach the ports',async()=>{
  const guide=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/TerminalGuide.tsx');
  const theme=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/src/client/terminal-theme.ts');
  const portTheme=await import('../../../app/src/client-modules/packages/client/ui-sidebar-terminal/src/client/terminal-theme.js');
  expect(guide.TerminalGuide.name).toBe('TerminalGuide');
  expect(theme.TerminalTheme===portTheme.TerminalTheme).toBe(!baseline);
});
const specs=import.meta.glob(['../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/tests/terminal-guide.client.spec.tsx','../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/tests/cleanup.client.spec.tsx','../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/tests/recovery.client.spec.tsx','../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/tests/terminal-theme.client.spec.ts','../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-sidebar-terminal/tests/terminal-cursor.client.spec.ts']);
// TERMINAL_SPEC=<file name part> runs only the matching spec files.
for(const [path,load] of Object.entries(specs)) if(path.includes(process.env.TERMINAL_SPEC ?? '')) describe(path.split('/').at(-1),async()=>{await preload();await load();});
