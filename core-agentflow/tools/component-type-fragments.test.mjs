import test from 'node:test';
import assert from 'node:assert/strict';
import ts from 'typescript';
import {posix} from 'node:path';
import {root} from './convert.mjs';
import {componentTypeFragment,acceptsComponentFragment} from './component-type-fragments.mjs';
import {clientSurfaceLinks} from './client-surface-links.mjs';

const file='Card.tsx';
const declaration='export interface CardProps { text:string }\nexport declare function Card(p:CardProps): import("react").JSX.Element;';
const scopes={react:{effects:['scope'],target:['@types/react'],graph:'source-hash'}};
const project={declaration,externalScopes:scopes};
const parse=src=>ts.createSourceFile('fixture.d.ts',src,ts.ScriptTarget.Latest,true).statements[0];
test('an unfinished component publishes its props without publishing an unimplemented callable',()=>{
  const fragment=componentTypeFragment(file,project,(s,p)=>s==='react'&&p===scopes.react?'react':undefined);
  assert.deepEqual(fragment.proof,{names:['CardProps'],removed:['Card'],scopes:['react']});
  assert.ok(fragment.declaration.includes('reference types="react"'));
  assert.ok(!fragment.declaration.includes('function Card'));
  assert.ok(acceptsComponentFragment(parse('export type {CardProps as Props} from "./Card.tsx";'),fragment));
  for(const src of ['export * from "./Card.tsx";','import * as c from "./Card.tsx";','export {Card} from "./Card.tsx";'])assert.ok(!acceptsComponentFragment(parse(src),fragment));
  assert.equal(componentTypeFragment(file,project,()=>undefined),undefined);
  assert.equal(componentTypeFragment(file,{...project,declaration:declaration+'\nexport type Key=typeof Card;'},()=> 'react'),undefined);
  assert.equal(componentTypeFragment(file,{...project,declaration:declaration+'\ndeclare global {interface Window { other:boolean }}'},()=> 'react'),undefined);
});
test('a type-only import can close a generated runtime module while star and namespace consumers stay pending',()=>{
  const component='export interface CardProps { text:string }\nexport function Card(p:CardProps){return null;}';
  const src=new Map([[file,component],['model.ts','import type {CardProps} from "./Card.tsx";export function text(p:CardProps):string{return p.text;}'],['all.ts','export * from "./Card.tsx";']]);
  const candidates=[{path:'model.ts',target:'app/src/client-modules/model.js'},{path:'all.ts',target:'app/src/client-modules/all.js'}];
  const projects=new Map([[file,project]]);
  const result=clientSurfaceLinks({root,sources:src,values:candidates,anchors:new Map(),generated:new Map(),originalProjects:projects,
    fragments:path=>path===file?componentTypeFragment(file,project,()=> 'react'):undefined,
    resolve:(s,p)=>{const f=posix.join(posix.dirname(p),s);return src.has(f)?f:undefined;}});
  assert.ok(result.some(r=>r.path==='model.ts'&&r.implementation));
  assert.ok(!result.some(r=>r.path==='all.ts'&&r.implementation));
  assert.ok(result.some(r=>r.path===file&&r.componentFragment&&!r.implementation));
});

test('a mixed barrel retains named type aliases and the scope of omitted star exports',()=>{
  const raw='export { type CardProps as Props, Card } from "./Card.tsx"; export * from "./ambient";';
  const f=componentTypeFragment('index.ts',{declaration:raw},()=>undefined);
  assert.deepEqual(f.proof.names,['Props']);
  assert.match(f.declaration,/export type \{ CardProps as Props \} from ".\/Card.tsx"/);
  assert.match(f.declaration,/import type \{\} from ".\/ambient"/);
  assert.ok(!acceptsComponentFragment(parse('export {Card} from "./index";'),f));
  assert.ok(!acceptsComponentFragment(parse('type X=typeof import("./index").Props;').type,f));
});

test('a memoized component can expose named props without declaring its original React component value',()=>{
  const raw='import type {ReactNode} from "react"; export interface RowProps { child: ReactNode } '+
    'export declare const Row: import("react").MemoExoticComponent<(props:RowProps)=>import("react").JSX.Element>;';
  const make=text=>componentTypeFragment('Row.tsx',{declaration:text,externalScopes:scopes},(name,p)=>name==='react'&&p===scopes.react?'react':undefined);
  const value=make(raw);
  assert.deepEqual(value.proof,{names:['RowProps'],removed:['Row'],scopes:['react']});
  assert.match(value.declaration,/import type \{ReactNode\}/);
  assert.doesNotMatch(value.declaration,/const Row|MemoExoticComponent/);
  assert.equal(make(raw+'export type Handle=typeof Row;'),undefined);
  assert.ok(!acceptsComponentFragment(parse('import {Row} from "./Row";'),value));
});
test('private DOM prop types used only by an omitted component keep ambient scope while public helper chains survive',()=>{
  const declaration='import type {SyntheticEvent} from "./events"; type First={item:Second}; interface Second {size:number} '+
    'interface Private { pointer:SyntheticEvent; theme:import("./theme").Theme } export interface Public { first:First } '+
    'export declare function Widget(props:Private):undefined;';
  const r=componentTypeFragment('Widget.tsx',{declaration},()=>undefined);
  assert.ok(r);assert.match(r.declaration,/interface Second/);assert.match(r.declaration,/type First/);
  assert.doesNotMatch(r.declaration,/interface Private|SyntheticEvent/);
  assert.match(r.declaration,/import type \{\} from ".\/events"/);
  assert.match(r.declaration,/import type \{\} from ".\/theme"/);
});
