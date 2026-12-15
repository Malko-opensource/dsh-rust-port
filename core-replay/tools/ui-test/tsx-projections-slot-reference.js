import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import React from 'react';
import ts from 'typescript';
import {root as project} from '../convert.mjs';

// Compile the original JSX dispatch for the reference. Its entry components are
// probes so the comparison covers the outlet independently of plugin internals.
export function referenceDispatch() {
  const text = readFileSync(resolve(project,'upstream/adapters/packages/client/ui-renderer/src/client/scoped-slots.tsx'),'utf8');
  const tree = ts.createSourceFile('reference.tsx',text,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  const names = new Set(['entryKeyOf','entryKeys','nextEntryKey','ANCHOR_STYLE','renderOutletContent','renderChainResult',
    'hocLayer','hocLayersFor','renderHocContent','hocChainFor','sameLayers','composeHocLayers','hocChains','HocOutlet']);
  const statements = tree.statements.filter(stmt => names.has(stmt.name?.text ?? stmt.declarationList?.declarations[0].name.text));
  if (statements.length !== names.size) throw Error('Incomplete reference outlet source');
  const compiled = ts.transpileModule(statements.map(s => s.getText(tree)).join('\n'), {fileName:'reference.tsx',
    compilerOptions:{target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.React,module:ts.ModuleKind.None}}).outputText;
  const pass = props => props.children;
  const probe = ({ownerProps,children}) => React.createElement('b',{'data-entry':ownerProps.label},ownerProps.matched ?? ownerProps.label,children);
  return Function('React','SlotErrorBoundary','RootEntry','StrictSessionEntry','SessionMaybeEntry','SlotAssemblyError',
    'cachedSlotInject','HocOutletBoundary','HocContentBoundary',compiled+'\nreturn renderOutletContent;')(
    React,pass,probe,probe,probe,Error,()=>({props:{}}),pass,pass);
}

