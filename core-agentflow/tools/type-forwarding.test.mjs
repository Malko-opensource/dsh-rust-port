import test from 'node:test';
import assert from 'node:assert/strict';
import {wireCatalog,wireModuleId} from './wire-catalog.mjs';

test('session event augmentations link payloads under their original owner', () => {
  const owner = 'packages/core/session/src/types.ts';
  const feature = 'packages/feature/src/events.ts';
  const second = 'packages/feature/src/extra.ts';
  const wrong = 'packages/feature/src/other.ts';
  const sources = new Map(Object.entries({
    [owner]: 'export interface SessionEventMap { "base/event": { count: number } }',
    [wrong]: 'export interface SessionEventMap {}',
    [feature]: `
      import type {} from "../../core/session/src/types.ts";
      interface Payload { readonly label: string; count?: number }
      declare module "../../core/session/src/types.ts" {
        interface SessionEventMap {
          "feature/ready": Payload;
          "feature/conflict": { label: string };
          "base/event": { count: number };
          "feature/optional"?: string;
        }
      }
      declare module "./other.ts" {
        interface SessionEventMap { "wrong/map": string }
      }
    `,
    [second]: `
      export {};
      declare module "../../core/session/src/types.ts" {
        interface SessionEventMap { "feature/conflict": { label: number } }
      }
    `,
  }));
  const catalog = wireCatalog(sources.keys(), sources, new Map(), []);
  const row = catalog.get(feature);
  assert.deepEqual(row.events.map(entry => entry.event), ['feature/ready']);
  assert.deepEqual(row.types, []);
  assert.equal(row.whole, false);
  assert.match(row.code, /pub type T_SessionEvent_\w+ = T_Payload/);
  assert.match(row.code, /pub f_label: WireText/);
  assert.match(row.code, /SessionEventInput::from_payload/);
  assert.equal(catalog.get(second)?.events, undefined);
});

test('indexed event payloads resolve in the declaring source without importing the merged map', () => {
  const owner = 'packages/core/session/src/types.ts';
  const feature = 'packages/feature/src/events.ts';
  const consumer = 'packages/feature/src/consumer.ts';
  const sources = new Map(Object.entries({
    [owner]: `
      type Id = "fixed";
      export interface SessionEventMap {
        "base/call": { context: { id: Id; optional?: string } };
      }
    `,
    [feature]: `
      import type {} from "../../core/session/src/types.ts";
      type Id = "feature";
      declare module "../../core/session/src/types.ts" {
        interface SessionEventMap { "feature/call": { id: Id }; }
      }
    `,
    [consumer]: `
      import type {SessionEventMap as Events} from "../../core/session/src/types.ts";
      type Id = "consumer";
      export interface Calls {
        base: Events["base/call"]["context"]["id"];
        feature: Events["feature/call"]["id"];
      }
      export type Optional = Events["base/call"]["context"]["optional"];
      export type Unknown = Events["unknown"]["id"];
    `,
  }));
  const result = wireCatalog(sources.keys(), sources, new Map(), []);
  assert.deepEqual(result.get(consumer).types, ['Calls']);
  assert.equal(result.get(consumer).whole, false);
  const base = result.get(owner);
  assert.equal(base.indices.size, 1);
  assert.match(base.code, /T_Id, V0 => "fixed"/);
  const added = result.get(feature);
  assert.equal(added.indices.size, 1);
  assert.match(added.code, /T_Id, V0 => "feature"/);
  assert.match(result.get(consumer).code, new RegExp(
    'pub f_base: crate::wire_records::' + wireModuleId(owner) + '::T_SessionEventField_'
  ));
  assert.match(result.get(consumer).code, new RegExp(
    'pub f_feature: crate::wire_records::' + wireModuleId(feature) + '::T_SessionEventField_'
  ));
});

test('mixed modules retain named type reexports without claiming runtime initialization',()=>{
  const sources = new Map(Object.entries({
    'row.ts':'export interface Row { id:string }',
    'mixed.ts':"export type {Row as Item} from './row'; export function start() { run() }",
    'alias.ts':"import type {Item as Input} from './mixed'; export type {Input as Result};",
    'local.ts':"export interface Own { ok:boolean } export type {Row as Other} from './row';",
    'partial.ts':"export {type Row as Proven, missing as Unresolved} from './row';",
    'conflict.ts':"export type {Row as Dup} from './row'; export {missing as Dup} from './elsewhere';",
    'unresolved.ts':"export type {Unknown} from './row';",
  }));
  const result = wireCatalog([...sources.keys()].reverse(),sources,new Map(),[]);
  for (const [path,name] of [['mixed.ts','Item'],['alias.ts','Result'],['local.ts','Other'],['partial.ts','Proven']]) {
    assert.ok(result.get(path).code.includes('pub use crate::wire_records::'+wireModuleId('row.ts')+'::T_Row as T_'+name+';'));
  }
  assert.equal(result.get('mixed.ts').whole,false);
  assert.equal(result.get('partial.ts').whole,false);
  assert.equal(result.get('alias.ts').whole,true);
  assert.equal(result.get('local.ts').whole,true);
  assert.deepEqual(result.get('local.ts').types.sort(),['Other','Own']);
  assert.equal(result.has('conflict.ts'),false);
  assert.equal(result.has('unresolved.ts'),false);
});
