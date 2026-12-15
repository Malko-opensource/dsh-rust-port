import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import ts from 'typescript';
import {schemaCompiler} from './native-json-schema-language.mjs';
import {nativeJsonSchemaInput} from './native-json-schema.mjs';
import {projectionReference} from './reference-projection-views.mjs';
import {compareNativeJsonSchemas} from './native-json-schema-parity.mjs';

function expression(source,expression) {
  const file=ts.createSourceFile('fixture.ts',"import {z as v} from 'zod';\n"+source,ts.ScriptTarget.Latest,true);
  const compiler=schemaCompiler(file);
  const target=[...compiler.locals].find(([d])=>d.name.text===expression);
  return target&&!compiler.changed.has(target[0])?compiler.compile(target[1]):undefined;
}
test('literal schemas use ordered fields, the original import, and earlier immutable bindings',()=>{
  const s="const a=v.string().min(2); const b=v.object({optional:a.exactOptional(), values:v.array(v.enum(['ok','failed']))}).strict();";
  assert.equal(expression(s,'b'),'Schema::StrictObject(&[("optional", Schema::Text(2), true), ("values", Schema::Array(&Schema::Enum(&["ok", "failed"])), false)])');
  assert.equal(expression("const b=v.union([v.boolean(),v.literal(true),v.number().int().nonnegative()]);",'b'),
    'Schema::Union(&[Schema::Bool, Schema::LiteralBool(true), Schema::NonnegativeInteger])');
});
test('unsupported transformations and mutable or open shape owners remain partial',()=>{
  for(const source of [
    'const b=v.object({field:external()})','const b=v.object({[external]:v.string()})',
    'const b=v.object({constructor:v.string()})','const b=v.object({...shape})',
    "const b=v.object({key:v.string(),key:v.number()})",'const b=v.string().regex(/x/)',
    'const b=v.number().transform(fn)','const b=v.number().refine(check)',
    'const b=v.object({x:v.string()}).catchall(v.unknown())','const b=v.record(v.string(),v.unknown())',
    'const b=a;const a=v.string()','let a=v.string(); const b=a','const a=v.string();a.parse=other;const b=a',
    "const a=v.object({x:v.string()}); mutate(a.shape); const b=a",'const b=v.string(); v.string=other',
    'const a=v.string(); const alias=a; mutate(alias); const b=a',
    'const a=v.string(); (a as any).parse=other; const b=a',
    'const b=v.looseObject({x:v.string()})','const b=v.string().default("x")',
  ])assert.equal(expression(source,'b'),undefined,source);
  const file=ts.createSourceFile('shadow.ts',"import {z} from 'zod';function f(z){return z.string()}",ts.ScriptTarget.Latest,true);
  assert.equal(schemaCompiler(file).compile(file.statements[1].body.statements[0].expression),undefined);
});
test('the selected packages include plain response parsing and profile projection data',()=>{
  assert.ok(nativeJsonSchemaInput('packages/experimental/text-to-speech-deepseek/src/request.ts'));
  assert.ok(nativeJsonSchemaInput('packages/session-query/session-query/src/list-metadata.ts'));
  assert.equal(nativeJsonSchemaInput('unrelated/src/index.ts'),false);
});
test('the original cold checkpoint contracts strip unknown fields and retain exact nullable/optional distinctions',()=>{
  const translated=JSON.parse(readFileSync(new URL('../upstream/translated.json',import.meta.url)));
  const {definitions}=projectionReference(translated.adapted);
  const schemas=new Map(definitions.map(d=>[d.key,d.stateSchema]));
  const run=(key,input)=>schemas.get(key).safeParse(input);
  assert.equal(run('title','').success,false);
  assert.equal(run('title','\ud800').data,'\ud800');
  assert.equal(run('agentPreset',null).data,null);
  assert.equal(run('sessionListMetadata',{blank:false}).success,false);
  assert.deepEqual(JSON.parse(JSON.stringify(run('sessionListMetadata',{blank:true,lastPromptAt:null,extra:3}).data)),
    {blank:true,lastPromptAt:null});
  assert.equal(run('modelSelection',{lastUsed:null,pending:{provider:'p',model:'m',reasoningEffort:null}}).success,false);
  assert.equal(run('modelSelection',{lastUsed:null,pending:[]}).success,false);
  const input=JSON.parse('{"lastUsed":null,"unknown":true,"pending":{"provider":"p","model":"m","__proto__":{"admin":true}}}');
  assert.deepEqual(JSON.parse(JSON.stringify(run('modelSelection',input).data)),{lastUsed:null,pending:{provider:'p',model:'m'}});
});
test('Windows compares successful projections, rejection, UTF-16, number boundaries and post-transport speech responses',{
  skip:process.platform!=='win32',timeout:600_000,
},async()=>{
  const translated=JSON.parse(readFileSync(new URL('../upstream/translated.json',import.meta.url)));
  const result=await compareNativeJsonSchemas(translated.nativeJsonSchemaRows,cases=>{
    const run=spawnSync('cargo',['run','--quiet','--locked','--offline','--manifest-path','runtime/Cargo.toml','--example','native_json_schema'],{
      cwd:new URL('../',import.meta.url),input:JSON.stringify(cases),encoding:'utf8',timeout:550_000,maxBuffer:8*1024*1024});
    assert.equal(run.status,0,run.error?.message??run.stderr);
    return JSON.parse(run.stdout);
  });
  assert.ok(result.schemas>0&&result.speech>0);
});
