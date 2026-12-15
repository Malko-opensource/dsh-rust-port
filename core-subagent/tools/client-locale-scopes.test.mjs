import test from 'node:test';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {root} from './convert.mjs';
import {referenceBytes} from './reference-values.mjs';
import {resourceEvidence} from './resource-evidence.mjs';
import {referenceProjectRoutes} from './project-type-inputs.mjs';
import {projectLocaleScopes,includeProjectLocales} from './client-locale-scopes.mjs';
import {componentTypeFragment} from './component-type-fragments.mjs';
import {slotOwner,localeOwner} from './locale-namespaces.mjs';

const pub='@deepseek-ai/dsh-client-ui-slots/client',original='export interface LocaleNamespaceMap {} export type PropsLocale<N> = N;';
const hash=s=>createHash('sha256').update(s).digest('hex');
const consumer='packages/client/sample/src/client/read.ts',dictionary='packages/client/sample/src/client/dict.ts';
const registration={path:dictionary,target:'app/src/ported/sample/dict.locale.d.ts',names:['words']};
function fixture(declaration,alter){
  const row=(path,fields)=>({path,project:'packages/client/sample/tsconfig.json',configBlob:'c',sourceBlob:path,...fields});
  const project=new Map([[slotOwner,row(slotOwner,{emittedPaths:['lib/types/slots.d.ts'],declaration:original})],
    [consumer,row(consumer,{declaration,externalScopes:{[pub]:{internal:'lib/types/slots.d.ts',declarationHash:hash(original)},'./dict.ts':{internal:dictionary}}})],
    [dictionary,row(dictionary,{declaration:'export declare const NS = "words";'})]]);
  alter?.(project);
  return projectLocaleScopes(project,[registration]);
}
test('an original project can retain its own typed namespace through a proven literal or typeof alias',()=>{
  const prefix='import type {PropsLocale as Call} from "'+pub+'"; import type {NS as ID} from "./dict.ts"; ';
  const direct=prefix+'export type T = Call<"words">["t"];';
  const typed=prefix+'export type T = Call<typeof ID>["t"];';
  const selected=[{...registration,names:['words']}];
  assert.deepEqual(fixture(direct)(consumer),selected);
  assert.deepEqual(fixture(typed)(consumer),selected);
  assert.match(includeProjectLocales('app/src/client-modules/s.ts',direct,selected),/"words": import\(.+\)\.LocaleNamespaceMap\["words"\]/);
  for(const set of [rows=>rows.get(dictionary).configBlob='other',
    rows=>rows.get(consumer).externalScopes[pub].declarationHash='different',
    rows=>delete rows.get(consumer).externalScopes['./dict.ts'],
    rows=>rows.get(dictionary).declaration='export declare const NS: string;']){
    assert.deepEqual(fixture(typed,set)(consumer),[]);
  }
  assert.deepEqual(fixture(prefix+'export type T<Call> = Call<"words">;')(consumer),[]);
  assert.deepEqual(fixture(prefix+'export type T = Call<"unregistered">;')(consumer),[]);
});
test('pinned shortcut consumers load only published dictionaries from their source compiler scope',()=>{
  const m=JSON.parse(readFileSync(join(root,'upstream/translated.json')));
  const projects=referenceProjectRoutes(root,m,resourceEvidence(m.resources)).projects;
  const scope=projectLocaleScopes(projects,m.localeGraph.owners);
  const path='packages/client/ui-shortcuts/src/client/feedback.ts';
  assert.deepEqual(scope(path).map(row=>[row.path,...row.names]),[
    [localeOwner,'common'],['packages/client/ui-shortcuts/src/client/index.ts','shortcuts']]);
  for(const row of scope(path)){
    const proof=m.localeGraph.inputs.find(p=>p.path===row.path);
    assert.equal(hash(referenceBytes(proof)),hash(readFileSync(join(root,proof.source))));
    assert.ok(m.localeGraph.targets.includes(row.target));
  }
});
test('component DTO imports can omit an original declaration-only literal value without admitting a typeof query',()=>{
  const code='export declare const LIMIT = 16; export interface Row { text: string }; export declare function Show(p:Row): import("react").JSX.Element;';
  const project={declaration:code.replace('};','}'),externalScopes:{react:{target:null,effects:[]}}};
  assert.equal(componentTypeFragment('Card.tsx',project,()=>undefined),undefined);
  const result=componentTypeFragment('Card.tsx',project,()=>undefined,{literalConstants:true});
  assert.deepEqual(result.proof.names,['Row']);assert.deepEqual(result.proof.removed,['LIMIT','Show']);
  assert.doesNotMatch(result.declaration,/LIMIT|Show/);
  assert.equal(componentTypeFragment('Card.tsx',{...project,declaration:project.declaration.replace('text: string','text: typeof LIMIT')},()=>undefined,{literalConstants:true}),undefined);
  assert.equal(componentTypeFragment('Card.tsx',{...project,declaration:project.declaration.replace('16','external()')},()=>undefined,{literalConstants:true}),undefined);
});
