import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {referenceBytes} from './reference-values.mjs';
import {
  indexInjectionContract, indexInjectionSources, indexInjectionTarget,
  indexInjectionTheme, indexInjectionThemeTarget,
} from './index-injections.mjs';

const read = path => readFileSync(new URL('../'+path, import.meta.url), 'utf8');
function pinned() {
  const {revision, files} = JSON.parse(read('inventory/all-files.json'));
  const filesByPath = new Map(files.map(row => [row.path,row]));
  const sources = new Map(indexInjectionSources.map(path => {
    const entry = {path, gitBlob: filesByPath.get(path).blob, source: 'upstream/adapters/'+path};
    return [path,referenceBytes(entry).toString('utf8')];
  }));
  return {sources, revision};
}

test('desktop injection converter regenerates both sides and guards the same owner and registration contract', () => {
  const {sources,revision} = pinned();
  assert.equal(indexInjectionContract(sources,revision),read(indexInjectionTarget));
  assert.equal(indexInjectionTheme(sources),read(indexInjectionThemeTarget));
  for (const [index, before, after] of [
    [0, "kind: 'html'", "kind: 'markup'"],
    [1, "this.ctx.emit(this, 'webserver/index-inject'", "this.ctx.emit(null, 'webserver/index-inject'"],
    [3, "kind: 'owner'", "kind: 'guest'"],
    [4, "table.push(...bootInjections(this.graphFor(peer.principal)))", "table.push(...bootInjections(this.graph()))"],
    [7, "value: this.snapshotFor(peer.principal)", "value: this.snapshotFor(guest)"],
    [9, "prepend: true", "prepend: false"],
    [12, "contactSource: config.contactSource", "token: config.token"],
    [14, "static inject = ['typert', 'remoteAccess']", "static inject = ['typert']"],
  ]) {
    const path = indexInjectionSources[index], text = sources.get(path);
    assert.ok(text.includes(before),path);
    const changed = new Map(sources).set(path,text.replace(before,after));
    assert.throws(() => indexInjectionContract(changed,revision), /index injection/);
  }
});
