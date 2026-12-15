import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import * as fs from 'node:fs';
import * as path from 'node:path';
import { pathToFileURL } from 'node:url';
import { runInNewContext } from 'node:vm';
import { Command, CommanderError, InvalidArgumentError } from 'commander';
import { Scalar, parseDocument, stringify, isAlias, isNode, LineCounter, visit, YAMLParseError } from 'yaml';
import { stringifyString } from 'yaml/util';
import { evaluateDeclarations } from './reference-declarations.mjs';

export function profileBootReference(adapted, extras = {}) {
  const context = {...fs, ...path, pathToFileURL, structuredClone,
    Scalar,parseDocument,stringify,isAlias,isNode,LineCounter,visit,YAMLParseError,stringifyString,
    isJsExpr:v=>v!==null && typeof v==='object' && typeof v.__jsExpr==='string', ...extras};
  evaluateDeclarations(adapted,{
    'vendor/include/src/index.ts':['JsExpr','yamlOptions','unresolvedAliases','parseEntryYaml','stringifyEntryYaml'],
    'vendor/include/src/patch.ts':['randomId','ensureIds','FILE','PatchIndex','applyPatches'],
    'packages/boot/app-boot/src/index.ts':['anchorInsertedPluginNames','parsePatchList','loadOptionalPatches','loadOverlayPatches','groupedDump','renderConfigDump'],
    'packages/boot/app-boot/src/profile.ts':['PROFILE_PATCH_FILENAME','composeEntries'],
    'apps/cli/src/profile-boot.ts':['PROFILE_ROOT_CONFIG','PROFILE_ROOT_FILENAME','homePatchPath'],
    'packages/boot/app-boot/src/profile-context.ts':['TELEMETRY_ROW_ID','resolveTelemetryPatch','readBundlePatches','readProfilePatches'],
  },context);
  context.applyEntryPatches = context.applyPatches;
  return {context, ...runInNewContext('({PROFILE_ROOT_CONFIG,TELEMETRY_ROW_ID,readProfilePatches,composeEntries,loadOverlayPatches})',context)};
}

