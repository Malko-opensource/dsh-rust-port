import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import test from 'node:test';
import ts from 'typescript';
import {nativePredicates} from './native-predicates.mjs';

const root = new URL('../',import.meta.url);
const contents = name => readFileSync(new URL(name,root));
function lower(input, options) {
  return nativePredicates(new Map(Object.entries(input)), options);
}
const common = `
export function record(x: unknown): x is Record<string, unknown> {
  return x !== null && typeof x === 'object' && !Array.isArray(x)
}
const kinds = (x: unknown) => x === null || x === undefined || x === '🍒' || x === -0;
export function envelope(raw: unknown) {
  if (typeof raw !== 'object' || raw === null) return false;
  const {kind: tag, items} = raw as {kind?:unknown,items?:unknown};
  return tag === 'rows' && Array.isArray(items) && items.every(it => typeof it === 'string');
}
export function field(x: any) { return x?.payload === 'ok'; }
export function nested(x: any) { return (x?.payload).key === true; }
export function integer(x: unknown) { return Number.isSafeInteger(x) && (x as number) >= -3; }
export function nonempty(x: unknown) { return typeof x === 'string' && x.length > 0 }
export function hasValue(x: any) { return typeof x === 'object' && x !== null && 'value' in x; }
export function notType(x: any) { return typeof x === 'array' || typeof x === 'null' }
`;
test('bound JSON predicate bodies retain laziness, UTF-16, array guards and missing receivers', () => {
  const result = lower({'model.ts':common},{occupied:new Map([['model.ts',new Set(['record'])]])});
  const {functions,rust} = result.modules.get('model.ts');
  assert.deepEqual(functions.map(f => f.name),['kinds','envelope','field','nested','integer','nonempty','hasValue','notType']);
  assert.equal(result.coverage.duplicates,1);
  assert.equal(result.coverage.emitted,8);
  assert.match(rust,/55356, 57170/); // U+1F352
  assert.match(rust,/required_field\(field\(value/);
  assert.match(rust,/every\(slot_\d+, \|item_\d+\|/);
  assert.match(rust,/Ok\(\(kind_in\(value, 0\) \|\| kind_in\(value, 0\)\)\)/);
  assert.ok(functions.every(r=>r.domain.includes('JSON.parse')));
});

test('the checker holds shadowed globals, coercions, prototypes, effects and unsafe short circuits', () => {
  const result = lower({
    'a.ts':`
      const Array = {isArray(_:unknown){return true}};
      export function redefined(x:any) {return Array.isArray(x)}
      export function arg(Number:any) {return Number.isFinite(Number)}
      export function folded(x:any) {return !!x}
      export function chained(x:any) {return x?.a.b === 1}
      export function special(x:any) {return typeof x.toString === 'function'}
      export function unsafe(x:any) {return 'k' in x}
      export function unguarded(x:any) {return x.every((v:any)=>typeof v === 'string')}
      export function callback(x:any) {return Array.isArray(x) && x.every(async v=>true)}
      export function range(x:any) {return x < 5}
      export function helper(x:any) {return Boolean(x) === true}
      export function loose(x:any) {return x == 5}
      export function external(x:any) {return x === Symbol.for('k')}
      export function dynamic(x:any) {return x[x.key] === true}
      export function defaulted(x = 3) {return x === 3}
      export async function delayed(x:any) {return typeof x === 'number'}
      export function effect(x:any) {x.flag = true; return x.flag === true}
      export function shadow(undefined:any) {return undefined === undefined}
      export function remain(x:any) {return x == null}
    `,
    'b.ts':`import {Number as N} from 'pkg'; export function x(v:any){return N.isInteger(v)}`,
    'not-eligible.ts':'export const live = (x:any) => x === 5;',
    'gen.d.ts':'export declare function ambient(x:unknown):boolean;',
  },{eligible:new Set(['a.ts','b.ts','gen.d.ts'])});
  assert.deepEqual([...result.modules.keys()],['a.ts']);
  assert.deepEqual(result.modules.get('a.ts').functions.map(f=>f.name),['remain']);
});

function raws(fn) {
  const values = [undefined, 'null','true','false','0','-0','1','-3','1.25','1e400','9007199254740991','9007199254740992',
    '""','"\\ud800"','"a\\udfff"','"🍒"','[]','[null]','[""]','["a",false]','{}','{"__proto__":true}'];
  // Keep JSON text until each implementation parses it. JSON.stringify of a JS
  // number would turn infinity into null and omit the sign of negative zero.
  const fields = fn.fields;
  for (const v of [...fn.literals,null,true,false,0,1,-1,'',[],['a'],[null],{}]) {
    const json = JSON.stringify(v);
    values.push(json);
    for (const key of fields) values.push('{' + JSON.stringify(key) + ':' + json + '}');
    if (fields.length) values.push(JSON.stringify(Object.fromEntries(fields.map(k => [k,v]))));
  }
  // Mixed fields distinguish a discriminant from the typed payload; nested
  // records and arrays also exercise short-circuiting at different depths.
  const mixed = [...new Set([...fn.literals, 'sample', 1, true, null]), [], ['a'], [{}]];
  for (const outer of fields) for (const inner of fields) {
    if (outer === inner) continue;
    for (const v of mixed) {
      values.push(JSON.stringify({[outer]:{[inner]:v}}));
      values.push(JSON.stringify({[outer]:[{[inner]:v}]}));
      for (const peer of mixed) {
        const data = Object.fromEntries(fields.map(k=>[k,'sample']));
        data[outer] = v;
        data[inner] = peer;
        values.push(JSON.stringify(data));
      }
    }
  }
  return [...new Set(values)];
}
function original(fn, file) {
  let found;
  function visit(n) {
    if ((ts.isFunctionDeclaration(n)||ts.isArrowFunction(n)||ts.isFunctionExpression(n)) && n.getStart(file)===fn.start) found=n;
    else ts.forEachChild(n,visit);
  }
  visit(file);
  assert.ok(found,fn.name);
  const body = found.body.getText(file);
  // Only the selected declaration runs; the original module's top-level
  // initialization and any unrelated service imports are outside the predicate.
  const program = 'function predicate(' + fn.param + ') ' +
    (ts.isBlock(found.body) ? body : '{ return (' + body + '); }');
  const js = ts.transpileModule(program,{compilerOptions:{target:ts.ScriptTarget.ESNext}}).outputText;
  return new Function('"use strict";\n' + js + '\nreturn predicate;')();
}

test('Windows compares every emitted declaration with its pinned JS body and the registered Rust symbol', {
  skip:process.platform !== 'win32', timeout:600000,
}, () => {
  const {predicateModules:rows} = JSON.parse(contents('upstream/translated.json'));
  assert.ok(rows.length);
  const arms = [], cases = [], expected = [];
  const predicateNames = [];
  for (const row of rows) {
    const raw = contents(row.source);
    assert.equal(createHash('sha1').update('blob '+raw.length+'\0').update(raw).digest('hex'),row.gitBlob,row.path);
    const file = ts.createSourceFile(row.path,raw.toString(),ts.ScriptTarget.Latest,true);
    for (const fn of row.functions) {
      const idx = arms.length, predicate = original(fn,file);
      predicateNames.push(row.path+'#'+fn.name);
      assert.match(fn.symbol,/^f_[A-Za-z_][A-Za-z0-9_]*$/);
      assert.match(row.module,/^\w+$/);
      arms.push(idx + ' => ported_runtime::native_predicates::'+row.module+'::'+fn.symbol+'(value),');
      for (const text of raws(fn)) {
        cases.push({idx,raw:text});
        try { expected.push(['ok',text === undefined ? predicate() : predicate(JSON.parse(text))]); }
        catch (error) { expected.push([error.name,error.message]); }
      }
    }
  }
  const dir = mkdtempSync(join(tmpdir(),'native-predicates-'));
  try {
    mkdirSync(join(dir,'src'));
    const runtime = new URL('../runtime/',import.meta.url);
    // Cargo accepts forward slashes. fileURLToPath additionally handles UNC
    // volumes and removes the URL's leading slash before a Windows drive.
    writeFileSync(join(dir,'Cargo.toml'),
      '[package]\nname="native-predicate-comparison"\nversion="0.0.0"\nedition="2021"\n[dependencies]\n'+
      'ported-runtime={path='+JSON.stringify(fileURLToPath(runtime).replaceAll('\\','/'))+'}\nserde_json="1"\n');
    writeFileSync(join(dir,'src/main.rs'),`
use std::io::{self, Read};
use ported_runtime::wire_json::WireJson;
fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let cases: Vec<serde_json::Value> = serde_json::from_str(&input).unwrap();
    let answers: Vec<_> = cases.iter().map(|case| {
        let json = case["raw"].as_str().map(|s| serde_json::from_str::<WireJson>(s).unwrap());
        let value = json.as_ref().map(WireJson::root);
        let answer = match case["idx"].as_u64().unwrap() {
            ${arms.join('\n            ')}
            _ => unreachable!(),
        };
        match answer {
            Ok(result) => serde_json::json!(["ok", result]),
            Err(error) => serde_json::json!(["TypeError", error.to_string()]),
        }
    }).collect();
    println!("{}", serde_json::to_string(&answers).unwrap());
}`);
    const run = spawnSync('cargo',['run','--offline','--quiet'],{cwd:dir,input:JSON.stringify(cases),encoding:'utf8',
      env:{...process.env,CARGO_TARGET_DIR:process.env.CARGO_TARGET_DIR ?? fileURLToPath(new URL('target/',runtime))},
      maxBuffer:32*1024*1024,timeout:560000});
    assert.equal(run.status,0,run.error?.message ?? run.stderr);
    const observed = JSON.parse(run.stdout);
    assert.equal(observed.length,cases.length);
    for (let i=0;i<cases.length;i++)
      assert.deepEqual(observed[i],expected[i],predicateNames[cases[i].idx]+' input '+(cases[i].raw ?? '<omitted>'));
  } finally { rmSync(dir,{recursive:true,force:true}); }
});
