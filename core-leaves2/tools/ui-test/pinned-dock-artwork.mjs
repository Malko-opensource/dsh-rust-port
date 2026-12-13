import ts from 'typescript';

// Compile the original, private SVG components and their two lexical inputs
// for the Windows comparison, without loading the dock's unrelated React tree.
export function pinnedDockArtwork(source){
  const tree=ts.createSourceFile('TabPanel.tsx',source.toString(),ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  const needed=new Set(['PANEL_FRAME','ZONE_FILL','SplitGlyph','ZoneGlyph']),body=[];
  for(const s of tree.statements){
    const d=ts.isFunctionDeclaration(s)?s:ts.isVariableStatement(s)&&s.declarationList.declarations.length===1?s.declarationList.declarations[0]:undefined;
    if(!d?.name||!needed.delete(d.name.text))continue;
    body.push((ts.isFunctionDeclaration(s)?'export ':'')+s.getText(tree));
  }
  if(needed.size)throw Error('Pinned dock artwork declarations differ');
  return ts.transpileModule(body.join('\n'),{fileName:'dock.tsx',compilerOptions:{
    target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,jsx:ts.JsxEmit.ReactJSX
  }}).outputText;
}
