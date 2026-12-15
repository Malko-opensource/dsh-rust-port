import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {workspaceListContract,workspaceListSources,workspaceListTarget} from './workspace-list.mjs';

const read = path => readFileSync(new URL('../'+path,import.meta.url),'utf8');
test('workspace directory fields, gates, original listing fixtures and fs-local order regenerate together', () => {
  const sources = new Map(workspaceListSources.map(path => [path,read('upstream/adapters/'+path)]));
  const [api, types, fs, examples] = workspaceListSources;
  assert.equal(workspaceListContract(sources),read(workspaceListTarget));
  function change(path,from,to) {
    const changed=new Map(sources);
    assert.ok(changed.get(path).includes(from));
    changed.set(path,changed.get(path).replace(from,to));
    return changed;
  }
  assert.match(workspaceListContract(change(api,'.default(2000)', '.default(17)')), /DEFAULT_MAX_ENTRIES: f64 = 17\.0/);
  assert.match(workspaceListContract(change(examples,"name: 'notes.txt', type: 'file', size: 5","name: 'notes.txt', type: 'file', size: 8")), /"notes.txt", "file", Some\(8\)/);
  assert.throws(()=>workspaceListContract(change(api,'children.length > this.config.maxEntries','children.length >= this.config.maxEntries')), /children.length/);
  assert.throws(()=>workspaceListContract(change(api,'workspaceDescent(root.displayPath, target.displayPath)','workspaceDescent(root.displayPath, path)')), /workspaceDescent/);
  assert.throws(()=>workspaceListContract(change(fs,'left.name.localeCompare(right.name)','left.name < right.name')), /entries.sort/);
  assert.throws(()=>workspaceListContract(change(types,'readonly size?: number','readonly size: number')), /entry fields/);
});
