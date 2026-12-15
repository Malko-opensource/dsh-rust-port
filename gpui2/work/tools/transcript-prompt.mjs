import ts from 'typescript';
import {browserDeclarations,browserModule} from './browser-declarations.mjs';

export const promptInspectionPath='packages/client/ui-conversation/src/client/contract/system-prompt.ts';
export const promptTextPath='packages/llm/llm/src/message.ts';
export const promptRowPath='packages/client/ui-chat/src/client/chat/SystemPromptRow.tsx';
export const promptViewBase='app/src/transcript-prompts/';

export function transcriptPromptFiles(sources){
  const read=p=>ts.createSourceFile(p,sources.get(p).toString(),ts.ScriptTarget.Latest,true,p.endsWith('.tsx')?ts.ScriptKind.TSX:ts.ScriptKind.TS);
  const row=read(promptRowPath),inspector=read(promptInspectionPath),text=read(promptTextPath);
  const out=new Map(),put=(name,code)=>out.set(promptViewBase+name,code);
  const componentProps=row.statements.find(s=>ts.isInterfaceDeclaration(s)&&s.name.text==='SystemPromptRowProps');
  const view=row.statements.filter(ts.isVariableStatement).flatMap(s=>s.declarationList.declarations)
    .find(d=>d.name.text==='SystemPromptNodeView')?.initializer?.arguments?.[0];
  const rowFn=row.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name.text==='SystemPromptRow');
  if(row.parseDiagnostics.length||!componentProps||!view||!ts.isFunctionExpression(view)||rowFn?.parameters[0]?.type?.getText()!==componentProps.name.text)
    throw Error('Missing prompt component signatures');
  const publicNames=['SystemPromptRow','SystemPromptNodeView'];
  const valueExports=row.statements.filter(s=>s.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)&&!ts.isInterfaceDeclaration(s))
    .map(s=>ts.isVariableStatement(s)?s.declarationList.declarations[0].name.text:s.name?.text);
  if(JSON.stringify(valueExports)!==JSON.stringify(publicNames))throw Error('Unexpected prompt value exports');
  const declImports=[
    'import type {Component} from "svelte";',
    'import type {} from "../client-modules/packages/client/ui-chat/src/client/conversation-nodes/request-prompt.js";',
    'import type {ChatNodeViewProps,ChatViewSlotProps} from "../client-modules/packages/client/ui-chat/src/client/contract/slots.js";',
    'import type {SystemMessageSections} from "../client-modules/packages/client/ui-conversation/src/client/contract/request-inspection.js";',
  ];
  put('index.d.ts',[...declImports,componentProps.getText(row),'export declare const SystemPromptRow: Component<SystemPromptRowProps>;',
    'export declare const SystemPromptNodeView: Component<'+view.parameters[0].type.getText(row)+'>;',''].join('\n'));
  put('index.js',publicNames.map(n=>'export {default as '+n+'} from "./'+n+'.svelte";').join('\n')+'\n');
  for(const name of publicNames){
    const stateOwner=name===rowFn.name.text;
    put(name+'.svelte',[
      '<script>',
      '  import '+(stateOwner?'Mounted':'Nodes')+' from "../markdown/'+(stateOwner?'Mounted':'Nodes')+'.svelte";',
      '  import {'+name+' as view} from "../markdown/generated/SystemPromptRow.js";',
      '  let props=$props();','</script>','',
      stateOwner?'<Mounted factory={view} {props}/>':'<Nodes node={view(props)}/>','',
    ].join('\n'));
    put(name+'.svelte.d.ts','export {'+name+' as default} from "./index.js";\n');
  }
  put('inspection.js',browserModule(inspector,{target:promptViewBase+'inspection.js',imports:{
    '@deepseek-ai/dsh-llm/message':'./text.js',
    '@deepseek-ai/dsh-session/surface':'../client-modules/packages/core/session/src/surface.js',
  }}));
  put('inspection.d.ts','export * from "../client-types/packages/client/ui-conversation/src/client/contract/system-prompt.js";\n');
  put('text.js',browserDeclarations(text,{declarations:['extractTextContent'],exports:['extractTextContent']}));
  const extract=text.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name?.text==='extractTextContent');
  put('text.d.ts','import type {ContentBlock} from "../gateway/declarations/packages/llm/llm/src/types.js";\nexport declare function extractTextContent('+
    extract.parameters.map(p=>p.getText(text)).join(', ')+'): '+extract.type.getText(text)+';\n');
  return out;
}
