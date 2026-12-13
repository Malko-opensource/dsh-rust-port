import { invoke, isTauri } from '@tauri-apps/api/core';
import { RemoteSnapshotStream, RemoteStreamCarrierError } from '../gateway/client/index.js';
import { openPackaged } from '../host-stream-iterator.js';
import { createSnapshotStore } from '../ported/packages/client/store/src/index.ts';

export function hasNativeAccountTransport() {
  return isTauri() && globalThis.dshDesktopBoot !== undefined
    && document.documentElement.dataset.platform === 'win32';
}

export function observeNativeAccount(ctx) {
  const account = createSnapshotStore({ view: undefined, failed: false });
  ctx.effect(() => {
    const source = ctx.remote.$stream({
      name: 'Native account state',
      open: signal => openPackaged(invoke, 'account/watch', { args: {} }, signal),
      ended: () => new RemoteStreamCarrierError('Native account stream ended'),
    });
    const accept = ({ type, state }) => {
      if ((type !== 'snapshot' && type !== 'credentials-changed')
        || (state?.status !== 'signed-out' && state?.status !== 'credential-stored')) {
        throw new Error('Invalid public native account state');
      }
      account.set({ view: { status: state.status }, failed: false });
    };
    const stream = new RemoteSnapshotStream(source, {
      name: 'Native account state',
      isSnapshot: frame => frame?.type === 'snapshot',
      replace: accept,
      update: accept,
      failed: () => account.set({ view: undefined, failed: true }),
    });
    stream.start();
    return () => stream.dispose();
  }, 'account: public native state');
  return account;
}
