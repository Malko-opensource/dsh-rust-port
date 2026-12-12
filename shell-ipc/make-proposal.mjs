import {readFileSync, writeFileSync} from 'node:fs';
import {realpathSync as factoryRealpath} from 'node:fs';
import {fileURLToPath as factoryFilePath} from 'node:url';
const FACTORY=factoryRealpath(factoryFilePath(import.meta.url).replace(/\/[^/]*$/,'')+'/../..');  // parent folder of dsh-rust-port and dsh-rust-port-checks
const map = JSON.parse(readFileSync(FACTORY+'/dsh-rust-port/tools/adapter-map.json', 'utf8'));
const out = FACTORY+'/dsh-rust-port-checks/integrator/proposals/shell-adapter-map.json';
const REMAINING = 'Remaining shell IPC (desktop/ipc-contract.json): 9 missing channels (windows-menu, shared-texture x3, dsh-platform x5) and 7 partial (file-save, clipboard-image-read, shortcuts-input, welcome start/cancel/copy-link/take-notice).';
const DIFFERENCES = 'Accepted differences from Electron: the shell trusts a page-readable per-document id re-read from the live top document instead of the sending frame; navigation does not dismiss an open save-as picker (its late result is ignored); navigation can land between the last liveness check and the final rename or settings write.';
const UNCOMPILED = 'Windows-only paths (handle rename/delete, share mode, DWM caption, NavigationStarting cancellation) are source-reviewed but not compiled.';
const fresh = [
  {path: 'apps/desktop/src/file-actions.ts', track: 'shell', coverage: 'partial',
    targets: ['desktop/src/file_actions.rs', 'desktop/src/document_owner.rs', 'desktop/src/document_identity.js',
      'app/src/desktop-file-actions.js', 'app/src/browser-host.js', 'desktop/src/main.rs', 'desktop/src/shell_window.rs',
      'desktop/build.rs', 'desktop/tauri.conf.json'],
    scope: `fileSave and clipboardImageRead for the invoking primary document: original request validation and errors, Downloads "name (n)" reservation through an exclusive handle, save-as written beside the chosen path and moved only after a checked flush and sync, verified exclusive staging on Unix and handle rename/delete on Windows, blob:/data: bytes streamed from the page in bounded chunks (random transfer ids, 4 per document, 8 GiB cap), http(s) fetched natively with validated redirects and timeouts, clipboard images refused for loopback/private/link-local destinations including resolved and redirected addresses, and cancellation with partial-file cleanup on navigation or close. Remaining: the ui-file-actions client plugin is not ported, so no product UI calls these yet; http(s) saves do not carry Chromium session cookies. ${UNCOMPILED} ${DIFFERENCES}`},
  {path: 'apps/desktop/src/preload-windows.ts', track: 'shell', coverage: 'partial',
    targets: ['desktop/src/windows_caption.js', 'desktop/src/shell_caption.rs', 'desktop/src/shell_caption_windows.rs',
      'desktop/src/shell_window.rs', 'desktop/src/main.rs', 'desktop/build.rs', 'desktop/tauri.conf.json', 'desktop/Cargo.toml'],
    scope: `syncWindowsAppearance: the Windows primary document observes the sidebar fill and label colors and sends them with its owner token and document id; the shell validates CSS color values (percent channels as 255/100) and sets the DWM caption and text colors. Remaining: ${UNCOMPILED}`},
  {path: 'apps/desktop/src/update-channel.ts', track: 'shell', coverage: 'full',
    targets: ['desktop/src/update_channel.rs', 'app/src/desktop-update-channel.js'],
    scope: 'The stable/nightly channel type: renderer choices are accepted only through Channel::parse ("desktop update: unsupported channel").'},
];
const extend = {
  'apps/desktop/src/main.ts': {
    add: ['desktop/src/update_channel.rs', 'desktop/src/file_actions.rs', 'desktop/src/document_owner.rs', 'desktop/src/document_identity.js',
      'desktop/src/shell_caption.rs', 'desktop/src/shell_caption_windows.rs', 'desktop/src/windows_caption.js', 'tools/desktop-ipc-contract.mjs', 'desktop/ipc-contract.json'],
    scope: ` updatesChannelGet/Set/Changed, fileSave, clipboardImageRead and windowsAppearance handlers are connected with the original validation, sender ownership (document_owner.rs binds each call to the invoking top document and cancels its work on navigation or close) and errors; tools/desktop-ipc-contract.mjs records every channel and the four remaining main.ts obligations (boot guest navigation, test authentication, startup journal and restart, sign-in account watch and telemetry), all still partial. ${REMAINING} ${UNCOMPILED} ${DIFFERENCES}`},
  'apps/desktop/src/update-coordinator.ts': {
    add: ['desktop/src/update_channel.rs', 'desktop/src/update_schedule.rs'],
    scope: ' switchChannel is ported: choices are counted at admission and refused while any install attempt is in flight, installs are refused at once while a choice is pending, an applied choice retires the old target (cancelling its check and download) and settles only after a check of the new feed; without a feed poller (macOS/Linux) no choice is admitted. Remaining: Windows paths are not compiled.'},
  'apps/desktop/src/update-configuration.ts': {
    add: ['desktop/src/update_channel.rs', 'app/src/desktop-update-channel.js'],
    scope: ' Interactive channel saves are connected on Windows with failure reasons uncertain/format/permission/save, and uncertain writes suspend updates. Remaining: a suspended channel reports channel:null instead of preserving the last selection (runtime/src/desktop_settings.rs); the updates carrier is exposed on Windows only.',
    replace: [' Interactive channel saves and updater transitions remain pending.', '']},
  'apps/desktop/src/preload-app.ts': {
    add: ['app/src/desktop-update-channel.js', 'app/src/desktop-file-actions.js', 'desktop/src/document_identity.js', 'desktop/src/windows_caption.js'],
    scope: ' updates.channels (get, set, subscribe awaiting listener registration) is exposed with the rest of updates on Windows only; fileActions (save, readClipboardImage) is exposed on all platforms and names its document on every call. Remaining: the ui-file-actions client is not ported.'},
  'apps/desktop/src/ipc.ts': {
    add: ['tools/desktop-ipc-contract.mjs', 'tools/desktop-ipc-contract.test.mjs', 'desktop/ipc-contract.json', 'desktop/src/update_channel.rs', 'desktop/src/file_actions.rs', 'desktop/src/shell_caption.rs'],
    scope: ` Every channel is extracted from the pinned original with the TypeScript AST into desktop/ipc-contract.json (direction, sender check, validation, reply, port implementation); its checklist test fails while any channel is partial or missing. ${REMAINING}`},
  'apps/desktop/src/web-document.ts': {
    add: ['desktop/src/document_identity.js', 'desktop/src/document_owner.rs'],
    scope: ' Off Windows, the per-document boot id is defined by document_identity.js; native commands re-read it from the live top document to bind each call to its document.'},
  'apps/desktop/src/update-schedule.ts': {
    add: [],
    scope: ' Poller::active reports whether this platform runs the feed, so channel choices are refused where no check could follow.'},
};
const updated = Object.entries(extend).map(([path, change]) => {
  const entry = structuredClone(map.find(item => item.path === path));
  if (!entry) throw new Error(`no entry ${path}`);
  for (const target of change.add) if (!entry.targets.includes(target)) entry.targets.push(target);
  if (change.replace) entry.scope = entry.scope.replace(...change.replace);
  entry.scope += change.scope;
  return entry;
});
const known = new Set(map.map(item => item.path));
for (const entry of fresh) if (known.has(entry.path)) throw new Error(`exists ${entry.path}`);
writeFileSync(out, JSON.stringify([...fresh, ...updated], null, 2) + '\n');
console.log(fresh.length, 'new,', updated.length, 'updated');
