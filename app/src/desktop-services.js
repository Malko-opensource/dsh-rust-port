import {SlotRegistry} from './client-modules/packages/client/ui-renderer/src/client/registry.js';
import {bootClient} from './boot-audit.js';
import {createSnapshotStore} from './ported/packages/client/store/src/client/index.ts';
import {installDesktopWorkspaces} from './workspace-list.js';
import {installSidebar} from './sidebar-session-host.js';
import {Context} from './ported/vendor/cordis/src/index.js';
import {installProductLocale} from './product-locale.js';
import * as workspaceWords from './ported/packages/client/ui-workspace/src/client/locales.ts';
import {createQuotaNotice, registerQuotaNotice} from './transcript-feedback/quota-notice.js';

// Install only shell-owned capabilities. Manifest entries and their lifetimes belong to Cordis Loader.
export function connectDesktopServices(ctx, slots, keyboard, bootstrap, registerWorkspace, localeHost) {
  if (slots) ctx.provide('slots',slots);
  else if (!registerWorkspace) new SlotRegistry(ctx);
  const locale = installProductLocale(ctx, bootstrap, localeHost);
  ctx.effect(() => locale.register('workspace',workspaceWords),'workspace: dictionaries');
  if (keyboard?.connect) ctx.inject(['shortcuts'], scope => {
    scope.effect(() => keyboard.connect(scope.shortcuts),'shortcuts: main document');
  });
  const sidebar = createSnapshotStore(undefined);
  if (!slots) {
    installDesktopWorkspaces(ctx);
    const quotaNotice = createQuotaNotice();
    ctx.provide('chatQuotaNotice', quotaNotice);
    ctx.inject(['slots','locale','workspaces'], scope => {
      scope.slots.installLocale(locale);
      registerWorkspace?.(scope,sidebar);
      registerQuotaNotice(scope, quotaNotice);
    });
    ctx.inject(['slots','locale','resources','shortcuts'], scope => {
      const service = installSidebar(scope);
      scope.effect(() => {
        sidebar.set(service);
        return () => { if (sidebar.getSnapshot() === service) sidebar.set(undefined); };
      }, 'workspace: sidebar');
    });
  }
  return sidebar;
}

export function installDesktopServices(slots, keyboard, bootstrap, {modules}, {registerWorkspace, onState} = {}) {
  const ctx = new Context();
  try {
    const sidebar = connectDesktopServices(ctx, slots, keyboard, bootstrap, registerWorkspace);
    let started;
    return {
      ctx, get sidebar() { return sidebar.getSnapshot(); },
      ready() { return started ??= bootClient({ctx,modules,manifest:modules.manifest,onEntryState:onState}); },
      dispose: () => ctx.fiber.dispose(),
    };
  } catch (error) {
    void ctx.fiber.dispose();
    throw error;
  }
}
