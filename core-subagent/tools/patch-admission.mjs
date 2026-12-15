import ts from 'typescript';
import {createHash} from 'node:crypto';
import {rustString} from './contracts.mjs';
import {wireModuleId} from './wire-catalog.mjs';

export const fileToolRoot='packages/fs/tool-fs/src/';
const flowHashes = { 'patch/plan':'ff4d24a401b777a40eca2f9b368517cacff124cada08eecf19b3afb6ebda85fd', 'patch/preflight':'aa469cfb5e589fe8e587c9de22897f74b08037c1252e4bfb73e380dbfe0016a8', 'patch/index':'1f19145ccc8d0ebba5e9dd24725f1858d1f04639827ae5156b9e3999413f4b83', 'patch/execute':'72595f1a6d9b4fb9d3cbe6ce520d95478241a542ebf163e5506c276c7e12a0b6', 'error':'a3198c944b85999b40870d80457f530107ffc954dc8b5a2ad93a05771829bb6c' };
const names = {
  'regular:FS_NOT_REGULAR_FILE':'not_regular', 'source:FS_NOT_FOUND':'not_found',
  'source:FS_STALE_VERSION':'source_stale', 'destination:FS_NOT_OBSERVED':'destination_unread',
  'destination:FS_STALE_VERSION':'destination_stale', 'content:FS_NOT_TEXT':'binary',
  'simulate:FS_SAME_TARGET':'same_target', 'simulate:PATCH_SYMLINK_SOURCE':'link_source',
  'simulate:FS_PATCH_MISMATCH':'mismatch', 'remediateFsError:FS_NOT_OBSERVED':'read_first',
  'remediateFsError:FS_STALE_VERSION':'read_again', 'commitPatch:unknown':'uncertain',
};
const slots={
  not_regular:['path'],not_found:['verb','path'],source_stale:['verb','path'],destination_unread:['path'],
  destination_stale:['path'],binary:['path'],same_target:['path'],link_source:['verb','path'],
  mismatch:['path','line','stage','preview'],read_first:['path'],read_again:['message'],uncertain:['message'],
};
const argumentsByExpression = new Map(Object.entries({
  'target.displayPath':'path', 'operation.target.displayPath':'path', 'displayPath':'path',
  'kind':'verb', 'operation.kind':'verb', 'result.failure.hunkLineNumber':'line',
  'result.failure.stage':'stage', 'preview':'preview', 'error.message':'message', 'failure.message':'message',
}));

