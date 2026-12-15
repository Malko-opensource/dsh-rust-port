import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {posix} from 'node:path';
import test from 'node:test';
import {explicitLocaleDictionaries} from './product-json-inputs.mjs';
import {resourceEvidence} from './resource-evidence.mjs';
import {metadataReference} from './reference-metadata.mjs';

const dir='packages/runtime/sample', name='@sample/plugin';
const files=(...names)=>new Map(names.map((file,index)=>[dir+'/'+file,Buffer.from(JSON.stringify({meta:{title:String(index)}}))]));
const dictionaries=(exports,source)=>explicitLocaleDictionaries(dir,{name,exports},source);
test('an explicit export uses each public filename in the directory of the resolved English dictionary',()=>{
  const source=files('locale/sub/en.json','locale/sub/fr-CA.json','locale/other/en.json','fixtures/en.json');
  const exports={'./feature/locale/en.json':'./locale/sub/en.json','./feature/locale/fr-CA.json':'./locale/sub/fr-CA.json'};
  assert.deepEqual(dictionaries(exports,source),[{specifier:name+'/feature',english:dir+'/locale/sub/en.json',entries:[
    {language:'en',path:dir+'/locale/sub/en.json'},{language:'fr-ca',path:dir+'/locale/sub/fr-CA.json'}]}]);
  assert.deepEqual(dictionaries({'./locale/fr.json':'./locale/fr.json'},source),[]);
  assert.deepEqual(dictionaries({'./locale/*.json':'./locale/*.json'},source),[]);
});
test('an explicit override wins over matching export patterns; private or moved dictionaries cannot enter the image',()=>{
  const source=files('locale/en.json','locale/fr.json','locale/else/fr.json');
  const pattern={'./locale/*.json':'./locale/*.json','./*':'./not-used/*'};
  assert.equal(dictionaries({...pattern,'./locale/fr.json':'./locale/en.json'},source)[0].entries[1].path,dir+'/locale/en.json');
  assert.throws(()=>dictionaries({'./locale/en.json':'./locale/en.json'},source),/Missing published dictionary/);
  assert.throws(()=>dictionaries({...pattern,'./locale/fr.json':'./locale/else/fr.json'},source),/outside the English locale directory/);
  assert.throws(()=>dictionaries({...pattern,'./locale/fr.json':null},source),/Missing published dictionary/);
});
test('ambiguous language IDs, unsupported targets, a partial directory inventory and invalid JSON stay out',()=>{
  const en={'./locale/en.json':'./locale/en.json'},source=files('locale/en.json');
  assert.throws(()=>dictionaries({...en,'./locale/EN.json':'./locale/EN.json'},files('locale/en.json','locale/EN.json')),/duplicate locale/);
  assert.throws(()=>dictionaries(en,files('locale/en.json','locale/bad_language.json')),/Invalid or duplicate/);
  assert.throws(()=>dictionaries({'./locale/en.json':'../other/en.json'},source),/Unproved local package export/);
  assert.throws(()=>dictionaries({'./locale/en.json':{import:'./locale/en.json'}},source),/Unproved local package export/);
  assert.throws(()=>dictionaries({'./locale/en.json':'./other/en.json'},files('other/en.json')),/Missing complete source locale directory/);
  assert.throws(()=>dictionaries(en,new Map([[dir+'/locale/en.json',Buffer.from('{')]])),SyntaxError);
});

const packages=['authentication-desktop','authentication-token'];
const languages=['de','en','es','fr','ja','pt','ru','zh'];
const json=file=>JSON.parse(readFileSync(new URL('../'+file,import.meta.url)));
function pinnedInputs() {
  const t=json('upstream/translated.json'),index=json(t.resources.index),inventory=json('inventory/all-files.json');
  const originals=new Map(inventory.files.map(r=>[r.path,r]));
  const image=resourceEvidence(t.resources),selected=new Map(), expected={};
  for (const id of packages) {
    const spec='@deepseek-ai/dsh-host-'+id,location='packages/host/'+id,manifest=location+'/package.json';
    assert.equal(originals.get(manifest).status,'review');
    assert.ok(index.packages[spec].installed);
    const pkg=JSON.parse(image.get(manifest).data);
    selected.set(manifest,image.get(manifest));
    const paths=[...originals.keys()].filter(path=>posix.dirname(path)===location+'/locale'&&path.endsWith('.json')).sort();
    assert.equal(paths.length,languages.length);
    const known=new Map(),title={},description={};
    for(const p of paths) {
      const row=originals.get(p),asset=image.get(p),lang=posix.basename(p,'.json');
      assert.equal(row.status,'retained-in-product',p);
      assert.equal(asset?.kind,'locale',p);
      assert.equal(index.locales[spec]?.[lang],p);
      const digest=createHash('sha1').update('blob '+asset.data.length+'\0').update(asset.data).digest('hex');
      assert.equal(digest,row.blob,p);
      const meta=JSON.parse(asset.data).meta;
      assert.ok(meta.title.trim()&&meta.description.trim());
      title[lang]=meta.title;description[lang]=meta.description;
      known.set(p,asset.data);selected.set(p,asset);
    }
    const [group]=explicitLocaleDictionaries(location,pkg,known);
    assert.deepEqual(group.entries.map(e=>e.language),languages);
    assert.equal(group.specifier,spec);
    expected[spec]={title,description};
  }
  return {selected,expected,adapter:t.adapted.find(r=>r.path==='packages/boot/app-boot/src/package-meta.ts')};
}
test('the packaged catalog agrees with the original metadata reader for all 16 git-verified dictionaries',async()=>{
  const {expected,selected,adapter}=pinnedInputs();
  const original=await metadataReference(selected,adapter);
  for(const spec of Object.keys(expected))assert.deepEqual(original[spec],expected[spec],spec);
  assert.equal(expected['@deepseek-ai/dsh-host-authentication-desktop'].title.en,'Desktop authentication');
  assert.equal(expected['@deepseek-ai/dsh-host-authentication-token'].title.zh,'Token 认证');
});
test('Windows compares the public Rust package metadata API with the original resolver for both installed owners',{
  skip:process.platform!=='win32',timeout:600000,
},async()=>{
  const {selected,expected,adapter}=pinnedInputs();
  const original=await metadataReference(selected,adapter);
  const specs=Object.keys(expected);
  const actual=spawnSync('cargo',['run','--offline','--quiet','--locked','--manifest-path','runtime/Cargo.toml','--example','read_plugin_meta'],{
    cwd:new URL('../',import.meta.url),input:JSON.stringify(specs),encoding:'utf8',timeout:550000,maxBuffer:4*1024*1024,
  });
  assert.equal(actual.status,0,actual.error?.message??actual.stderr);
  const rust=JSON.parse(actual.stdout);
  for(const spec of specs) {
    assert.deepEqual(original[spec],expected[spec],spec);
    assert.deepEqual(rust[spec],original[spec],spec);
  }
});
