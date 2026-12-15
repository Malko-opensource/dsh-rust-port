import assert from 'node:assert/strict';
import {mkdtemp, mkdir, readFile, rm, writeFile} from 'node:fs/promises';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {isDeepStrictEqual} from 'node:util';
import {runInNewContext} from 'node:vm';
import {isMap, isSeq} from 'yaml';
import {profileBootReference} from './reference-config-dump.mjs';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {referenceAtomicFiles} from './reference-version-commands.mjs';
import {editorPath} from './profile-editor.mjs';

async function reference(adapted, files, input) {
  const dir = join(files, 'profile'), home = join(files, 'home');
  await mkdir(dir);
  await mkdir(home);
  const patchPath = join(dir, 'cordis.patch.yml');
  if (input.before !== undefined) await writeFile(patchPath, input.before);
  if (input.home !== undefined) await writeFile(join(home, 'cordis.patch.yml'), input.home);
  const overlayPaths = [];
  if (input.overlay !== undefined) {
    overlayPaths.push(join(files, 'overlay.yml'));
    await writeFile(overlayPaths[0], input.overlay);
  }
  const calls = [], warnings = [], validations = [];
  const fiber = {state:input.inactive ? 0 : 1, resolveConfig(value) {
    validations.push(value);
    if (input.invalid) throw Error('invalid config');
  }};
  const options = {id:'base',name:'probe',config:{label:'current'}};
  const parent = {tree:{ctx:{fiber:{entry:{id:'include'}}}}};
  const initial = {options, parent, fiber}, swapped = {...initial};
  const nested = {options, fiber, parent:{tree:{ctx:{fiber:{entry:{id:'nested'}}}}}};
  const bundle = [{insert:[{id:'base',name:'probe',config:{label:'bundle'}}]}];
  const boot = profileBootReference(adapted, {
    readFile, isMap, isSeq, ...referenceAtomicFiles(adapted),
    Context:{root:Symbol('root')}, FiberState:{ACTIVE:1}, Service:class {},
    // VM and native YAML values use different realm prototypes. The upstream method
    // compares in one realm, including its treatment of missing keys and signed zero.
    isDeepStrictEqual:(a,b) => isDeepStrictEqual(structuredClone(a),structuredClone(b)),
    loadProfileDirectory:(_name,_dir,_anchor,options) => ({
      layers:[{patches:bundle}], patches:options?.userLayer === false ? [] : boot.context.loadOptionalPatches('dsh',patchPath) ?? []
    }),
    async reconcileProfilePatches(_root,_patches,_name,required) {
      calls.push([...required]);
      if (calls.length===2 && input.reject) throw Error('next application failed');
      if (calls.length===3 && input.restoreFails) throw Error('old application failed');
    }
  });
  evaluateDeclarations(adapted, {[editorPath]:['flatten','deleteItem','ConfigEditor']}, boot.context);
  const Editor = runInNewContext('ConfigEditor', boot.context);
  const editor = new Editor({
    profileContext:{dir,patchPath,home,overlayPaths},get:()=>undefined,
    loader:{entries:()=>[input.swapped && calls.length ? swapped : initial,nested]},
    logger:{warn:(message,e)=>warnings.push(message+': '+e.message)}
  });
  let value = null, error = null;
  try {
    switch (input.action) {
      case 'configuration':
        value = editor.configuration().map(({entry,inherited,override,inserted}) => ({id:entry.options.id,inherited,override,inserted}));
        break;
      case 'remove': await editor.remove(initial); break;
      case 'insert': await editor.insert({id:input.id ?? 'added',name:'probe',config:input.next}); break;
      default:
        await editor[input.action](initial, (current,inherited) =>
          input.use === 'current' ? current : input.use === 'inherited' ? inherited : input.next);
    }
  } catch (e) { error = e.message; }
  let text;
  try { text = await readFile(patchPath,'utf8'); }
  catch (e) { if (e.code !== 'ENOENT') throw e; text = null; }
  return JSON.parse(JSON.stringify({value,error,text,calls,warnings,validations}));
}

export async function compareProfileEditors(adapted, run) {
  const initial = '# profile header\n[]\n';
  const override = '- id: base\n  name: probe\n  config:\n    label: old\n';
  const inserted = '- insert:\n    - id: base\n      name: probe\n      config: {}\n';
  const off = '- id: other\n  disabled: true\n';
  const inputs = [
    {action:'configuration',before:initial}, {action:'configuration',before:inserted+override},
    {action:'edit',before:initial,next:{label:'new'}}, {action:'edit',before:override,use:'inherited'},
    {action:'edit',before:override,next:{label:'new'},overlay:override},
    {action:'edit',before:override,next:{label:'new'},reject:true,restoreFails:true},
    {action:'edit',before:initial,next:{value:{__jsExpr:'ctx.test'}}},
    {action:'edit',before:initial,next:{value:{__jsExpr:'literal',also:1}}},
    {action:'edit',before:initial,use:'current',invalid:true},
    {action:'edit',before:initial,use:'current',swapped:true},
    {action:'edit',before:initial,use:'current',inactive:true},
    {action:'editRow',before:initial,use:'current',inactive:true},
    {action:'insert',before:initial,next:{}}, {action:'insert',before:inserted,next:{label:'last'}},
    {action:'insert',before:initial,next:{},id:'base'}, {action:'insert',next:{},reject:true},
    {action:'insert',next:{},home:'- id: added\n  config:\n    label: home\n'},
    {action:'remove',before:override}, {action:'remove',before:'# header\n'+inserted+override},
    {action:'remove',before:off+'# inserted note\n'+inserted+'# override note\n'+override},
    {action:'edit',before:'# header\n'+override,use:'inherited'},
  ];
  const temp = await mkdtemp(join(tmpdir(),'profile-edit-reference-'));
  try {
    const expected = [];
    for (const [i,input] of inputs.entries()) {
      const files = join(temp,String(i));
      await mkdir(files);
      expected.push(await reference(adapted,files,input));
    }
    const actual = run(inputs);
    assert.equal(actual.length, expected.length);
    expected.forEach((value,i)=>assert.deepEqual(actual[i],value,'profile editor case '+i+' '+inputs[i].action));
    return {cases:inputs.length};
  } finally { await rm(temp,{recursive:true,force:true}); }
}

