import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {referenceBytes} from './reference-values.mjs';
import {desktopRuntimeInputs,desktopRuntimeOwner,desktopRuntimeTarget,nativeDesktopRelease} from './native-desktop-release.mjs';

const root=new URL('../',import.meta.url);
const load=path=>readFileSync(new URL(path,root));
const manifest=JSON.parse(load('upstream/translated.json'));
const indexBytes=load(manifest.resources.index);
const archive=load(manifest.resources.data);
const index=JSON.parse(indexBytes);
function bytes(path) {
  const [offset,size]=index.files[path];
  return archive.subarray(offset,offset+size);
}
const descriptor=JSON.parse(bytes('apps/desktop/package.json'));

test('native release seal binds the shipped archive to the pinned shell and package owners',()=>{
  assert.deepEqual(manifest.desktopReleaseInputs?.map(row => row.path), desktopRuntimeInputs);
  const sources=new Map(manifest.desktopReleaseInputs.map(row => [row.path, referenceBytes(row)]));
  const rust=nativeDesktopRelease(sources,descriptor,indexBytes,archive);
  assert.equal(rust,load(desktopRuntimeTarget).toString());
  assert.throws(()=>nativeDesktopRelease(sources,{version:'0.0.1'},indexBytes,archive),/release identity/);
  const changed=Buffer.from(archive);
  const {manifest:hostManifest}=index.packages['@deepseek-ai/dsh-desktop-host'];
  const offset=index.files[hostManifest][0]+bytes(hostManifest).indexOf(descriptor.version);
  changed[offset]='9'.charCodeAt(0);
  assert.throws(()=>nativeDesktopRelease(sources,descriptor,indexBytes,changed),/release identity/);

  const body=sources.get(desktopRuntimeOwner).toString();
  const mutation=body.replace('readDesktopRuntime(this.runtime.dsh)','discardDesktopRuntime(this.runtime.dsh)');
  assert.notEqual(mutation,body);
  assert.throws(()=>nativeDesktopRelease(new Map(sources).set(desktopRuntimeOwner,mutation),descriptor,indexBytes,archive),
    /readDesktopRuntime/);
});
