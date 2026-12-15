// ui-tool entry declaration: a consumer typed like the original ui-skill SkillRow (SkillRow.tsx:5,12,46 @841f76d) and
// ui-deliverables PresentRow compiles against app/src/tool/index.js (resolved to index.d.ts) and reaches the contract
// types through the public entry; an unknown export and a wrong use of the exported types are rejected.
import {expect,it} from 'vitest';
import {createRequire} from 'node:module';
import {resolve} from 'node:path';

const ts=createRequire(import.meta.url)('typescript');
const ENTRY=resolve(import.meta.dirname,'../../../app/src/tool/index.js');

function diagnostics(source) {
  const file=resolve(import.meta.dirname,'../../../app/src/tool/__entry_consumer__.ts');
  const options={strict:true,noEmit:true,skipLibCheck:true,target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,
    moduleResolution:ts.ModuleResolutionKind.Bundler,allowJs:false,types:[],lib:['lib.es2022.d.ts','lib.dom.d.ts']};
  const host=ts.createCompilerHost(options),fallbackSource=host.getSourceFile.bind(host),fallbackExists=host.fileExists.bind(host);
  host.fileExists=p=>p===file||fallbackExists(p);
  host.getSourceFile=(p,language,...rest)=>p===file?ts.createSourceFile(p,source,language):fallbackSource(p,language,...rest);
  const program=ts.createProgram([file],options,host);
  return ts.getPreEmitDiagnostics(program,program.getSourceFile(file)).map(d=>ts.flattenDiagnosticMessageText(d.messageText,'\n'));
}
const header=`import type {StartedToolCallViewProps,ToolCallViewProps,ToolCallOwnerProps,ToolCallCommonProps,ToolCallPhaseProps,
  ToolHostInfoInjected,ToolTreeProps,UserQuestionPanels,UserQuestionRecord} from '${ENTRY.replace(/\\/g,'/')}';
import {apply,inject,name} from '${ENTRY.replace(/\\/g,'/')}';`;

it('a SkillRow-style consumer compiles against the public entry, and the contract types are not any',()=>{
  expect(diagnostics(`${header}
type SkillRowProps = ToolCallViewProps & {t: (key: string) => string};
function resultText(block: StartedToolCallViewProps['block']): string | null { return 'kind' in block ? block.callId : null; }
const panels = (p: UserQuestionPanels) => p;
const record = (r: UserQuestionRecord) => r;
type Unused = [ToolCallOwnerProps, ToolCallCommonProps, ToolCallPhaseProps, ToolHostInfoInjected, ToolTreeProps];
const entry: string = name; const services: string[] = inject; const mount: (ctx: never) => void = apply;
export {resultText, panels, record, entry, services, mount}; export type {SkillRowProps, Unused};
`)).toEqual([]);
  // The types are real: a toolview prop that does not exist is an error, as is an export the original entry lacks.
  expect(diagnostics(`${header}
const wrong = (p: ToolCallViewProps) => p.noSuchOwnerProp; export {wrong};`).join('\n')).toMatch(/noSuchOwnerProp/);
  expect(diagnostics(`import type {NotAnExport} from '${ENTRY.replace(/\\/g,'/')}'; export type {NotAnExport};`).join('\n')).toMatch(/NotAnExport/);
});
