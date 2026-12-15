import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {profileRecompositionContract,recomposeSource,recomposeTarget} from './profile-recomposition.mjs';

const read=path=>readFileSync(new URL('../'+path,import.meta.url),'utf8');
test('profile recomposition regenerates the pinned constants and guards settlement order',()=>{
  const source=read('upstream/adapters/'+recomposeSource);
  assert.equal(profileRecompositionContract(source),read(recomposeTarget));
  assert.match(profileRecompositionContract(source.replace("ctx.emit('app-boot/config-reload')","ctx.emit('profile/test')")),
    /RELOAD_EVENT: &str = "profile\/test"/);
  assert.throws(()=>profileRecompositionContract(source.replace('await Promise.allSettled(previousFibers.map(fiber => fiber.await()))','await ctx.loader.await()')),
    /Unsupported profile recomposition/);
  assert.throws(()=>profileRecompositionContract(source.replace('previous.fiber === failure.entry?.fiber','true')),
    /failure identity/);
});

test('pinned recomposition settles a dropped subtree before publishing and restores only topmost rows',async()=>{
  const [{default:ts},{runInNewContext}]=await Promise.all([import('typescript'),import('node:vm')]);
  const source=ts.createSourceFile(recomposeSource,read('upstream/adapters/'+recomposeSource),ts.ScriptTarget.Latest,true);
  const selected=new Set(['recomposeProfile','recompose','rowIds','publish','resume']);
  const definitions=source.statements.filter(node=>selected.has(node.name?.text)).map(node=>node.getText().replace(/^export\s+/u,''));
  assert.equal(definitions.length,selected.size);
  const script=ts.transpileModule('(()=>{'+definitions.join('\n')+'\nreturn recomposeProfile;})()',
    {compilerOptions:{module:ts.ModuleKind.None,target:ts.ScriptTarget.ESNext}}).outputText;
  const trace=[],bootstrapIncludes=new WeakMap(),tree={};
  class ResolutionRestartRequired extends Error {}
  class ProfileRuntimeResolution {
    async computeLatestResolution(){trace.push('compute');return {localPackageNames:['new']};}
  }
  const resolution=new ProfileRuntimeResolution();
  const packages={resolution,replace(){trace.push('publish');throw new ResolutionRestartRequired();}};
  const group={
    tree,data:[],ctx:{fiber:{}},
    remove(id){
      trace.push('stop:'+id);
      this.data=this.data.filter(row=>row.id!==id);
    },
    create(options){trace.push('restore:'+this.data.indexOf(options)+':'+options.id);},
  };
  const childGroup={tree,ctx:{fiber:{entry:{options:{id:'group'}}}}};
  const row=(id,parent)=>({options:{id},parent,fiber:{await(){trace.push('fiber:'+id);}}});
  const parent=row('group',group),child=row('child',childGroup),older=row('older',group);
  group.data=[older.options,{id:'placeholder'},parent.options];
  const unrelated=row('child',{tree:{},ctx:{fiber:{}}});
  const prior=[{insert:[{id:'group',name:'cordis:group',config:[{id:'child'}]},{id:'older'}]}];
  const ctx={
    loader:{entries:()=>[parent,child,older,unrelated],async await(){trace.push('settle');}},
    get:()=>packages,pluginPackages:packages,
    logger:{warn(error){throw error;}},
  };
  bootstrapIncludes.set(ctx,{subgroup:{tree},options:{config:{patches:prior}}});
  const recompose=runInNewContext(script,{
    bootstrapIncludes,ProfileRuntimeResolution,ResolutionRestartRequired,structuredClone,
    async inactiveEntries(_ctx,importNow=true){trace.push(importNow?'audit':'snapshot');return [];},
    applyEntryPatches(_rows,patches){return {data:patches.flatMap(patch=>patch.insert)};},
  });
  const outcome=await recompose(ctx,[],'dsh');
  assert.equal(outcome.restartReason,'package-moved');
  assert.deepEqual(trace,['snapshot','compute','stop:group','stop:older','fiber:group','fiber:child','fiber:older',
    'settle','publish','restore:0:older','restore:2:group','settle','audit']);
});

test('pinned editor reloads current bundles on synchronization and compares changed rejected options',async()=>{
  const [{default:ts},{runInNewContext}]=await Promise.all([import('typescript'),import('node:vm')]);
  const contextPath='packages/boot/app-boot/src/profile-context.ts';
  function definitions(path,names){
    const file=ts.createSourceFile(path,read('upstream/adapters/'+path),ts.ScriptTarget.Latest,true);
    return names.map(name=>{
      const definition=file.statements.find(node=>node.name?.text===name);
      assert.ok(definition,name);return definition.getText(file).replace(/^export\s+/u,'');
    }).join('\n');
  }
  const code=definitions(contextPath,['readBundlePatches','readProfilePatches'])+'\n'+
    definitions(recomposeSource,['reconcileProfilePatches','recompose','sameFailure','resume','reloadDiagnostic','inactiveDiagnostic','activationDiagnostic','failureDetail']);
  const js=ts.transpileModule(code,{compilerOptions:{module:ts.ModuleKind.None,target:ts.ScriptTarget.ESNext}}).outputText;
  const picked=[],bootstrapIncludes=new WeakMap();
  let current='old',options={id:'bad',inject:false};
  const ctx={loader:{entries:()=>[],await:async()=>{}},emit(){}};
  const entry={options:{config:{path:'file:///profile/cordis.yml'}},parent:{tree:{ctx:{baseUrl:'file:///profile/'}}},
    update:async({config})=>{options=config.patches[0].insert[0];}};
  bootstrapIncludes.set(ctx,entry);
  const profile={dir:'/profile',installAnchor:'/install',patchPath:'/profile/cordis.patch.yml',overlayPaths:[],home:'/home'};
  const {readProfilePatches,reconcileProfilePatches}=runInNewContext(js+'\n({readProfilePatches,reconcileProfilePatches})',{
    structuredClone,URL,bootstrapIncludes,ProfileRuntimeResolution:class {},join:(...v)=>v.join('/'),PROFILE_PATCH_FILENAME:'cordis.patch.yml',TELEMETRY_ROW_ID:'telemetry',
    loadProfileDirectory:(_bin,dir,anchor,opts)=>{picked.push([dir,anchor,opts.userLayer]);return {layers:[{patches:[{id:current}]}]};},
    composeEntries:()=>[],resolveTelemetryPatch:()=>undefined,loadOptionalPatches:()=>[],
    inactiveEntries:async()=>[{id:'bad',name:'fixture-invalid',options,outcome:{kind:'failed',phase:'invalid entry options',error:'invalid'}}],
    formatActivationError:e=>e,prepareProfilePatches:(_ctx,p)=>p,
  });
  assert.equal(readProfilePatches('dsh',profile)[0].id,'old');
  current='new';
  assert.equal(readProfilePatches('dsh',profile)[0].id,'new');
  assert.deepEqual(picked,[['/profile','/install',false],['/profile','/install',false]]);
  const apply=(inject,required=[])=>reconcileProfilePatches(ctx,[{insert:[{id:'bad',inject}]}],'dsh',required);
  assert.equal((await apply(false)).length,1);
  await assert.rejects(apply([false]),/1 entry did not activate/);
  assert.equal((await apply([false])).length,1);
  await assert.rejects(apply([false],['bad']),/bad \(fixture-invalid\)/);
  await assert.rejects(apply(false),/1 entry did not activate/);
  assert.equal((await apply(false)).length,1);
});