// Preserve template segments as UTF-16, including paths with unmatched surrogate
// halves. A changed input expression or control flow requires renewed review.
export function patchAdmissionContract(sources) {
  const output=[],found=new Set();
  let previewLimit;
  for(const [part,hash] of Object.entries(flowHashes)) {
    const path=fileToolRoot+part+'.ts';
    const file=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
    if(file.parseDiagnostics.length) throw Error('Malformed patch service source '+path);
    const substitutions=[];
    function visit(node,owner) {
      if(ts.isFunctionDeclaration(node)||ts.isMethodDeclaration(node)) owner=node.name?.getText(file);
      if(ts.isVariableDeclaration(node)&&node.name.getText(file)==='preview'&&owner==='simulate') {
        const value=node.initializer;
        if(!ts.isConditionalExpression(value)||!ts.isBinaryExpression(value.condition)||
           value.condition.left.getText(file)!=='characters.length'||value.condition.operatorToken.kind!==ts.SyntaxKind.GreaterThanToken||
           !ts.isNumericLiteral(value.condition.right)) throw Error('Missing patch preview bound');
        const bound=value.condition.right, cut=value.whenTrue.templateSpans?.[0]?.expression?.expression?.expression;
        if(!cut || !ts.isCallExpression(cut)||cut.expression.getText(file)!=='characters.slice'||
           cut.arguments[0]?.getText(file)!=='0'||cut.arguments[1]?.text!==bound.text) throw Error('Different patch preview bounds');
        previewLimit=Number(bound.text);
        if(!Number.isSafeInteger(previewLimit)||previewLimit<0||previewLimit>0xffffffff) throw Error('Invalid patch preview limit');
        for(const n of [bound,cut.arguments[1]]) substitutions.push([n.getStart(file),n.end,'80']);
      }
      if(ts.isTemplateExpression(node)) {
        let key;
        const parent=node.parent;
        if(ts.isNewExpression(parent)&&parent.expression.getText(file)==='FsError'&&parent.arguments?.[0]===node) {
          const code=parent.arguments[1];
          if(ts.isStringLiteral(code)) key=owner+':'+code.text;
          else if(owner==='remediateFsError') {
            let branch=parent;
            while(branch && !ts.isIfStatement(branch)) branch=branch.parent;
            key=owner+':'+branch?.expression?.right?.text;
          }
        } else if(ts.isPropertyAssignment(parent)&&parent.name.getText(file)==='message') {
          const code=parent.parent.properties.find(p=>p.name?.getText(file)==='code')?.initializer;
          if(code&&ts.isStringLiteral(code)) key=owner+':'+code.text;
          else if(owner==='commitPatch') key=owner+':unknown';
        }
        if(key) {
          const name=names[key];
          if(!name||found.has(name)) throw Error('Unexpected patch diagnostic '+key);
          found.add(name);
          const args=slots[name], used=new Set(), pieces=[{text:node.head.text}];
          for(const span of node.templateSpans) {
            const arg=argumentsByExpression.get(span.expression.getText(file));
            if(!args.includes(arg)) throw Error('Unsupported patch diagnostic argument '+span.expression.getText(file));
            used.add(arg);
            pieces.push({arg},{text:span.literal.text});
          }
          if(used.size!==args.length) throw Error('Missing patch diagnostic arguments for '+name);
          const body=['    let mut out=Vec::new();'];
          for(const p of pieces) {
            if(p.arg) body.push('    out.extend_from_slice(&'+p.arg+'.0);');
            else if(p.text?.isWellFormed()) {
              if(p.text.length) body.push('    out.extend('+rustString(p.text)+'.encode_utf16());');
            } else if(p.text) {
              const units=Array.from({length:p.text.length},(_,i)=>p.text.charCodeAt(i));
              body.push('    out.extend_from_slice(&['+units.join(',')+']);');
            }
          }
          output.push('pub(super) fn '+name+'('+args.map(v=>v+': &WireText').join(', ')+') -> WireText {',...body,'    WireText(out)','}');
          substitutions.push([node.getStart(file),node.end,JSON.stringify(name+'('+args.join(',')+')')]);
        }
      }
      ts.forEachChild(node,n=>visit(n,owner));
    }
    visit(file,undefined);
    let text=file.text;
    for(const [a,b,v] of substitutions.sort((x,y)=>y[0]-x[0])) text=text.slice(0,a)+v+text.slice(b);
    const normalized=ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true);
    const shape=ts.createPrinter({removeComments:true,newLine:ts.NewLineKind.LineFeed}).printFile(normalized);
    const actual=createHash('sha256').update(shape).digest('hex');
    if(hash!==actual) throw Error('Unreviewed patch flow '+part+' '+actual);
  }
  if(previewLimit===undefined || found.size!==Object.keys(names).length) throw Error('Missing patch diagnostics');
  const fs='crate::wire_records::'+wireModuleId('packages/fs/fs/src/types.ts')+'::';
  const shared='crate::wire_records::'+wireModuleId(fileToolRoot+'patch/types.ts')+'::';
  return ['use crate::wire::WireText;',
    'pub use '+fs+'{T_FsTarget as Target,T_FsInfo as Info,T_FsPathInfo as PathInfo,T_FsVersion as Version,T_FsWriteIntent as WriteIntent,T_FsWriteOutcome as WriteOutcome,T_FsEditOutcome as EditOutcome,T_FsDeleteOutcome as DeleteOutcome};',
    'pub use '+shared+'{T_PatchOperationRecord as Record,T_PatchFileChange as Change,T_PatchRefusal as Refusal,T_PatchFailure as Failure,T_PatchFailureCode as FailureCode,T_PatchOperationOutcome as Outcome,T_PatchExecutionReport as Report};',
    'pub(super) use '+shared+'N_22_T_PatchOperationRecord_f_kind as RecordKind;',
    'pub(super) const PREVIEW_LIMIT:usize='+previewLimit+';',...output,''].join('\n');
}
