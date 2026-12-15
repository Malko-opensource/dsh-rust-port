import test from 'node:test';
import assert from 'node:assert/strict';
import {scalarFunctions} from './scalar-functions.mjs';

const path='packages/client/example/src/parts.ts';
test('UTF-16 split locals can be counted, tested and transformed without exposing an external Array ABI',()=>{
  const src=[
    'export function check(value:string):boolean{',
    ' const parts=value.split(".");',
    ' return parts.length===4 && parts[0]==="127" && parts.every(part=>/^\\d{1,3}$/.test(part)&&Number(part)<=255);',
    '}',
    'export function mark(s:string):string{return s.split("").filter(x=>x!=="").map(x=>x+x).join("-")}',
    'export function has(s:string):boolean{return s.split("/").some(v=>v.startsWith("."))}',
  ].join('\n');
  const model=scalarFunctions(path,src);
  assert.ok(model.whole);assert.deepEqual(model.functions.map(f=>f.name),['check','mark','has']);
  assert.match(model.code,/get\(0\)\.is_some_and/);
  assert.match(model.code,/\.iter\(\)\.all\(\|piece_part\|.*\.test\(piece_part\.as_slice\(\)\).*&&.*number_from_units\(piece_part\.as_slice\(\)\)/);
  assert.match(model.code,/\.cloned\(\)\.collect::<Vec<Vec<u16>>>\(\).*\.map\(\|piece_x\|/);
  for(const extra of [
    'export function changed(s:string){let a=s.split(".");return a.length}',
    'export function leaked(s:string){return s.split(".")}',
    'export function equal(s:string){const a=s.split(".");return a===a}',
    'export function capture(s:string){const a=s.split(".");return a.every(x=>external(x))}',
    'export function replaced(s:string){const a=s.split(".");return a.every((Number)=>Number("1")>0)}',
    'export function alias(s:string){const a=s.split("."),b=a;return b.length}',
  ]){
    assert.equal(scalarFunctions(path,extra),undefined,extra);
  }
});
