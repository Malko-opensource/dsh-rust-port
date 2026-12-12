import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync,mkdtempSync,mkdirSync,writeFileSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {profileBootReference} from './reference-config-dump.mjs';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {moduleRegistryPath} from './module-queue.mjs';

export function compareModuleGraph(adapted, run) {
  const ref = {Buffer,createHash};
  evaluateDeclarations(adapted,{
    'packages/client/modules/src/client/manifest.ts':['stripClientSuffix'],
    [moduleRegistryPath]:['MAX_COMBO_URL_BYTES','HASH_REVISION_LENGTH','COMBO_REVISION_PLACEHOLDER',
      'PLUGIN_ROUTE','shortHash','framedHash','comboSearch','comboUrl','comboReference','projectedComboUrlBytes',
      'partitionComboRecords','lazyBody','comboRevision','buildCombo','buildBatch','graphRow','orderByModuleGraph'],
  },ref);
  const catalog = JSON.parse(readFileSync(new URL('../runtime/resources/packaged-modules.json',import.meta.url)));
  const {version} = JSON.parse(readFileSync(new URL('../upstream/adapters/packages/client/modules/package.json',import.meta.url)));
  const {revision:commit} = JSON.parse(readFileSync(new URL('../upstream/baseline.json',import.meta.url)));
  const faces = new Map(catalog.map(face => [face.id,face]));
  const [boot,resource,menu,browser,shortcuts] = ['modules','resources','ui-entry-customization','ui-sidebar-browser','shortcuts']
    .map(name => '@deepseek-ai/dsh-client-'+name);
  function expected(enabled) {
    const table = new Map(enabled.map(([name,isolation,config]) => {
      const face = faces.get(name);
      const entry = ref.graphRow(name,face.rev,{...face,external:face.external ?? []},isolation);
      if (config !== undefined) entry.config=config;
      return [name,{entry,meta:{clientPath:name}}];
    }));
    const entries = ref.orderByModuleGraph([...table.values()].map(r=>r.entry));
    const batches = [];
    for (const [phase,rows] of [['bootstrap',entries.filter(r=>r.id===boot)],
      ['application',entries.filter(r=>r.id!==boot && !['script','scriptandstyle'].includes(r.isolation))]]) {
      for (const part of ref.partitionComboRecords(rows.map(r=>table.get(r.id))))
        batches.push(ref.buildBatch(phase,part,()=>undefined).descriptor);
    }
    const rev = ref.shortHash(JSON.stringify({entries,batches}));
    return JSON.parse(JSON.stringify({rev,release:{version,commit},entries,batches}));
  }
  const row = (name,fields={}) => ({name,...fields});
  const renderer = '@deepseek-ai/dsh-client-ui-renderer';
  const responsive = '@deepseek-ai/dsh-client-ui-responsive';
  const slots = '@deepseek-ai/dsh-client-ui-slots', contextMenu = '@deepseek-ai/dsh-client-ui-context-menu';
  const settings = '@deepseek-ai/dsh-client-ui-settings';
  const cases = [
    [[row(settings)],[[settings,undefined,{enabled:true}]]],
    [[row(settings,{config:{enabled:false,localOnly:'host'}})],[[settings,undefined,{enabled:false}]]],
    [[row(settings,{config:{enabled:'false'}})],[[settings]]],
    [[row(settings,{config:{enabled:{__jsExpr:'bound later'}}})],[[settings]]],
    [[row(settings,{disabled:true})],[]],
    [[row(slots),row(contextMenu),row(shortcuts)],[[slots],[contextMenu,undefined,{resolutionTimeoutMs:1000}],[shortcuts,undefined,{stopSequenceMs:500}]]],
    [[row(slots,{disabled:true}),row(contextMenu,{config:{resolutionTimeoutMs:7,privateField:1}})],[[contextMenu,undefined,{resolutionTimeoutMs:7}]]],
    [[row(slots),row(contextMenu,{config:{resolutionTimeoutMs:0}})],[[slots],[contextMenu]]],
    [[row(responsive),row(renderer),row(boot)],[[responsive],[renderer],[boot]]],
    [[row(renderer,{disabled:true}),row(boot),row(responsive)],[[boot],[responsive]]],
    [[],[]],
    [[row(boot),row(shortcuts)],[[boot],[shortcuts,undefined,{stopSequenceMs:500}]]],
    [[row(shortcuts,{config:{stopSequenceMs:700,localOnly:'private'}})],[[shortcuts,undefined,{stopSequenceMs:700}]]],
    [[row(shortcuts,{config:{stopSequenceMs:-1}})],[[shortcuts]]],
    [[row(resource),row(boot),row(menu)],[[resource],[boot],[menu]]],
    [[{group:true,config:[row(boot),row(menu,{disabled:true}),row(browser,{__unstable_enable_client_isolation:'style'})]},
      row(resource,{config:{privateValue:'fixture secret'}})],[[boot],[browser,'style'],[resource]]],
    [[row(resource),row(resource,{__unstable_enable_client_isolation:'script'}),row(boot),
      {group:true,disabled:true,config:[row(menu)]},row('unknown')],[[resource,'script'],[boot]]],
  ];
  const dir=mkdtempSync(join(tmpdir(),'ported-bootstrap-'));
  try {
    const homes = cases.map(([rows],index) => {
      const home = join(dir,String(index)), profile = join(home,'profiles','desktop');
      mkdirSync(profile,{recursive:true});
      writeFileSync(join(profile,'package.json'),JSON.stringify({name:'test-profile',dsh:{profile:{bundles:[]}}}));
      writeFileSync(join(profile,'cordis.patch.yml'),JSON.stringify([{insert:rows}]));
      return home;
    });
    const actual = run(homes);
    assert.deepEqual(actual,cases.map(([,enabled])=>({Ok:expected(enabled)})));
    const original = profileBootReference(adapted);
    const telemetry = original.TELEMETRY_ROW_ID;
    const layouts = [
      {name:'top', rows:[row(menu,{id:telemetry}),row(resource,{id:'resources'})]},
      {name:'nested', rows:[{id:'group',name:'cordis:group',group:true,config:[row(menu,{id:telemetry})]},row(resource,{id:'resources'})]},
      {name:'missing', rows:[row(browser,{id:'sidebar'}),row(resource,{id:'resources'})]},
    ];
    const fixtures = layouts.map(({name,rows}) => {
      const home=join(dir,name), profile=join(home,'profiles','desktop'), patchPath=join(profile,'cordis.patch.yml');
      const bundle=join(profile,'node_modules','fixture-profile-bundle');
      mkdirSync(bundle,{recursive:true});
      writeFileSync(join(profile,'package.json'),JSON.stringify({dsh:{profile:{bundles:['fixture-profile-bundle']}}}));
      writeFileSync(join(bundle,'package.json'),JSON.stringify({name:'fixture-profile-bundle',version:'1.0.0',main:'index.js',dsh:{bundle:{patch:'rows.yml'}}}));
      writeFileSync(join(bundle,'index.js'),'');
      writeFileSync(join(bundle,'rows.yml'),JSON.stringify([{insert:rows}]));
      writeFileSync(patchPath,JSON.stringify([{id:'resources',disabled:true}]));
      writeFileSync(join(home,'cordis.patch.yml'),JSON.stringify([{id:'resources',disabled:false},
        {insert:[row(shortcuts,{id:'keys',config:{stopSequenceMs:945}})]}]));
      writeFileSync(join(profile,'cordis.yml'),'stale launcher root\n');
      return {home,profile,patchPath,layers:[{patches:original.loadOverlayPatches('dsh',join(bundle,'rows.yml'))}]};
    });
    const project = rows => rows.flatMap(item => item.disabled ? [] : item.group ? project(item.config) :
      [[item.name,undefined,item.name === shortcuts ? {stopSequenceMs:item.config.stopSequenceMs} : undefined]]);
    for (const flag of ['', '0', 'false']) {
      const graphs = fixtures.map(({home,patchPath,layers}) => {
        const patches = original.readProfilePatches('dsh',{home,patchPath,overlayPaths:[],telemetryDisabledEnv:flag},
          {layers,patches:original.loadOverlayPatches('dsh',patchPath)});
        return {Ok:expected(project(original.composeEntries([patches])))};
      });
      assert.deepEqual(run(fixtures.map(f=>f.home),flag),graphs);
      for (const {profile} of fixtures) assert.equal(readFileSync(join(profile,'cordis.yml'),'utf8'),original.PROFILE_ROOT_CONFIG);
    }
    const f=fixtures[0], bad=join(f.home,'cordis.patch.yml');
    writeFileSync(bad,'broken: shape\n');
    let reason;
    try { original.readProfilePatches('dsh',{home:f.home,patchPath:f.patchPath,overlayPaths:[]},{layers:f.layers,patches:[]}); }
    catch(error) { reason=error.message; }
    assert.ok(reason?.includes(bad));
    assert.deepEqual(run([f.home]),[{Err:reason}]);
    return cases.length + 3*fixtures.length + 1;
  } finally { rmSync(dir,{recursive:true,force:true}); }
}
