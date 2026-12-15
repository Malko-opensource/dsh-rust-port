import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { desktopQuitContract, quitSources, quitWindowPolicy } from './desktop-quit.mjs';

const read = path => readFileSync(new URL('../' + path, import.meta.url), 'utf8');
const sources = new Map(quitSources.map(path => [path, read('upstream/adapters/' + path)]));
const shell = 'apps/desktop/src/main.ts';
const host = 'apps/desktop-host/src/index.ts';

function change(path, from, to) {
  const input = sources.get(path);
  assert.ok(input.includes(from));
  return new Map(sources).set(path, input.replace(from, to));
}

test('Windows quit window order and Host ownership replay from the pinned desktop entries', async () => {
  assert.deepEqual(quitWindowPolicy(sources), ['Welcome', 'Main']);
  const { copy } = await desktopQuitContract(sources);
  assert.equal(copy, read('desktop/src/quit_copy.rs'));

  assert.throws(() => quitWindowPolicy(change(shell, 'backend.host?.inspectQuit()', 'fallback.inspectQuit()')), /quit lookup/);
  assert.throws(() => quitWindowPolicy(change(host, 'control.quitInspection = installDesktopQuitInspection(ctx)', 'control.quitInspection = fallback(ctx)')), /Host quit inspector/);
  const hide = name => 'if (' + name + ' !== undefined && !' + name + '.isDestroyed()) ' + name + '.hide()';
  const first = hide('welcomeWindow'), second = hide('mainWindow');
  assert.deepEqual(quitWindowPolicy(change(shell, first + '\n    ' + second, second + '\n    ' + first)), ['Main', 'Welcome']);
  assert.throws(() => quitWindowPolicy(change(shell, second, 'mainWindow?.hide()')), /Incomplete desktop quit window cleanup/);
  assert.throws(() => quitWindowPolicy(change(shell, 'void Promise.all([stopOperationReports()', 'void Promise.resolve([stopOperationReports()')), /window lifetime/);
});
