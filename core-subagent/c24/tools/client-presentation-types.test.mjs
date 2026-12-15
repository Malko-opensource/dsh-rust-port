import test from 'node:test';
import assert from 'node:assert/strict';
import ts from 'typescript';
import {readFileSync} from 'node:fs';
import {presentationTypes,presentationTypeImport,checkPresentationTypeLink} from './client-presentation-types.mjs';
import {declaredRemoteOwners,linkRemoteContributions} from './remote-contributions.mjs';

test('only supported named presentation declarations link to the Svelte contract',()=>{
  const example='import type {Key, RefCallback as Ref} from "react";';
  const parse=source=>ts.createSourceFile('demo.d.ts',source,ts.ScriptTarget.Latest,true);
  assert.ok(presentationTypeImport(parse(example).statements[0]));
  for(const clause of ['import * as UI from "react";','import "react";','export * from "react";','import type {ReactElement} from "react";']){
    assert.equal(presentationTypeImport(parse(clause).statements[0]),false);
  }
  assert.equal(presentationTypeImport(parse('type Unsafe = typeof import("react")').statements[0].type),false);
  assert.equal(presentationTypeImport(parse('type Unsafe = import("react")').statements[0].type),false);
  assert.ok(presentationTypeImport(parse('type Safe = import("react").ReactNode').statements[0].type));
  const row={path:'demo.ts',target:'app/src/demo.d.ts',typeLinks:{react:'./presentation-types.js'}};
  assert.ok(checkPresentationTypeLink(row,example));
  assert.throws(()=>checkPresentationTypeLink({...row,typeLinks:{react:'./unrelated.js'}},example));
  assert.throws(()=>checkPresentationTypeLink(row,'export * from "react";'));
  const npmPackages=JSON.parse(readFileSync('package-lock.json')).packages;
  const pk=npmPackages['node_modules/@types/react'];
  const css=npmPackages['node_modules/csstype'];
  const lock=JSON.stringify({snapshots:{['@types/react@'+pk.version]:{dependencies:{csstype:css.version}}},importers:{'.':{devDependencies:{'@types/react':{version:pk.version}}}},
    packages:{['csstype@'+css.version]:{resolution:{integrity:css.integrity}},['@types/react@'+pk.version]:{resolution:{integrity:pk.integrity}}}});
  const output=presentationTypes(process.cwd(),lock,npmPackages);
  assert.match(output.declaration,/export type RefCallback<T>/);
  assert.match(output.declaration,/export type ReactNode = import\("svelte"\)\.Snippet/);
  assert.throws(()=>presentationTypes(process.cwd(),lock,{}));
});

test('independent remote package exports preserve the original assembly order and membership',()=>{
  const mounted='@deepseek-ai/main',extra='@deepseek-ai/extra';
  const assembly='import main from "'+mounted+'/remote";\nexport function apply(ctx) {return main(ctx); }';
  const manifests=new Map([mounted,extra].map(name=>['packages/api/'+name.split('/')[1]+'/package.json',
    JSON.stringify({name,exports:{'./remote':{types:'./lib/typert.remote-client.d.ts',default:'./lib/typert.remote-client.js'}}})]));
  const roster=declaredRemoteOwners(assembly,manifests);
  assert.deepEqual(roster,[mounted,extra]);
  const owners=roster.map(name=>({name,js:'export default function apply() {}'}));
  const output=linkRemoteContributions(assembly,owners,{},'',roster);
  assert.equal(output.size,3);
  assert.doesNotMatch(output.get('app/src/gateway/remotes/index.js'),/extra/);
  assert.throws(()=>linkRemoteContributions(assembly,owners.reverse(),{},'',roster));
  assert.throws(()=>declaredRemoteOwners(assembly,new Map()));
});

test('native event attributes are admitted only for requested keys used by the DOM adapter',()=>{
  const from=src=>ts.createSourceFile('props.d.ts',src,ts.ScriptTarget.Latest,true).statements[0];
  const prefix='import type { HTMLAttributes as Attributes } from "react";\n';
  assert.ok(presentationTypeImport(from(prefix+"export type Handler = Pick<Attributes<HTMLElement>, 'onKeyDown' | 'tabIndex'>;")));
  for(const body of [
    "export type All = Attributes<HTMLElement>;",
    "export type Handler = Pick<Attributes<HTMLElement>, 'onChange'>;",
    "export type Handler<K extends keyof Attributes<HTMLElement>> = Pick<Attributes<HTMLElement>, K>;",
    "type Pick<T,K> = T; export type Handler = Pick<Attributes<HTMLElement>, 'onKeyDown'>;",
    "export {Attributes};",
  ])assert.equal(presentationTypeImport(from(prefix+body)),false,body);
});

test('a directly carried component token preserves its props and excludes callable-specific type operations',()=>{
  const declaration=body=>ts.createSourceFile('portal.d.ts',
    'import type { FunctionComponent as Portal } from "react"; interface Props { id:string } '+body,ts.ScriptTarget.Latest,true).statements[0];
  assert.ok(presentationTypeImport(declaration('export declare function usePortal(): Portal<Props>;')));
  for(const body of ['export type Result=ReturnType<Portal<Props>>;','export type Flags=Portal<Props>["propTypes"];',
    'export type Unrestricted=Portal;','export { Portal };'])assert.equal(presentationTypeImport(declaration(body)),false,body);
});
