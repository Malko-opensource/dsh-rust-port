import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdtempSync, readFileSync, rmSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {runInNewContext} from 'node:vm';
import ts from 'typescript';
import {parse} from 'yaml';
import {profileConditionSources, profileConditionTarget, profileConditionContract} from './profile-conditions.mjs';
import {referenceBytes} from './reference-values.mjs';

const read = path => readFileSync(new URL('../'+path, import.meta.url), 'utf8');
const bundles = ['packages/bundle/base/cordis.patch.yml','packages/bundle/web-app/cordis.patch.yml'];
function pinned() {
  const {files} = JSON.parse(read('inventory/all-files.json'));
  return new Map([...profileConditionSources,...bundles].map(path=>[path,referenceBytes({
    path,source:'upstream/adapters/'+path,gitBlob:files.find(row=>row.path===path).blob,
  }).toString()]));
}
function shipped(sources) {
  const selected = [];
  function visit(value) {
    if (!value || typeof value !== 'object') return;
    if (value.disabled?.__jsExpr) selected.push([value.id,value.disabled.__jsExpr]);
    for (const child of Object.values(value)) visit(child);
  }
  for (const path of bundles) visit(parse(sources.get(path),{customTags:[{
    tag:'tag:yaml.org,2002:js',resolve:text=>({__jsExpr:text}),
  }]}));
  return selected;
}
test('Desktop profile conditions replay the pinned owner, scope and ancestor checks', () => {
  const sources = pinned();
  assert.equal(profileConditionContract(sources), read(profileConditionTarget));
  for (const [idx,from,to] of [
    [0,'if (this.options.group) return false','if (this.options.group) return true'],
    [0,'this._resolveDisabled(entry.options)','entry._resolveDisabled(entry.options)'],
    [0,'entry = entry.parent.ctx.fiber.entry','entry = undefined'],
    [1,"typeof value.__jsExpr === 'string'","typeof value.__jsExpr === 'object'"],
    [2,'name: options.profile,','name: options.other,'],
  ]) {
    const path = profileConditionSources[idx], source = sources.get(path);
    assert.ok(source.includes(from));
    assert.throws(()=>profileConditionContract(new Map(sources).set(path,source.replace(from,to))));
  }
  const [,,,path] = profileConditionSources;
  assert.match(profileConditionContract(new Map(sources).set(path,sources.get(path).replace("profile: 'desktop'", "profile: 'fixture'"))), /PROFILE_NAME: &str = "fixture"/);
  const rows = shipped(sources);
  assert.equal(rows.length,12);
  assert.equal(rows.filter(([,expr])=>!expr.includes('process.env')).length,11);
});

function loader(sources) {
  const [owner,utils] = profileConditionSources.map(path=>ts.createSourceFile(path,sources.get(path),ts.ScriptTarget.Latest,true));
  const entry = owner.statements.find(n=>ts.isClassDeclaration(n)&&n.name.text==='Entry');
  const members = entry.members.filter(n=>['disabled','_resolveDisabled','evaluate'].includes(n.name?.getText()));
  const helpers = utils.statements.filter(n => ts.isFunctionDeclaration(n) && n.name.text==='isJsExpr' ||
    ts.isVariableStatement(n) && n.declarationList.declarations.some(d=>d.name.getText()==='evaluate'));
  const js = ts.transpileModule(helpers.map(n=>n.getText().replace(/^export /,'')).join('\n')+
    '\nclass Entry {'+members.map(n=>n.getText()).join('\n')+'}\nglobalThis.LoaderEntry = Entry;', {
    compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None},
  }).outputText;
  return (platform, rows) => {
    const realm = {process:{platform}, rowsJSON:JSON.stringify(rows)};
    runInNewContext(js,realm);
    let current;
    const profile = {name:'desktop'};
    for (const options of runInNewContext('JSON.parse(rowsJSON)', realm)) {
      const entry = new realm.LoaderEntry();
      entry.options = options;
      entry.ctx = {get:name=>name==='profileContext'?profile:undefined};
      entry.parent = {ctx:{fiber:{entry:current}}};
      current = entry;
    }
    return current.disabled;
  };
}

test('Windows compares real Loader disabled results to the native profile readers', {skip:process.platform!=='win32'}, () => {
  const sources = pinned(), original = loader(sources);
  const expressions = [...new Set(shipped(sources).map(([,expr])=>expr).filter(s=>!s.includes('process.env'))),
    "ctx.get('profileContext')?.name === 'desktop'", 'false', 'true',
    '!process.platform === "linux"', "!(process.platform === 'linux')",
    "(ctx.get('profileContext') && process.platform) === 'darwin'",
    "true || false && false", "ctx.get('profileContext') === ctx.get('profileContext')",
  ];
  const rows = expressions.map(__jsExpr=>[{disabled:{__jsExpr}}]);
  rows.push([{}], [{disabled:null}], [{group:true,disabled:true}],
    [{group:true,disabled:true},{group:true,disabled:false}],
    [{group:true,disabled:true},{group:true,disabled:false},{disabled:false}],
    [{group:true,disabled:{__jsExpr:"process.platform === 'win32'"}},{disabled:false}]);
  const cases = ['win32','darwin','linux'].flatMap(platform=>rows.map(rows=>({platform,rows,disabled:original(platform,rows)})));
  const dir = mkdtempSync(join(tmpdir(),'profile-conditions-'));
  try {
    const fixture = join(dir,'cases.json');
    writeFileSync(fixture,JSON.stringify(cases));
    execFileSync('cargo',['test','--locked','--manifest-path','runtime/Cargo.toml','--lib',
      'profile_condition::tests::matches_fixed_loader','--','--ignored','--exact'],{
      cwd:new URL('../',import.meta.url),env:{...process.env,DSH_PROFILE_CONDITION_FIXTURE:fixture},stdio:'pipe',
    });
  } finally { rmSync(dir,{recursive:true,force:true}); }
});
