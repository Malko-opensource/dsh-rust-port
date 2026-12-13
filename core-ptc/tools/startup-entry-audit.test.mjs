import './root-include-failure.test.mjs';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import ts from 'typescript';
import {isAlias,isMap,isNode,isScalar,isSeq,LineCounter,parseDocument} from 'yaml';
import { runInNewContext } from 'node:vm';
import { posix } from 'node:path';
import {startupEntryContract,startupEntrySources,startupEntryTarget} from './startup-entry-audit.mjs';
const read=p=>readFileSync(new URL('../'+p,import.meta.url),'utf8');
const declarations = (path, names) => {
  const tree = ts.createSourceFile(path, read('upstream/adapters/' + path), ts.ScriptTarget.Latest, true);
  return names.map(name => {
    const node = tree.statements.find(n => n.name?.text === name);
    assert.ok(node, name);
    return node.getText(tree).replace(/^export\s+/, '');
  }).join('\n');
};

test('startup option validators, field order and required ids replay from the published loader and boot sources',()=>{
  const sources=new Map(startupEntrySources.map(p=>[p,read('upstream/adapters/'+p)]));
  const text=startupEntryContract(sources);assert.equal(text,read(startupEntryTarget));
  const [util,,boot]=startupEntrySources;
  const changed=new Map(sources);changed.set(boot,sources.get(boot).replace("'headless-runner',","'test-required',"));
  assert.match(startupEntryContract(changed),/"test-required"/);
  changed.set(util,sources.get(util).replace("typeof value === 'boolean' || isJsExpr(value)","typeof value === 'boolean' || value === 0"));
  assert.throws(()=>startupEntryContract(changed),/Unsupported/);
  const include=startupEntrySources[6];
  for(const [file,before,after] of [
    [include,"if (!isENOENT(cause)) throw error","if (cause) throw error"],
    [boot,"pathToFileURL(dirname(absoluteConfigPath)).href + '/'","pathToFileURL(absoluteConfigPath).href + '/'"],
    [boot,"cause.composition = captureStartupComposition(ctx)", "cause.composition = undefined"],
  ]){
    assert.ok(sources.get(file).includes(before));
    const variant=new Map(sources).set(file,sources.get(file).replaceAll(before,after));
    assert.throws(()=>startupEntryContract(variant),/Unsupported/,before);
  }
  const profile=startupEntrySources[3],desktop=startupEntrySources[4];
  const renamed=new Map(sources);renamed.set(profile,sources.get(profile).replace(': skipping profile bundle ',': missing profile bundle '));
  assert.match(startupEntryContract(renamed),/missing profile bundle/);
  const reordered=new Map(sources);reordered.set(desktop,sources.get(desktop).replace("  reportSkippedBundles('dsh', profile)","").replace("  let stopping:","  reportSkippedBundles('dsh', profile)\n  let stopping:"));
  assert.throws(()=>startupEntryContract(reordered),/Unsupported/);
});

test('root Include shape issues use the pinned YAML node locations and UTF-16 columns',()=>{
  const include=startupEntrySources[6];
  const functions=declarations(include,['findInvalidEntries','seek']);
  const inspect=runInNewContext(ts.transpileModule('(function(){'+functions+'\nreturn {findInvalidEntries,seek};})()', {compilerOptions:{module:ts.ModuleKind.None}}).outputText,
    {isAlias,isMap,isNode,isScalar,isSeq});
  const cases=JSON.parse(read('tools/root-include-location-cases.json'));
  for (const sample of cases) {
    const lines=new LineCounter(),document=parseDocument(sample.yaml,{prettyErrors:false,lineCounter:lines});
    assert.equal(document.errors.length,0);
    const value=document.toJS();
    const ranges=Array.isArray(value)
      ? inspect.findInvalidEntries(value).map(path=>inspect.seek(document,path))
      : document.contents?.range?[document.contents.range]:[];
    const positions=Array.from(ranges,range=>{
      const {line,col}=lines.linePos(range?.[0]??0);
      return [line,col];
    });
    assert.deepEqual(positions,sample.issues,sample.yaml);
  }
});

