import assert from 'node:assert/strict';
import {test} from 'node:test';
import {firstPassModule} from './first-pass.mjs';
import {nativePropertyReaders} from './native-property-readers.mjs';

const path='packages/session/example/src/records.ts';
test('a complete source callback observes its original receiver once and returns the observed value or exception',()=>{
  const source=`const names = records.map(r => r.name);
    const at = (v: Data) => (v["\\uD800"] as string);
    class Cache { get state() {return this.state_;} }
    const maybe = (v?: Data) => v?.flag;
    const second = records.map(r => r.name);`;
  const result=nativePropertyReaders(path,source);
  assert.deepEqual(result.readers.map(r=>[r.kind,r.field,r.optional]),[
    ['arrow','name',false],['arrow','\ud800',false],['getter','state_',false],['arrow','flag',true],['arrow','name',false]]);
  assert.equal(new Set(result.readers.map(r=>r.rust)).size,5);
  assert.equal((result.rust.match(/Some\(read\(PropertyKey::Text/g)??[]).length,5);
  assert.equal((result.rust.match(/if receiver.is_null\(\)/g)??[]).length,1);
  assert.match(result.rust,/PropertyKey::Text\(&\[55296\]\)/);
  assert.match(result.rust,/let read = receiver.getter\(\)\?;/);
  assert.deepEqual(result.readers.map(r=>source.slice(r.start,r.end)).slice(0,2),['r => r.name','(v: Data) => (v["\\uD800"] as string)']);
  const entry=firstPassModule({path,track:'runtime'},Buffer.from(source),new Map());
  assert.equal(entry.files.get(result.target),result.rust);
  assert.deepEqual(entry.fragments.find(r=>r.kind==='source-property-reads').sites,result.readers);
});
test('boxed scalar observations, unrelated values, private names, extra evaluation and parameter work stay outside the rule',()=>{
  const source=`const a = (r = init()) => r.name, b = v => other.name, c = v => v[prop], d = async v => v.name,
    e = (v,other) => v.name, f = v => v.a.b, g = v => v.name(), h = ({name}) => name;
    class Key { #key=1; get value() { return this.#key } };`;
  assert.equal(nativePropertyReaders(path,source),undefined);
  assert.equal(nativePropertyReaders(path.replace('packages/session','packages/shell'), 'const read=x=>x.value;'),undefined);
  assert.equal(nativePropertyReaders(path,'const invalid=(r)=>r.'),undefined);
  const consumer=nativePropertyReaders(path,'const read=x=>x.length;');
  assert.match(consumer.rust,/Option<Result<PropertyValue, CallbackException>>/);
});
