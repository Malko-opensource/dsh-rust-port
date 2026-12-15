import test from 'node:test';
import assert from 'node:assert/strict';
import {discoverPackageClients} from './discover-package-clients.mjs';
import {erasedHostFace} from './host-faces.mjs';
import {readFileSync} from 'node:fs';

const preset=readFileSync(new URL('../upstream/client-bundles/packages/client/tsdown.client.ts',import.meta.url));
test('the standard web build registers a generated client, with native profile selection only for a translated host',()=>{
  const dir='packages/client/fixture',config=dir+'/tsdown.config.ts',manifest=dir+'/package.json',path=dir+'/src/client/index.ts';
  const raw=JSON.stringify({name:'example',dsh:{client:{platform:'web',inject:[]}},exports:{'.':{default:'./lib/index.js'},'./client':{types:'./lib/types/client/index.d.ts',default:'./lib/client.js'}}});
  const build="import {clientBundle as bundle} from '../tsdown.client.ts';export default bundle(import.meta.dirname,['lib/types/index.js'],{hostPhase:true})";
  const args={preset,resources:new Map([[manifest,{raw}]]),builds:new Map([[config,build]]),
    complete:new Map([[path,'app/src/fixture.js']]),hosts:[]};
  assert.deepEqual(discoverPackageClients(args).map(r=>[r.id,r.target,r.host]),[['example','app/src/fixture.js',null]]);
  args.hosts=[{specifier:'example',path:dir+'/src/index.ts'}];
  assert.equal(discoverPackageClients(args)[0].host,args.hosts[0].path);
  assert.deepEqual(discoverPackageClients({...args,already:new Set(['example'])}),[]);
  args.builds.set(config,build.replace('hostPhase:true','clientBanner:makeBanner()'));
  assert.deepEqual(discoverPackageClients(args),[]);
});
test('empty host entries have a callable runtime even when public types still need native owners',()=>{
  assert.deepEqual(erasedHostFace('f.ts',"export type * from './types.ts'; export function apply():void{}"),{face:'plugin',publicTypes:true});
  assert.deepEqual(erasedHostFace('f.ts','interface Internal {x:number} export function apply(){}'),{face:'plugin',publicTypes:false});
  for(const source of ["export type T=string; import './activate'; export function apply(){}",
    'export interface X{}; export declare function present():void;', 'export type T=string; export async function apply(){}',
    'export type T=string; export function apply(){sideEffect()}']) assert.equal(erasedHostFace('f.ts',source),undefined);
});

test('the installed immediate slots client uses its built JavaScript Host root on the desktop profile', async()=>{
  const {referenceBytes}=await import('./reference-values.mjs');
  const {resourceEvidence}=await import('./resource-evidence.mjs');
  const {standardHostBundle}=await import('./discover-package-clients.mjs');
  const data=JSON.parse(readFileSync(new URL('../upstream/translated.json',import.meta.url)));
  const id='@deepseek-ai/dsh-client-ui-slots', dir='packages/client/ui-slots',source=dir+'/src/index.js';
  const input=path=>referenceBytes(data.packageClientInputs.find(r=>r.path===path));
  const config=dir+'/tsdown.config.ts', pkg=dir+'/package.json', client=dir+'/src/client/index.ts';
  const web=data.packageClients.find(r=>r.id===id);
  const face=data.hostFaces.find(r=>r.specifier===id);
  assert.equal(face.path,source);
  const entries={preset,resources:new Map([[pkg,{raw:input(pkg)}]]),builds:new Map([[config,input(config)]]),
    complete:new Map([[client,web.target]]),hosts:[face]};
  const discover=overrides=>discoverPackageClients({...entries,...overrides})[0];
  assert.equal(discover().host,source);
  assert.equal(discover().immediately,true);
  const ns=await import('data:text/javascript;base64,'+referenceBytes(face).toString('base64'));
  assert.deepEqual(Object.keys(ns),['apply']);
  assert.equal(ns.apply(),undefined);
  assert.match(resourceEvidence(data.resources).get('packages/bundle/web-app/cordis.patch.yml').data.toString(),
    /id: ui-slots\s+name: '@deepseek-ai\/dsh-client-ui-slots'/u);
  assert.equal(discover({hosts:[{...face,path:dir+'/src/index.ts'}]}).host,null);
  for (const replace of ["'lib/types/index.js'", "'src/index.js', 'lib/types/index.js'", "'src/alternate.js'"]) {
    const build=input(config).toString().replace("'src/index.js'",replace);
    assert.equal(discover({builds:new Map([[config,build]])}).host,null);
  }
  const unverified=preset.toString().replace("outDir: 'lib',","outDir: 'other',");
  assert.equal(standardHostBundle(unverified),false);
  assert.equal(discover({preset:unverified}).host,null);
  const conditional=JSON.parse(input(pkg));
  conditional.exports['.']={node:'./lib/other.js',...conditional.exports['.']};
  assert.equal(discover({resources:new Map([[pkg,{raw:JSON.stringify(conditional)}]])}).host,null);
});
