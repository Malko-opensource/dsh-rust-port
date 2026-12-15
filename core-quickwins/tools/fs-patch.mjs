import ts from 'typescript';
import { createHash } from 'node:crypto';
import { wireModuleId } from './wire-catalog.mjs';

export const patchRoot = 'packages/fs/fs-patch/src/';
const markers = ['BEGIN','END','EOF','MOVE','ADD','DELETE','UPDATE'];
const fingerprints = {parse:'7955640bfa2111fd4c373a4ac06249297713e637cc0c686816b39d414935ec09',apply:'6ab11d68a9ee7b76d2a6e147b5b65156d2efed6df24cf0460b660d32703e1d87',types:'3721b1b96dac48b5d850f72ac1bef49640f77ea9ef15565ba436ed7d8e872e09',index:'11ebfd9b22febed5d09f1b1f2dc635f4bbf401a3dcc86197913ccf273c5c7b72'};

function bytes(text) {
  return '&['+Array.from({length:text.length},(_,i)=>text.charCodeAt(i)).join(', ')+']';
}

// The handwritten parser and search loop depend on the reviewed TS control
// flow. Input markers and the normalization alphabet are emitted from the AST.
export function patchContract(sources) {
  const header = [], punctuation = [];
  for (const name of Object.keys(fingerprints)) {
    const path = patchRoot+name+'.ts';
    const file = ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
    const printer = ts.createPrinter({removeComments:true,newLine:ts.NewLineKind.LineFeed});
    const shape = [];
    if (file.parseDiagnostics.length) throw Error('Malformed patch source '+path);
    for (const stmt of file.statements) {
      const dest = ts.isVariableStatement(stmt) && stmt.declarationList.declarations[0];
      if (name==='parse' && dest && markers.includes(dest.name.text) && ts.isStringLiteral(dest.initializer) &&
          !stmt.modifiers?.length && !dest.type && stmt.declarationList.declarations.length===1 && (stmt.declarationList.flags & ts.NodeFlags.Const)) {
        header.push('pub(super) const '+dest.name.text+': &[u16] = '+bytes(dest.initializer.text)+';');
        shape.push('marker '+dest.name.text);
      } else if (name==='apply' && ts.isFunctionDeclaration(stmt) && stmt.name?.text==='normalizePunctuation') {
        let call=stmt.body?.statements[0]?.expression;
        if (stmt.body?.statements.length!==1) throw Error('Unexpected punctuation normalizer');
        const replacements=[];
        while (call && ts.isCallExpression(call) && ts.isPropertyAccessExpression(call.expression) && call.expression.name.text==='replace') {
          const [pattern,replacement]=call.arguments;
          if (call.arguments.length!==2 || !ts.isRegularExpressionLiteral(pattern) || !ts.isStringLiteral(replacement) ||
              replacement.text.length!==1 || !/^\/\[(?:\\u[0-9a-fA-F]{4}|-)+\]\/gu$/.test(pattern.text)) throw Error('Unsupported patch character mapping');
          const ranges=pattern.text.slice(2,-4).match(/\\u[0-9a-fA-F]{4}(?:-\\u[0-9a-fA-F]{4})?/g);
          if (!ranges || ranges.join('')!==pattern.text.slice(2,-4)) throw Error('Invalid patch character range');
          replacements.unshift({ranges,value:replacement.text.charCodeAt(0)});
          call=call.expression.expression;
        }
        if (call?.getText(file)!=='trimWhitespace(value, true)') throw Error('Missing patch normalization trim');
        const used=new Set(), priorOutputs=new Set();
        for (const {ranges,value} of replacements) {
          const rules=ranges.map(range=>{
            const [first,last=first]=range.split('-').map(s=>Number.parseInt(s.slice(2),16));
            if(first>last) throw Error('Reversed patch character range');
            for(let code=first;code<=last;code++) {
              if(used.has(code)) throw Error('Overlapping patch character ranges');
              if(priorOutputs.has(code)) throw Error('Cascading patch character mapping');
              used.add(code);
            }
            return first===last?String(first):first+'..='+last;
          });
          // Sequential JS replacements can remap an earlier replacement.
          priorOutputs.add(value);
          punctuation.push('        '+rules.join(' | ')+' => '+value+',');
        }
        const signature=ts.factory.updateFunctionDeclaration(stmt,stmt.modifiers,stmt.asteriskToken,stmt.name,
          stmt.typeParameters,stmt.parameters,stmt.type,ts.factory.createBlock([]));
        shape.push(printer.printNode(ts.EmitHint.Unspecified,signature,file));
      } else {
        shape.push(printer.printNode(ts.EmitHint.Unspecified,stmt,file));
      }
    }
    const hash=createHash('sha256').update(shape.join('\n')).digest('hex');
    if(hash!==fingerprints[name]) throw Error('Unreviewed patch '+name+' '+hash);
  }
  const module='crate::wire_records::'+wireModuleId(patchRoot+'types.ts');
  return [...header,'pub use '+module+'::{T_PatchOperation as PatchOperation, T_PatchHunk as PatchHunk, T_ApplyHunksResult as ApplyHunksResult, T_HunkApplyFailure as HunkApplyFailure};',
    'pub(super) use '+module+'::{N_16_T_PatchOperation_V2 as Update, N_18_T_HunkApplyFailure_f_stage as SearchStage};',
    'pub(super) fn normalize_unit(unit:u16) -> u16 {','    match unit {',...punctuation,'        other => other,','    }','}',''].join('\n');
}