test('bootstrap identity and Loader settlement are guarded by the original entry point',()=>{
  const src=new Map(startupEntrySources.map(path=>[path,read('upstream/adapters/'+path)]));
  const boot=startupEntrySources[2];
  const changed=new Map(src).set(boot,src.get(boot).replace("id: 'include',","id: 'different-root',"));
  assert.match(startupEntryContract(changed),/ROOT_ID: &str = "different-root"/);
  changed.set(boot,src.get(boot).replace("await ctx.get('loader')?.await()","await Promise.resolve()"));
  assert.throws(()=>startupEntryContract(changed),/Unsupported Loader startup entry rule/);
});


test('desktop release preparation and admitted Host read the profile in separate phases', async () => {
  const profile = 'packages/boot/app-boot/src/profile.ts', project = 'apps/desktop/src/project-manager.ts';
  const shell = declarations(project, ['DesktopProjectManager', 'createPluginProfile']);
  const boot = declarations(profile, ['initProfile', 'readProfileManifest', 'writeProfileManifest', 'withBundles', 'dropRetiredBundles', 'loadProfileDirectory']);
  const files = new Map([['/profile/package.json', '[]']]);
  const reads = [];
  const context = {
    join: posix.join, basename: posix.basename, WEB_PROFILE: { bundles: [] },
    PROFILE_PATCH_FILENAME: 'cordis.patch.yml', PROFILE_PATCH_TEMPLATE: '', PROFILE_PNPM_WORKSPACE: '',
    RETIRED_BUNDLES: new Set(['fixture-retired']), readProfileVersionExemptions: () => ({}),
    readDesktopRuntime() {}, migrateProfileSettings() {}, removeLinkProjections() {}, mkdirSync() {},
    existsSync: path => files.has(path), readFileSync(path) { reads.push(path); return files.get(path); },
    writeFileSync: (path, bytes) => files.set(path, bytes),
    resolveBundleDir() { throw Error('fixture unavailable'); },
  };
  const js = ts.transpileModule(shell + '\n' + boot, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
  const { manager, load } = runInNewContext(js + `
    const manager = new DesktopProjectManager({profile:'/profile'}, {dsh:'/runtime'});
    manager.withLock = operation => operation();
    ({ manager, load: () => loadProfileDirectory('dsh', '/profile', '/runtime', {userLayer:false}) })
  `, context);
  await manager.applyRelease();
  assert.deepEqual(reads, []);
  assert.throws(load, { message: 'dsh: profile manifest /profile/package.json must hold a JSON object' });
  const selected = { dsh: { profile: { bundles: ['fixture-retired', 'fixture-missing-bundle'] } }, private: true };
  files.set('/profile/package.json', JSON.stringify(selected));
  await manager.applyRelease();
  assert.deepEqual(JSON.parse(files.get('/profile/package.json')), selected);
  assert.deepEqual(Array.from(load().skippedBundles, item => item.packageName), ['fixture-missing-bundle']);
  assert.deepEqual(JSON.parse(files.get('/profile/package.json')), {
    dsh: { profile: { bundles: ['fixture-missing-bundle'] } }, private: true,
  });
});

test('prepared root insertion uses the Include owner’s store and visits only marked group children', () => {
  const sources = new Map(startupEntrySources.map(path => [path, read('upstream/adapters/' + path)]));
  const path = 'vendor/include/src/patch.ts', input = sources.get(path);
  const file = ts.createSourceFile(path, input, ts.ScriptTarget.Latest, true);
  const helpers = ['randomId', 'ensureIds', 'ensureInsertIds'].map(name =>
    file.statements.find(n => n.name?.text === name).getText(file).replace(/^export\s+/, '')
  ).join('\n');
  const js = ts.transpileModule(helpers, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
  const draws = [0.5, 0.25, 0.25, 1 / 2 ** 53];
  const rows = [{ id: 'existing', group: true, config: [{id:false},{id:null},{id:'named'}] },
    {id:'', config:[{name:'data'}]}];
  runInNewContext(js + "\nensureInsertIds([{insert:rows}], id => id === '8')", {
    rows, Math: { random() { assert.ok(draws.length); return draws.shift(); } },
  });
  assert.deepEqual(rows, [{id:'existing',group:true,config:[{id:'4'},{id:'4'},{id:'named'}]},
    {id:'00000000',config:[{name:'data'}]}]);
  assert.equal(draws.length, 0);
  const width = new Map(sources).set(path, input.replace('.slice(2, 10)', '.slice(2, 8)'));
  assert.match(startupEntryContract(width), /INSERT_ID_DIGITS: usize = 6;/);
  const changed = new Map(sources).set(path, input.replace('if (!entry.id)', 'if (entry.id === undefined)'));
  assert.throws(() => startupEntryContract(changed), /Unsupported/);
});

test('bundle admission and the composed root read their own compatibility policies in source order', () => {
  const boot = 'packages/boot/app-boot/src/';
  const source = [
    declarations(boot + 'profile.ts', ['loadProfileDirectory']),
    declarations(boot + 'profile-compatibility.ts', ['readProfileVersionExemptions']),
    declarations(boot + 'compatibility-preflight.ts', ['prepareProfilePatches','prepareProfileEntries','preflight','patchWarning']),
    'const FILE = {type:"file"};',
    declarations('vendor/include/src/patch.ts', ['applyPatches','PatchIndex','ensureIds','randomId']),
    'const applyEntryPatches = applyPatches;',
  ].join('\n');
  const js = ts.transpileModule(source, { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;
  const patches = [{ insert: [{id:'row',name:'fixture-compat'}] }, { id:'absent', disabled:true }];
  for (const bundles of [[], ['fixture-compat']]) for (const initial of [false, true]) {
    let granted = initial;
    const events = [];
    const ctx = {
      get: name => name === 'profileContext' ? {dir:'/profile'} : undefined,
      logger: {warn(message) { events.push(['patch', message]); granted = !initial; }},
    };
    const manifest = {name:'fixture-compat', dsh:{bundle:{patch:[]}}};
    const context = {
      ctx, patches, structuredClone, join: posix.join, basename: posix.basename, PROFILE_PATCH_FILENAME:'cordis.patch.yml',
      existsSync: () => false, dropRetiredBundles: (_, data) => data,
      readProfileManifest: (_, dir) => dir === '/profile' ? {dsh:{profile:{bundles}}} : manifest,
      readProfileCompatibility() {
        events.push(['read',granted]);
        return {exemptions:{granted},warnings:[granted ? 'granted' : 'revoked']};
      },
      resolveBundleDir: () => '/bundle', assertBundlePlatform() {}, bundlePatchPaths: () => [],
      manifestOf: () => manifest,
      evaluatePluginCompatibility: (_, exemptions) => ({exempted:exemptions.granted}),
      pluginCompatibilityWarning: () => 'incompatible',
      process: {platform:'win32',stderr:{write: message => events.push(['stderr',message])}},
    };
    const result = runInNewContext(js + `
      const loaded=loadProfileDirectory('dsh','/profile','/install',{userLayer:false});
      const rows=prepareProfilePatches(ctx,patches,'file:///profile/','dsh')[0].insert;
      ({layerCount:loaded.layers.length, disabled:rows[0].disabled === true})
    `, context);
    assert.equal(result.layerCount, Number(bundles.length > 0 && initial));
    assert.equal(result.disabled, initial);
    assert.deepEqual(events, [
      ...(bundles.length ? [['read',initial]] : []),
      ['patch','patch: entry "absent" not found'], ['read',!initial],
      ['stderr',initial ? 'revoked\n' : 'granted\n'],
      ...(initial ? [['stderr','dsh: disabling profile plugin row "row": incompatible\n']] : []),
    ]);
  }
});

test('finite profile scalars and mapping keys match the pinned Include parser', async () => {
  const yaml = await import('yaml');
  const path = 'vendor/include/src/index.ts';
  const tree = ts.createSourceFile(path, read('upstream/adapters/' + path), ts.ScriptTarget.Latest, true);
  const declarationsOfTags = ['JsExpr','yamlOptions'].map(name => tree.statements.find(s =>
    ts.isVariableStatement(s) && s.declarationList.declarations.some(d => d.name.text === name)).getText(tree));
  const code = [
    declarations('vendor/loader/src/config/utils.ts', ['isJsExpr']),
    ...declarationsOfTags,
    declarations(path, ['parseEntryYaml','unresolvedAliases']),
  ].join('\n');
  const js = ts.transpileModule(code, { compilerOptions: {target:ts.ScriptTarget.ES2022} }).outputText;
  const parse = runInNewContext(js + '\nparseEntryYaml', {...yaml});
  for (const row of JSON.parse(read('tools/profile-yaml-scalar-cases.json'))) {
    if (row.error) {
      assert.throws(() => parse(row.yaml), undefined, row.yaml);
    } else {
      const value = parse(row.yaml);
      assert.equal(JSON.stringify(value), row.json, row.yaml);
      assert.equal(Object.is(value, -0), row.negativeZero === true, row.yaml);
    }
  }
});
