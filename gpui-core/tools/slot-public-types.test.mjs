import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import ts from 'typescript';
import {root} from './convert.mjs';
import {slotCorePath} from './root-slots.mjs';
import {slotDeclaration,slotTypePath} from './slot-public-types.mjs';
import {referenceSlotTypes} from './reference-slot-types.mjs';
import {resourceEvidence} from './resource-evidence.mjs';
import {referenceBytes} from './reference-values.mjs';
import {browserModeTypes} from './browser-libraries.mjs';

test('slot contract generation keeps named registrations and the native render return types',()=>{
  const m=JSON.parse(readFileSync(resolve(root,'upstream/translated.json')));
  assert.equal(referenceSlotTypes(root,m,resourceEvidence(m.resources)),2);
  const row=m.slotTypes.find(r=>r.path===slotCorePath);
  const original=referenceBytes(row).toString();
  // An unclassified React render result must still be diagnosed.
  assert.throws(()=>slotDeclaration(row.path,original+'\nexport type NewPresentation=()=>ReactNode;\n',row.links),/Unsupported slot declaration/);
  const file=resolve(root,'tools/ui-test/slot-type-probe.ts').replaceAll('\\','/'),entry='../../'+slotTypePath(slotCorePath).replace(/\.d\.ts$/,'.js');
  const contract=`
import type {Component,Snippet} from 'svelte';
import type {SlotComponent,SessionProviderComponent,SessionAreaProps,SlotRenderer,PropsRenderSlots} from '${entry}';
declare module '${entry}' {interface SlotMap {'probe.view':{kind:'single';scope:'root';owner:{label:string}}}}
declare const widget: Component<{label:string}>;
const register: SlotComponent<{label:string}>=widget;
declare const plainFunction:(p:{label:string})=>string;
// @ts-expect-error A React-style one-argument function cannot occupy this registration.
const wrong: typeof register=plainFunction;
declare const provider: SessionProviderComponent;
const component:Component<SessionAreaProps>=provider;
declare const child:Snippet;
declare const render:PropsRenderSlots<'probe.view'>;
const request=render.renderSlot('probe.view',{label:'ok'},{fallback:child});
render.renderSlot('probe.view',{label:'ok'},{fallback:new Set([1n,2n])});
render.renderSlot('probe.view',{label:'ok'},{fallback:Promise.resolve([child,'tail'])});
const key:'probe.view'=request.slotKey;
const str:string=request.ownerProps.label;
// @ts-expect-error Unknown slot key.
render.renderSlot('other',{label:'ok'});
// @ts-expect-error Wrong owner prop type.
render.renderSlot('probe.view',{label:1});
type Result=ReturnType<SlotRenderer['renderRoot']>;
declare const mount:Result;
const props:object=mount.props;
`;
  const opts={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,
    types:[],strict:true,noUncheckedIndexedAccess:true,exactOptionalPropertyTypes:true,skipLibCheck:false,allowImportingTsExtensions:true,noEmit:true};
  const host=ts.createCompilerHost(opts),base=host.getSourceFile.bind(host);
  host.getSourceFile=(p,...args)=>p.replaceAll('\\','/')===file?ts.createSourceFile(file,contract,opts.target,true):base(p,...args);
  const program=ts.createProgram([file,resolve(root,browserModeTypes)],opts,host);
  const errors=ts.getPreEmitDiagnostics(program).filter(d=>d.category===ts.DiagnosticCategory.Error);
  assert.deepEqual(errors.map(d=>ts.flattenDiagnosticMessageText(d.messageText,' ')),[]);
});
