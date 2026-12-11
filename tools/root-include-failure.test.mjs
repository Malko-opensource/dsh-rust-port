import assert from 'node:assert/strict';
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';
import test from 'node:test';
import {rootIncludeFailureReference} from './reference-root-include-failure.mjs';

test('the first root read captures only the failed builtin before disposal',async()=>{
  const dir=mkdtempSync(join(tmpdir(),'root [한]~ #'));
  try {
    const cases=JSON.parse(readFileSync(new URL('./root-include-failure-cases.json',import.meta.url)));
    for(const [name,content,stage] of cases){
      const file=join(dir,name+'.yml');
      if(content!==null)writeFileSync(file,content);
      const result=await rootIncludeFailureReference(file);
      assert.equal(result.error,stage?'ConfigFileError':'Error');
      assert.equal(result.path,file);
      assert.equal(result.accepted,true);
      assert.equal(result.stage,stage);
      assert.equal(result.composition.plugins.length,1);
      assert.deepEqual(JSON.parse(JSON.stringify(result.composition)),{
        plugins:[{id:'include',module:'cordis:include',version:'unknown',state:'failed',source:pathToFileURL(dir).href+'/',missing:[]}],
        services:[],omittedPlugins:0,omittedServices:0,
      });
      assert.ok(result.section.startsWith('--- startup composition ---'));
      assert.ok(!result.section.includes('secret'));
      if(!stage)assert.equal(result.message,'config file not found: '+file);
    }
  } finally {rmSync(dir,{force:true,recursive:true});}
});
