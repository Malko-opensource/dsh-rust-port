import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {configuredHostPlugins} from './configured-host-plugins.mjs';
import {clientBuildPreset} from './discover-package-clients.mjs';
import {comparePluginConfigs} from './reference-plugin-config.mjs';

const preset=readFileSync(new URL('../upstream/client-bundles/packages/client/tsdown.client.ts',import.meta.url));
const root='packages/client/fixture',path=root+'/src/index.ts',build=root+'/tsdown.config.ts';
const gitBlob=raw=>createHash('sha1').update('blob '+Buffer.byteLength(raw)+'\0').update(raw).digest('hex');
const apply='export function apply(_ctx: Context, _config: Config): void {}';
const source="import type {Context} from '@deepseek-ai/cordis';\nimport z from '@deepseek-ai/schemastery';\n"+
  'export interface Config { limit:number }\nexport const Config=z.object({limit:z.natural().default(3).volatile()});\n'+apply;
const declaration=source.replace('=z.object({limit:z.natural().default(3).volatile()})',': z<Config>').replace('export function','export declare function').replace(': void {}',': void;');
const direct="import {clientBundle} from '../tsdown.client.ts'; export default clientBundle(import.meta.dirname,['lib/types/index.js'])";
function fixture({raw=source,types=declaration,recipe=direct,compiled=true,blob}={}) {
  const specifier='@fixture/test', project=root+'/tsconfig.host.json', sourceBlob=gitBlob(raw),configBlob='config-blob';
  return {sources:new Map([[path,Buffer.from(raw)],[clientBuildPreset,preset]]),resources:new Map([[root+'/package.json',{
    raw:JSON.stringify({name:specifier,exports:{'.':{types:'./lib/types/index.d.ts',default:'./lib/index.js'}}})}]]),
    builds:new Map([[build,recipe]]),hostRoles:new Map([[path,{entry:path,config:build}]]),syncedConfigRows:[{
      path,gitBlob:sourceBlob,source:'upstream/config/'+path,declarations:[{owner:'Config',project:true,refs:[]}]}],
    projects:compiled?[{path:project,gitBlob:configBlob}]:[],declarations:[{path,sourceBlob:blob??sourceBlob,project,configBlob,declaration:types}]};
}
test('a packaged root binds its actual compiled Config and original apply body',()=>{
  const {rows,code}=configuredHostPlugins(fixture());
  assert.equal(rows.length,1);
  assert.equal(rows[0].arity,2);
  assert.equal(rows[0].buildBlob,gitBlob(direct));
  assert.match(code,/lookup_synced\(self.source, "Config"\)/);
  assert.match(code,/publish_resolved\(schema, Some\(&effective\)\)/);
  assert.match(code,/mod host_[0-9a-f]+ \{\n    pub\(super\) fn apply\(_config: &serde_json::Value\) \{\}/);
});
test('unverified effects, phase, eager imports, alternate entry, or compiler ABI do not activate',()=>{
  for(const args of [
    {raw:source.replace(apply,apply.replace('{}','{ _ctx.start(); }'))},
    {raw:source.replace(apply,apply.replace('_config: Config','_config: Config = effect()'))},
    {raw:source.replace(apply,apply.replace('export function','export async function'))},
    {raw:source+"\nimport './start.ts';"}, {raw:source+'\nrecordBoot();'},
    {raw:source.replace('z.natural()', 'z.transform(hook)')},
    {recipe:direct.replace('lib/types/index.js','src/index.js')},
    {recipe:direct.replace("['lib/types/index.js']","['lib/types/index.js'], {lib:{entry:'other'}}")},
    {types:declaration.replace(', _config: Config','')}, {compiled:false},{blob:'another revision'},
  ]) assert.deepEqual(configuredHostPlugins(fixture(args)).rows,[]);
});
test('Windows compares all packaged Host Config validators and the actual apply on original Schemastery inputs',{
  skip:process.platform!=='win32',timeout:600_000,
},()=>{
  const data=JSON.parse(readFileSync(new URL('../upstream/translated.json',import.meta.url)));
  const paths=new Map(data.configuredHostPlugins.map(r=>[r.path,r.specifier]));
  const inputs=data.syncedConfigRows.filter(r=>paths.has(r.path));
  assert.equal(inputs.length,5);
  comparePluginConfigs(inputs,data.adapted,cases=>{
    const batch=cases.map(c=>({...c,specifier:paths.get(c.path)}));
    const actual=spawnSync('cargo',['run','--quiet','--offline','--locked','--manifest-path','runtime/Cargo.toml','--example','configured_host_plugins'],{
      cwd:new URL('../',import.meta.url),input:JSON.stringify(batch),encoding:'utf8',timeout:550_000,maxBuffer:8*1024*1024});
    assert.equal(actual.status,0,actual.error?.message??actual.stderr);
    return JSON.parse(actual.stdout);
  });
});
