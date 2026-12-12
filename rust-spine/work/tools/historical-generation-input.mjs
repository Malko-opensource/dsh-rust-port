import ts from 'typescript';
import {createHash} from 'node:crypto';
import {rustString} from './contracts.mjs';

export const historicalInputSource='packages/session/session-persistence-jsonl/src/generation.ts';
export const historicalInputTarget='runtime/src/session_generation/historical_contract.rs';

export function historicalInputContract(input){
  const tree=ts.createSourceFile(historicalInputSource,input.toString(),ts.ScriptTarget.Latest,true);
  const find=name=>tree.statements.find(node=>node.name?.text===name);
  const names=['parseJson','storedVersion','MigratingJsonlRows','startMigrationStream','consumeMigrationBytes','decodeStreamingMigration','assertIndependentHeaderFrame'];
  const printer=ts.createPrinter({removeComments:true});
  const digest=createHash('sha256').update(names.map(name=>printer.printNode(ts.EmitHint.Unspecified,find(name),tree)).join('\n')).digest('hex');
  if(tree.parseDiagnostics.length||digest!=='02d18e7af25ba62940b78a5b2613c1dde3644c343dbc421f7f4a50e2fc5dc73d')throw Error('Unreviewed historical JSONL input behavior '+digest);
  const literals=node=>{
    const found=[];
    function walk(n){if(ts.isStringLiteral(n))found.push(n.text);else ts.forEachChild(n,walk);}
    walk(node);return found;
  };
  const value=tree.statements.filter(ts.isVariableStatement).flatMap(s=>[...s.declarationList.declarations])
    .find(d=>d.name.text==='MIGRATION_WORK_CHUNK_BYTES').initializer;
  if(!ts.isBinaryExpression(value)||value.operatorToken.kind!==ts.SyntaxKind.AsteriskToken||
    !ts.isNumericLiteral(value.left)||!ts.isNumericLiteral(value.right))throw Error('Unexpected migration work chunk');
  const chunk=Number(value.left.text)*Number(value.right.text);
  if(!Number.isSafeInteger(chunk)||chunk<1)throw Error('Invalid historical parser chunk');
  const [objectError,integerError]=literals(find('storedVersion')).filter(s=>s.startsWith('corrupt '));
  const frameError=literals(find('assertIndependentHeaderFrame')).find(s=>s.startsWith('corrupt '));
  const torn=literals(find('MigratingJsonlRows')).find(s=>s.startsWith('corrupt '));
  const commit=literals(find('MigratingJsonlRows')).find(s=>s==='turn/end');
  const [plain,compressed]=[...new Set(literals(find('decodeStreamingMigration')).filter(s=>s.startsWith('empty or header-less')))];
  function message(name,indices) {
    const messages=[];
    function walk(n){if(ts.isTemplateExpression(n))messages.push(n);ts.forEachChild(n,walk);}
    walk(find(name));
    const template=messages.find(n=>n.head.text.startsWith(indices[0]));
    if(!template||template.templateSpans.length!==indices.length-1)throw Error('Missing historical input diagnostic '+name);
    let format=template.head.text;
    for(const [i,span] of template.templateSpans.entries()){
      if(span.expression.getText(tree)!==indices[i+1])throw Error('Changed historical input diagnostic '+name);
      format+='{}'+span.literal.text;
    }
    return rustString(format);
  }
  return [
    '// Generated from the released JSONL migration parser.',
    'const WORK_CHUNK: usize = '+chunk+';',
    ...Object.entries({OBJECT_ERROR:objectError,INTEGER_ERROR:integerError,HEADER_FRAME_ERROR:frameError,TORN_RECORD:torn,COMMIT:commit,EMPTY_PLAIN:plain,EMPTY_ZSTD:compressed})
      .map(([name,value])=>'const '+name+': &str = '+rustString(value)+';'),
    'fn invalid_json(subject: &str) -> String { format!('+message('parseJson',['corrupt session log:', 'subject'])+', subject) }',
    'fn version_mismatch(source: u64, stored: u64) -> String { format!('+message('startMigrationStream',['resolved JSONL source','sourceVersion','version'])+', source, stored) }',
    '',
  ].join('\n');
}
