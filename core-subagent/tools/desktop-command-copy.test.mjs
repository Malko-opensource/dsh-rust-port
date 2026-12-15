import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {existsSync, readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import test from 'node:test';
import {commandCopy, commandCopySource, commandCopyTarget} from './desktop-command-copy.mjs';
import {installedCliEntry, installedCliSource, installedCliTarget} from './installed-cli-entry.mjs';

const root=fileURLToPath(new URL('../',import.meta.url));
const read=path=>readFileSync(resolve(root,path));
const files=JSON.parse(read('inventory/all-files.json')).files;
function pinned(path) {
  const staged=resolve(root,'upstream/adapters',path);
  const bytes=existsSync(staged) ? readFileSync(staged) : readFileSync(resolve(process.env.DSH_PINNED_SOURCE_ROOT,path));
  const sha=createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');
  assert.equal(sha, files.find(row=>row.path===path)?.blob,path);
  return bytes;
}
test('Windows command dialog copy is generated from the source owner',()=>{
  const raw=pinned(commandCopySource).toString();
  const output=commandCopy(raw);
  assert.equal(output,read(commandCopyTarget).toString());
  assert.match(output,/cliCommandBackupKept/);
  assert.throws(()=>commandCopy(raw.replace("text.replace('{path}', path)","text.replace('path', path)")),/path formatting/);
});
test('installed native CLI is regenerated from the pinned launcher and its package bin',()=>{
  const raw=pinned(installedCliSource);
  const index=JSON.parse(read('runtime/resources/package-index.json'));
  const data=read('runtime/resources/package-data.bin');
  const [offset,length]=index.files['apps/cli/package.json'];
  const packageBytes=data.subarray(offset,offset+length);
  const sha=createHash('sha1').update('blob '+packageBytes.length+'\0').update(packageBytes).digest('hex');
  assert.equal(sha,files.find(r=>r.path==='apps/cli/package.json')?.blob);
  const manifest=JSON.parse(packageBytes);
  assert.equal(installedCliEntry(raw,manifest),read(installedCliTarget).toString());
  assert.throws(()=>installedCliEntry(raw,{...manifest,bin:{dsh:'lib/alternate.cjs'}}),/package entry/);
  assert.throws(()=>installedCliEntry(raw.toString().replace("await cli.runCli(options)","await cli.runCli()"),manifest),/forwarding/);
});
