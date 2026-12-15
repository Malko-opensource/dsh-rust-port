import ts from 'typescript';
import {errnoSystemBinding} from './native-errno-predicates.mjs';

export const imageStorePath='packages/attachment/attachment-local/src/store.ts';
const errorType = 'AttachmentError';
function errorFactory(node) {
  if (!node || !ts.isThrowStatement(node) || !ts.isNewExpression(node.expression)
      || node.expression.expression.getText()!==errorType) throw Error('Unsupported image store error');
  const [message,code]=node.expression.arguments ?? [];
  if (!message || !ts.isStringLiteral(message) || !code || !ts.isStringLiteral(code)
      || !/^[A-Z][A-Z0-9_]*$/.test(code.text) || !/^[ -~]*$/.test(message.text)) throw Error('Unsupported attachment error fields');
  return 'AttachmentError::new(Code::V_'+code.text+', '+JSON.stringify(message.text)+')';
}
export function imageReadContract(raw) {
  const tree=ts.createSourceFile(imageStorePath,raw.toString(),ts.ScriptTarget.Latest,true);
  const functions=tree.statements.filter(ts.isFunctionDeclaration);
  const body=name=>functions.find(s=>s.name?.text===name)?.body?.statements;
  const declarations=tree.statements.filter(ts.isVariableStatement).flatMap(s=>[...s.declarationList.declarations]);
  const pattern=declarations.find(d=>d.name.text==='ID_PATTERN')?.initializer;
  // The integrity check is SHA-256. Reject alternate alphabets and sizes until
  // both digest comparison and storage migration can handle them.
  const prefix=pattern && ts.isRegularExpressionLiteral(pattern) && /^\/\^([A-Za-z0-9_-]+:)\(\[a-f0-9\]\{64\}\)\$\/$/.exec(pattern.text)?.[1];
  const ensure=body('ensureReference'), path=body('normalizedImagePath'), read=body('readImageFile');
  if (!prefix || ensure?.length!==3 || ensure[0].declarationList?.declarations[0]?.initializer?.getText()!=='ID_PATTERN.exec(String(ref.attachmentId))'
      || ensure[1].expression?.getText()!=='match?.[1] === undefined' || ensure[2].expression?.getText()!=='match[1]'
      || path?.length!==2 || path[0].declarationList?.declarations[0]?.getText()!=='sha256 = ensureReference(ref)'
      || !ts.isReturnStatement(path[1]) || path[1].expression?.expression?.getText()!=='join') throw Error('Unsupported normalized image path');
  const args=path[1].expression.arguments, shard=args[2];
  if (args.length!==4 || args[0].getText()!=='root' || !ts.isStringLiteral(args[1]) || !/^[a-z][a-z0-9_-]*$/.test(args[1].text)
      || !ts.isCallExpression(shard) || shard.expression.getText()!=='sha256.slice' || shard.arguments.length!==2
      || shard.arguments[0].getText()!=='0' || !ts.isNumericLiteral(shard.arguments[1]) || args[3].getText()!=='sha256') throw Error('Unsupported image shard layout');
  const width=Number(shard.arguments[1].text);
  if (!Number.isInteger(width) || width<1 || width>64) throw Error('Invalid image shard width');
  const io=read?.find(ts.isTryStatement);
  if(body('digest')?.[0]?.expression?.getText()!=="createHash('sha256').update(data).digest('hex')" ||
     io?.tryBlock.statements.length!==1 || io.tryBlock.statements[0].expression?.getText()!=='data = new Uint8Array(await readFile(normalizedImagePath(root, ref), { signal }))')
    throw Error('Unsupported image read or digest algorithm');
  const caught=io.catchClause?.block.statements;
  const missing=caught?.find(s=>ts.isIfStatement(s) && s.expression.getText()==="error instanceof Error && 'code' in error && error.code === 'ENOENT'");
  const corrupt=read?.find(s=>ts.isIfStatement(s) && s.expression.getText()==='digest(data) !== sha256');
  const mismatch=read?.find(s=>ts.isIfStatement(s) && s.expression.getText().includes('metadata.'));
  if (!missing || !corrupt || !mismatch || !ts.isBlock(mismatch.thenStatement) || mismatch.thenStatement.statements.length!==1)
    throw Error('Unsupported image verification');
  const fields=new Map([['metadata.mediaType','media_type'],['data.byteLength','bytes'],['metadata.width','width'],['metadata.height','height'],
    ['ref.mediaType','reference.media_type'],['ref.bytes','reference.bytes'],['ref.width','reference.width'],['ref.height','reference.height']]);
  function predicate(node){
    if(ts.isBinaryExpression(node) && node.operatorToken.kind===ts.SyntaxKind.BarBarToken)return predicate(node.left)+' || '+predicate(node.right);
    if(!ts.isBinaryExpression(node) || node.operatorToken.kind!==ts.SyntaxKind.ExclamationEqualsEqualsToken
       || !fields.has(node.left.getText()) || !fields.has(node.right.getText()))throw Error('Unsupported attachment comparison');
    return fields.get(node.left.getText())+' != '+fields.get(node.right.getText());
  }
  return [
    'use super::{AttachmentError, Code, ImageReference};','use std::path::{Path,PathBuf};','',
    "pub(crate) fn normalized_path<'a>(root: &Path, id: &'a str) -> Result<(PathBuf, &'a str), AttachmentError> {",
    '    let hash = id.strip_prefix('+JSON.stringify(prefix)+').filter(|hash| hash.len() == 64',
    "        && hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))",
    '        .ok_or_else(|| '+errorFactory(ensure[1].thenStatement)+')?;',
    '    Ok((root.join('+JSON.stringify(args[1].text)+').join(&hash[..'+width+']).join(hash), hash))','}','',
    'pub(super) fn read_error(error: std::io::Error) -> AttachmentError {',
    '    if '+errnoSystemBinding(tree,missing.expression)+'(&error) { '+errorFactory(missing.thenStatement)+' }',
    '    else { '+errorFactory(caught.at(-1))+' }','}','',
    'pub(super) fn corrupt_digest() -> AttachmentError { '+errorFactory(corrupt.thenStatement)+' }','',
    'pub(super) fn check_metadata(reference: &ImageReference, media_type: &str, bytes: u64, width: u32, height: u32) -> Result<(), AttachmentError> {',
    '    if '+predicate(mismatch.expression)+' {','        return Err('+errorFactory(mismatch.thenStatement.statements[0])+');','    }','    Ok(())','}',''
  ].join('\n');
}