export function compareConfigDumps(adapted, temp, desktop, standalone, runtime) {
  const home=path.join(temp,'dump-home'), dir=path.join(home,'profiles','custom');
  const root=path.join(dir,'cordis.yml'), user=path.join(dir,'cordis.patch.yml');
  const homePatch=path.join(home,'cordis.patch.yml');
  const pkg='fixture-dump', packageDir=path.join(dir,'node_modules',pkg), bundle=path.join(packageDir,'config.yml');
  fs.mkdirSync(packageDir,{recursive:true});
  const write=(file,value)=>fs.writeFileSync(file,typeof value==='string'?value:JSON.stringify(value));
  write(path.join(dir,'package.json'),{dsh:{profile:{bundles:[pkg]}}});
  write(path.join(packageDir,'package.json'),{name:pkg,version:'1.0.0',main:'index.js',dsh:{bundle:{patch:'config.yml'}}});
  write(path.join(packageDir,'index.js'),'throw Error("dump must not load plugins")');
  write(bundle,'- insert:\n    - id: group\n      group: true\n      config: []\n    - id: stable\n      name: echo\n      config: !!js \'undefined.property\'\n');
  write(user,'- id: group\n  insert:\n    - id: child\n      name: ./local.js\n- id: stable\n  name: wrong\n  disabled: true\n');
  write(homePatch,'- id: child\n  config:\n    11: "true"\n    2: "001"\n- id: missing\n  insert: []\n');
  write(path.join(temp,'first.yml'),'- id: child\n  config:\n    2: "001"\n    11: "true"\n- id: stable\n  insert: []\n');
  write(path.join(temp,'last.yml'),'- id: child\n  config: final\n- insert:\n    - id: extra\n      name: "@fixture/extra"\n      config: |\n        first\n        second\n- id: vanished\n  group: false\n');
  let stdout='', stderr='';
  const output={ writeOut:s=>{stdout+=s;}, writeErr:s=>{stderr+=s;}, getOutHelpWidth:()=>80, getErrHelpWidth:()=>80 };
  class CapturedCommand extends Command { constructor(...args){super(...args);this.configureOutput(output);} }
  const {context}=profileBootReference(adapted,{resolve:(...parts)=>path.resolve(temp,...parts),
    NAME:'dsh', Command:CapturedCommand,CommanderError,InvalidArgumentError,resolveDshHome:()=>home,
    process:{stdout:{write:s=>{stdout+=s;}},stderr:{write:s=>{stderr+=s;}}}});
  evaluateDeclarations(adapted,{
    'apps/cli/src/args.ts':['collect','selectProfile','rejectElectronProfile','HELP_EXAMPLES','resolveBoot','parseDshArgs'],
    'apps/cli/src/dump-config.ts':['collectConfigDumpLayers','runDumpConfig'],
  },context);
  const ref=runInNewContext('({parseDshArgs,applyPatches,loadOverlayPatches,runDumpConfig,PROFILE_ROOT_CONFIG})',context);
  context.prepareProfile=(_name,userLayer)=>{
    const layers=[{packageName:pkg,patches:ref.loadOverlayPatches('dsh',bundle)}];
    const patches=userLayer && fs.existsSync(user) ? ref.loadOverlayPatches('dsh',user):[];
    write(root,ref.PROFILE_ROOT_CONFIG);
    return {dir,patchPath:user,layers,patches};
  };
  const native=(exe,args)=>{
    const r=spawnSync(exe,args,{cwd:temp,env:{...process.env,DSH_HOME:home},encoding:'utf8',timeout:30000});
    if(r.error)throw r.error;
    return {status:r.status,stdout:r.stdout,stderr:r.stderr};
  };
  let cases=0;
  function compare(exe,args){
    stdout=''; stderr='';
    const parsed=ref.parseDshArgs(args,runtime,exe===desktop);
    let status=0;
    if(parsed.mode==='exit')status=parsed.exitCode;
    else {
      assert.equal(parsed.mode,'dump-config');
      ref.runDumpConfig(parsed.profile,parsed.defaultOnly,parsed.patches,parsed.fromDefaultProfile);
    }
    const expected={status,stdout,stderr};
    write(root,'old root must be replaced or left alone for an argument error\n');
    assert.deepEqual(native(exe,args),expected,args.join(' '));
    if(parsed.mode==='dump-config')assert.equal(fs.readFileSync(root,'utf8'),ref.PROFILE_ROOT_CONFIG);
    cases++;
  }
  for(const exe of [standalone,desktop]){
    for(const args of [
      [],['-h'],['plugin','--help'],['--version'],['--profile'],['custom','--profile=custom'],['--profile='],
      ['custom','--dump-config','--dump-config-schema'],['custom','--dump-default-config','--patch','first.yml'],
      ['custom','--dump-config','--','--help'],['DESKTOP','--dump-config'],['custom','--patch=','--dump-config'],
      ['custom','--from-default-profile=','--dump-config'],['--profile=custom','--dump-config'],['custom','--dump-default-config'],
      ['custom','--patch','first.yml','--patch=last.yml','--dump-config'],
    ])compare(exe,args);
  }
  for(const file of [user,homePatch])write(file,'invalid: [');
  compare(standalone,['custom','--dump-default-config']);
  assert.equal(native(standalone,['custom','--dump-config']).status,1);
  fs.rmSync(homePatch);
  for(const f of [bundle,user])write(f,'[]\n');
  compare(standalone,['custom','--dump-config']);
  const recreated=path.join(home,'profiles','fresh'),sentinel=path.join(recreated,'old');
  fs.mkdirSync(recreated);write(sentinel,'previous profile');
  const templateArgs=['fresh','--from-default-profile','sdk-minimal','--dump-default-config'];
  assert.equal(native(standalone,templateArgs).status,0);
  assert.ok(!fs.existsSync(sentinel));
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(recreated,'package.json'))).dsh.profile.bundles,['@deepseek-ai/dsh-sdk-minimal']);
  for(const arguments_ of [['Web','--from-default-profile','sdk-minimal'],['fresh','--from-default-profile','unknown']]){
    assert.equal(native(desktop,[...arguments_,'--dump-default-config']).status,1);
  }
  return {byteComparisons:cases,malformedRecovery:true,customTemplate:true};
}
