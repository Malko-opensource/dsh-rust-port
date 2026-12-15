import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {mkdtempSync, readFileSync, rmSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import test from 'node:test';
import {runInNewContext} from 'node:vm';
import ts from 'typescript';
import {desktopWindowContract, instancePath, platformPath, primaryPath} from './desktop-window.mjs';
import {referenceBytes} from './reference-values.mjs';

const read = name => readFileSync(new URL('../' + name, import.meta.url), 'utf8');
const target = 'desktop/src/shell_window_contract.rs';
function pinned() {
  const {files} = JSON.parse(read('inventory/all-files.json'));
  return new Map([primaryPath, instancePath, platformPath].map(path => [path, referenceBytes({
    path, source: 'upstream/adapters/' + path, gitBlob: files.find(row => row.path === path).blob,
  }).toString()]));
}

test('the first workspace focus rule is derived from the pinned owner, visibility and welcome transitions', () => {
  const original = pinned();
  assert.equal(desktopWindowContract(original).rust, read(target));
  const main = original.get(primaryPath);
  const replace = (from, to) => {
    assert.ok(main.includes(from), from);
    return desktopWindowContract(new Map(original).set(primaryPath, main.replace(from, to))).rust;
  };
  assert.match(replace("includes('--updated')", "includes('--sample-restart')"), /OsStr::new\("--sample-restart"\)/);
  for (const [from,to] of [
    ["process.argv.includes('--updated')", "process.argv.some(value => value.includes('--updated'))"],
    ['if (raiseAfterUpdate) {', 'if (activate && raiseAfterUpdate) {'],
    ['window.moveTop()\n      window.focus()', 'window.focus()\n      window.moveTop()'],
    ['window.moveTop()', 'window.setAlwaysOnTop(true)'],
    ['raiseAfterUpdate = false\n      await showWelcome()', 'await showWelcome()\n      raiseAfterUpdate = false'],
    ['if (activate) window.show()\n    else window.showInactive()', 'window.show()'],
    ['if (isQuitting() || recovery.active || window.isDestroyed()) return',
      'if (isQuitting() || recovery.active) return'],
    ['let openingWelcome:', 'raiseAfterUpdate = true\n  let openingWelcome:'],
  ]) assert.throws(() => replace(from, to), /window|installer/i, from);
});

const cases = [
  ['win32', ['--updated'], ['workspace', 'workspace']],
  ['win32', [], ['workspace', 'workspace']],
  ['darwin', ['--updated'], ['workspace']],
  ['linux', ['--updated'], ['workspace']],
  ['win32', ['--updated=true', '--UPDATED', 'a--updated'], ['workspace']],
  ['win32', ['other', '--updated', '--updated'], ['workspace', 'workspace']],
  ['win32', ['--updated'], ['welcome', 'workspace', 'workspace']],
  ['win32', ['--updated'], ['welcome', 'inactive', 'workspace']],
  ['win32', [], ['welcome', 'workspace']],
];

async function reference(source, [platform, args, steps]) {
  const file = ts.createSourceFile(primaryPath, source, ts.ScriptTarget.Latest, true);
  const main = file.statements.find(n => ts.isFunctionDeclaration(n) && n.name?.text === 'main');
  function decl(name) {
    return main.body.statements.find(n => ts.isVariableStatement(n) &&
      n.declarationList.declarations.some(d => d.name.getText(file) === name));
  }
  const initial = decl('openInitialWindow').declarationList.declarations[0].initializer;
  const code = ts.transpileModule([
    decl('raiseAfterUpdate').getText(file),
    decl('enterWorkspace').getText(file),
    'globalThis.select = async () => {' + initial.body.statements.at(-1).getText(file) + '}',
    'globalThis.enter = enterWorkspace',
  ].join('\n'), {compilerOptions:{target:ts.ScriptTarget.ES2022, module:ts.ModuleKind.None}}).outputText;
  const events = [];
  const ctx = {
    process: {platform, argv:['desktop', ...args]}, development:false, quitting:false,
    isQuitting:() => false, recovery:{active:false}, applicationUrl:'app', navigateMain:async () => {},
    mainWindow: {isDestroyed:() => false, setBackgroundColor() {},
      show:() => events.push('show'), showInactive:() => events.push('inactive'),
      moveTop:() => events.push('moveTop'), focus:() => events.push('focus')},
    chromeFallbackFill:() => '', enteredWorkspace:false, refreshApplicationMenu() {},
    welcomeWindow:undefined, state:{}, needsWelcome:() => true, showWelcome:async () => events.push('welcome'),
  };
  runInNewContext(code, ctx);
  for (const step of steps) {
    if (step === 'welcome') await ctx.select();
    else await ctx.enter({activate:step !== 'inactive'});
  }
  return events.join(',');
}

test('Windows native one-shot actions agree with the pinned Electron workspace and welcome branches', {
  skip: process.platform !== 'win32',
}, async () => {
  const dir = mkdtempSync(join(tmpdir(), 'desktop-focus-'));
  try {
    const main = pinned().get(primaryPath);
    const want = await Promise.all(cases.map(c => reference(main, c)));
    const programs = cases.map(([platform,args,steps]) => `{
      let args: &[&str] = &[${args.map(x => JSON.stringify(x)).join(',')}];
      let launch = restart_focus::Launch::new(${JSON.stringify(platform)}, args);
      let events = std::cell::RefCell::new(Vec::new());
      ${steps.map(s => s === 'welcome' ? 'launch.choose_welcome(); events.borrow_mut().push("welcome");' :
        `events.borrow_mut().push("${s === 'inactive' ? 'inactive' : 'show'}");
         launch.after_show(|| events.borrow_mut().push("moveTop"), || events.borrow_mut().push("focus"));`).join('\n')}
      println!("{}", events.into_inner().join(","));
    }`).join('\n');
    const probe = join(dir, 'probe.rs'), exe = join(dir, 'probe.exe');
    writeFileSync(probe, read(target) + '\nfn main() {\n' + programs + '\n}\n');
    execFileSync('rustc', ['--edition=2021', '-Awarnings', probe, '-o', exe]);
    const got = execFileSync(exe, [], {encoding:'utf8'}).trimEnd().split(/\r?\n/);
    assert.deepEqual(got, want);
  } finally { rmSync(dir, {recursive:true, force:true}); }
});
