import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {existsSync,readFileSync} from 'node:fs';
import {join} from 'node:path';
import test from 'node:test';
import {linkedSettingConfigs} from './linked-setting-configs.mjs';
import {settingPattern} from './setting-patterns.mjs';
import {nativeConfigCatalog} from './plugin-config.mjs';
import {pinnedFieldConfig} from './reference-plugin-config.mjs';
import {root} from './convert.mjs';

const files={
  locale:['locale-settings'],
  'ui-chat':['chat-settings'],
  'ui-conversation':['submission-settings'],
  'ui-settings':['developer-tools-settings'],
  'ui-settings-account':['contact-config','onboarding-settings'],
};
const hostPath=name=>'packages/client/'+name+'/src/index.ts';
const hosts=Object.keys(files).map(hostPath);
const gitBlob=bytes=>createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');
function pinned(){
  const inventory=JSON.parse(readFileSync(join(root,'inventory/all-files.json')));
  const translated=JSON.parse(readFileSync(join(root,'upstream/translated.json')));
  const byPath=new Map(inventory.files.map(r=>[r.path,r.blob]));
  const sources=new Map();
  for(const [name,helpers] of Object.entries(files))for(const file of ['index',...helpers]){
    const path='packages/client/'+name+'/src/'+file+'.ts';
    const raw=process.env.DSH_SETTINGS_SOURCE?join(process.env.DSH_SETTINGS_SOURCE,path):
      join(root,file==='index'?'upstream/config':'upstream/linked-settings',path);
    assert.ok(existsSync(raw),raw);
    const bytes=readFileSync(raw);assert.equal(gitBlob(bytes),byPath.get(path),path);sources.set(path,bytes);
  }
  return {sources,adapted:translated.adapted};
}
test('five selected Host Configs reproduce their original imported fields and retain scope',()=>{
  const {sources,adapted}=pinned(),entries=linkedSettingConfigs(hosts,sources);
  assert.deepEqual([...entries.keys()],hosts);
  const fields=[...entries.values()].flatMap(([rule])=>Object.values(rule.schema.fields));
  assert.equal(fields.length,18);assert.equal(fields.filter(f=>f.volatile).length,16);
  const validate=(name,input)=>{
    const path=hostPath(name),decl=entries.get(path)[0];
    for(const dep of decl.fieldInputs)assert.equal(dep.gitBlob,gitBlob(sources.get(dep.path)));
    const effective=pinnedFieldConfig({path,declarations:[decl]},adapted,r=>sources.get(r.path))(input);
    return JSON.parse(JSON.stringify(effective,(_key,v)=>typeof v?.get==='function'?v.get():v));
  };
  assert.deepEqual(validate('ui-settings',{}),{enabled:true});
  assert.deepEqual(validate('ui-settings',{enabled:false}),{enabled:false});
  assert.throws(()=>validate('ui-settings',{enabled:1}),/boolean/);
  assert.deepEqual(validate('ui-conversation',{}),{busyEnter:'queue',maxConcurrentFileUploads:2});
  assert.equal(validate('ui-chat',{transcriptView:'expanded'}).transcriptView,'expanded');
  assert.ok(!Object.hasOwn(validate('ui-chat',{transcriptView:'unknown'}),'transcriptView'));
  assert.deepEqual(validate('locale',{preference:'ko-KR'}),{preference:'ko-KR'});
  assert.throws(()=>validate('locale',{preference:'ko-KR\n'}),/expect string to match regexp/);
  assert.equal(validate('ui-settings-account',{}).step,'welcome');
  assert.equal(validate('ui-settings-account',{contactFormUrl:'https://a\u0085b/'}).contactFormUrl,'https://a\u0085b/');
  assert.throws(()=>validate('ui-settings-account',{contactFormUrl:'https://a\ufeffb/'}),/expect string to match regexp/);
  assert.throws(()=>validate('ui-settings-account',{step:'broken'}),/expected/);
  const contact=entries.get(hostPath('ui-settings-account'))[0].schema.fields;
  assert.ok(!contact.contactSource.volatile&&!contact.contactFormUrl.volatile);
  const code=nativeConfigCatalog(entries,'lookup_synced');
  for(const path of hosts)assert.ok(code.includes(path));
  assert.match(code,/regex::Regex::new/);
});
test('field linkage rejects mutable bindings, side effects, inherited keys, dynamic lookups and unsupported regexes',()=>{
  const {sources}=pinned(),host=hostPath('ui-settings'),dep=host.replace('index.ts','developer-tools-settings.ts');
  const cases=[
    [host,s=>s.replace("['enabled']","[getKey()]")],
    [host,s=>s.replace("['enabled']","['constructor']")],
    [host,s=>s.replace('ctx.inject(',"DeveloperToolsSettingsFields['enabled'] = z.boolean(); ctx.inject(")],
    [host,s=>s.replace('import z',"import './extra.ts'; import z")],
    [dep,s=>s.replace('export const DeveloperToolsSettingsFields','export let DeveloperToolsSettingsFields')],
    [dep,s=>s.replace('enabled: z.boolean().default(true)','get enabled() { return z.boolean() }')],
    [dep,s=>s.replace('z.boolean().default(true)','z.string().pattern(/(?=a)/)')],
    [dep,s=>s+"\nDeveloperToolsSettingsFields.enabled.meta.default = false\n"],
    [dep,s=>s+"\nconst broken = z.string().volatile().volatile()\n"],
  ];
  for(const [path,edit] of cases){
    const old=sources.get(path).toString();const updated=edit(old);assert.notEqual(updated,old);
    assert.equal(linkedSettingConfigs([host],new Map(sources).set(path,Buffer.from(updated))).size,0,updated);
  }
  for(const re of ['/a/g','/^.$/u','/^[a-z]+$/i','/^a[^/]+[^/]+!$/','/^(?=x)x$/u'])assert.equal(settingPattern(re),undefined);
});
