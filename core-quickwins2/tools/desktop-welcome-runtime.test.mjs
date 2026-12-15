import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {desktopWelcomeRuntimeContract as convert,desktopWelcomeRuntimeTarget as target,desktopWelcomeRuntimeSources as paths} from './desktop-welcome-runtime.mjs';
const read=p=>readFileSync(new URL('../'+p,import.meta.url),'utf8');
test('native welcome criteria, credential address, issuer cleanup and write policy follow pinned declarations',()=>{
  const sources=new Map(paths.map(p=>[p,read('upstream/adapters/'+p)]));
  assert.equal(convert(sources),read(target));
  const change=(entries)=>{
    const changed=new Map(sources);
    for(const [i,from,to] of entries){assert.ok(changed.get(paths[i]).includes(from));changed.set(paths[i],changed.get(paths[i]).replace(from,to));}
    return convert(changed);
  };
  assert.match(change([[3,'DOCUMENT_LOCK_WAIT_MS = 30_000','DOCUMENT_LOCK_WAIT_MS = 40_000']]),/WAIT_MS: usize = 40000/);
  assert.match(change([[3,"CREDENTIALS_FILENAME = '.credentials.yaml'","CREDENTIALS_FILENAME = '.fixture.yml'"]]),/FILENAME: &str = ".fixture.yml"/);
  assert.match(change([[10,".default('DEEPSEEK_API_KEY')",".default('TEST_REFERENCE')"]]),/OFFICIAL_REF: &str = "TEST_REFERENCE"/);
  assert.throws(()=>change([[5,'MAX_DESCRIBE_REFS = 64','MAX_DESCRIBE_REFS = 40']]),/credential batch size/);
  assert.throws(()=>change([[0,'!authentication.loggedIn &&','!authentication.loggedIn ||']]),/loggedIn/);
  assert.throws(()=>change([[6,'parsed.data.issuer === this.origin','parsed.data.issuer !== this.origin']]),/issuer/);
  assert.throws(()=>change([[3,'await this.reconcileFromDisk()\n        const existing','void this.reload()\n        const existing']]),/reconcileFromDisk/);
});
