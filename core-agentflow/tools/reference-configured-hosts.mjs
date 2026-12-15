import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {configuredHostPlugins,configuredHostTarget} from './configured-host-plugins.mjs';
import {clientBuildPreset} from './discover-package-clients.mjs';
import {referenceBytes} from './reference-values.mjs';
import {resourceEvidence} from './resource-evidence.mjs';

export function verifyConfiguredHosts(root,translated,tracked,checkedHost,clientDeclarations,clientProjects,read=referenceBytes) {
  const preset=translated.packageClientInputs.find(r=>r.path===clientBuildPreset);
  const sources=new Map([[clientBuildPreset,read(preset)]]);
  const hostRoles=new Map();
  for(const row of translated.syncedConfigRows) {
    const original=tracked.get(row.path);
    assert.equal(row.gitBlob,original?.blob,row.path);
    sources.set(row.path,read(row));
    if (original.hostRole) hostRoles.set(row.path,original.hostRole);
  }
  const resources=new Map();
  for (const [path,file] of resourceEvidence(translated.resources)) {
    if (path.endsWith('/package.json')) resources.set(path,{raw:file.data});
  }
  const builds={get(path) {
    return read({path,gitBlob:tracked.get(path)?.blob,source:'upstream/configured-host-builds/'+path});
  }};
  // projectBuild.projects holds configs staged for other consumers. An emitted
  // original declaration also attests its project; the routing verifier has
  // checked each sourceBlob/configBlob against the tracked revision.
  const successfulClients=new Map(clientProjects.map(p=>[p.path,p.gitBlob]));
  for (const r of clientDeclarations.values()) {
    assert.equal(tracked.get(r.project)?.blob,r.configBlob,r.project);
    assert.equal(tracked.get(r.path)?.blob,r.sourceBlob,r.path);
    successfulClients.set(r.project,r.configBlob);
  }
  const {rows,code}=configuredHostPlugins({sources,hostRoles,resources,builds,syncedConfigRows:translated.syncedConfigRows,
    projects:[...checkedHost.projects,...[...successfulClients].map(([path,gitBlob])=>({path,gitBlob}))],declarations:[...checkedHost.declarations,...clientDeclarations.values()]});
  assert.deepEqual(rows,translated.configuredHostPlugins);
  assert.equal(readFileSync(join(root,configuredHostTarget),'utf8'),code);
  return {plugins:rows.length,configurations:rows.length,emptyApplyBodies:rows.length};
}
