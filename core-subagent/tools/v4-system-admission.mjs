import ts from 'typescript';
import {createHash} from 'node:crypto';
const root='packages/session/session-format-v3-to-v4/src/';
const selectors=new Map([
  ['developer.ts',['assertV4DeveloperData','assertOrdinaryMessage','assertContent','assertToolChange']],
  ['message-sources.ts',['assertV4SourceRowAdmission','source']],
  ['retired-syntax.ts',['assertV4RetiredSyntax']],
  ['codec.ts',['assertV4RowAdmission']],['validation.ts',['restoreReleasedV4Artifact']],
]);
export const systemAdmissionSources=[...selectors.keys()].map(p=>root+p);

// Bind this fast path to the released dispatch order and its interpreted system
// slots. Detached validation runs system field checks before message attribution.
export function checkSystemAdmission(sources){
  const printer=ts.createPrinter({removeComments:true}),hash=createHash('sha256'),nodes=new Map();
  for(const [file, names] of selectors){
    const p=root+file,t=ts.createSourceFile(p,sources.get(p).toString(),ts.ScriptTarget.Latest,true);
    if(t.parseDiagnostics.length)throw Error('Invalid V4 system admission '+p);
    for(const stmt of t.statements)if(ts.isImportDeclaration(stmt)||names.includes(stmt.name?.text)){
      hash.update(p+printer.printNode(ts.EmitHint.Unspecified,stmt,t));nodes.set(stmt.name?.text,stmt);
    }
    for(const name of names)if(!nodes.has(name))throw Error('Missing V4 system admission owner '+name);
  }
  const digest=hash.digest('hex');
  if(digest!=='78ee6420b15057e19e4f541463c379e8182dd2f32f50c334b818d34064c4e15e')throw Error('Unreviewed V4 system admission order '+digest);
}
