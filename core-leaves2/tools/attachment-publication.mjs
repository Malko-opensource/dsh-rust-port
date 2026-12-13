import ts from 'typescript';
import {createHash} from 'node:crypto';
import {rustString} from './contracts.mjs';
import {imageStorePath} from './image-store.mjs';

export const fileStorePath='packages/attachment/attachment-local/src/file-store.ts';
export const admissionPath='packages/attachment/attachment/src/admission.ts';
const storeMethods={
  commitPreparedImageFile:['invalid_prepared'],publishImmutableObject:['digest_mismatch'],
  publishImmutableObjectStream:[],publishImmutableAlias:['corrupt_object','write_failed'],
  stageImmutableObject:['write_failed'],publishStagedObject:['corrupt_object','write_failed'],
  digestFile:[],removeTemporary:[],syncDirectory:[],ensureDurableDirectory:[],ensureDurableHome:[],
};
const fileMethods={isWindowsDeviceName:[],utf8Prefix:[],fileLeafName:[],ensureFileReference:['invalid_file_ref'],
  storedFilePath:[],storedFileObjectPath:[],saveFileVerbatim:[],saveFileStreamVerbatim:[],
  readFileStreamVerbatim:['missing_file','read_failed','corrupt_file']};
const admissMethods={decodeCanonicalBase64:[],decodeBase64:[],saveInput:[],admitEncodedImages:[],admitEncodedFile:[]};
const shapes={'store':'10af3dadcd1e98b692e525ea16b8c7c31345a6fbd294137e2803f6065db97fdd','file-store':'58dff1e9370140f70c7facc7445c219f7f43684b3f4fc8c35ced289c4a4c0e07','admission':'dc350d57730a50a0a4f940a2876c049b8c12118d84a43d4e543d720e6f2cec40'};
function projectionHash(s) {
  const tree=ts.createSourceFile('projection.ts',s,ts.ScriptTarget.Latest,true);
  if(tree.parseDiagnostics.length)throw Error('Malformed attachment publication projection');
  return createHash('sha256').update(ts.createPrinter({removeComments:true,newLine:ts.NewLineKind.LineFeed}).printFile(tree)).digest('hex');
}
export function publicationContract(sources){
  const out=['use crate::error_classes::{NativeCause,NativeError,port_error_713e480fd4f9::AttachmentError};'],emitted=new Map();
  const emit=(key,code)=>{
    if(!emitted.has(key)){emitted.set(key,code);out.push(code);}
    else if(emitted.get(key)!==code)throw Error('Inconsistent attachment publication rule '+key);
  };
  function declareError(name,msg,code,hasCause) {
    if(!/^[A-Z][A-Z0-9_]+$/.test(code))throw Error('Unrecognized attachment error code');
    emit(name,'pub(super) fn '+name+'('+(hasCause?'cause: NativeCause':'')+') -> NativeError { AttachmentError(&'+rustString(msg)+'.into(), &'+rustString(code)+'.into(), '+(hasCause?'Some(cause)':'None')+') }');
  }
  for(const [id,path,methods,constants] of [['file-store',fileStorePath,fileMethods,['FILE_ID_PATTERN','WINDOWS_DEVICE_NAME']],
    ['store',imageStorePath,storeMethods,['durableHomes']],['admission',admissionPath,admissMethods,[]]]){
    const tree=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
    if(tree.parseDiagnostics.length)throw Error('Malformed '+path);
    const snippets=[],found=new Set(),seenVars=new Set();
    for(const stmt of tree.statements) {
      if(ts.isImportDeclaration(stmt)){
        snippets.push(stmt.getText(tree));continue;
      }
      if(ts.isVariableStatement(stmt)&&stmt.declarationList.declarations.some(d=>constants.includes(d.name.text))){
        snippets.push(stmt.getText(tree));stmt.declarationList.declarations.forEach(d=>seenVars.add(d.name.text));continue;
      }
      if(!ts.isFunctionDeclaration(stmt)||!Object.hasOwn(methods,stmt.name?.text)){
        if(id!=='store'&&!ts.isInterfaceDeclaration(stmt)&&!ts.isTypeAliasDeclaration(stmt))
          throw Error('Unreviewed attachment publication statement '+path);
        continue;
      }
      const name=stmt.name.text,errors=[...methods[name]],changes=[];
      const replace=(n,s)=>changes.push([n.getStart(tree)-stmt.getStart(tree),n.end-stmt.getStart(tree),s]);
      function visit(n) {
        if(ts.isNewExpression(n)&&n.expression.getText(tree)==='AttachmentError'){
          const [msg,code,cause]=n.arguments??[];
          if(name==='decodeCanonicalBase64'){
            if(!ts.isConditionalExpression(msg)||msg.condition.getText(tree)!=="code === 'INVALID_IMAGE_BASE64'"||code.getText(tree)!=='code')throw Error('Unknown base64 diagnostic');
            declareError('invalid_encoded_image',msg.whenTrue.text,'INVALID_IMAGE_BASE64',false);
            declareError('invalid_encoded_file',msg.whenFalse.text,'INVALID_FILE_BASE64',false);
            replace(msg.whenTrue,"'message'");replace(msg.whenFalse,"'message'");
          }else{
            const key=errors.shift();
            if(!key||!ts.isStringLiteral(msg)||!ts.isStringLiteral(code)||cause&&cause.getText(tree)!=='{ cause: error }')throw Error('Unexpected publication failure in '+name);
            declareError(key,msg.text,code.text,!!cause);replace(msg,"'message'");replace(code,"'code'");
          }
        }
        if(ts.isCallExpression(n)&&n.expression.getText(tree)==='join'&&['storedFilePath','storedFileObjectPath','stageImmutableObject'].includes(name)&&ts.isStringLiteral(n.arguments[1])){
          const dir=n.arguments[1],key={storedFilePath:'FILE_NAMES',storedFileObjectPath:'FILE_OBJECTS',stageImmutableObject:'STAGING'}[name];
          if(!/^[a-z][a-z0-9-]*$/.test(dir.text))throw Error('Invalid store directory');
          emit(key,'pub(super) const '+key+': &str = '+rustString(dir.text)+';');replace(dir,"'directory'");
          if(name!=='stageImmutableObject'){
            const slice=n.arguments[2];if(slice?.expression?.getText(tree)!=='sha256.slice'||slice.arguments[0].getText(tree)!=='0'||!ts.isNumericLiteral(slice.arguments[1]))throw Error('Unknown attachment shard');
            const width=Number(slice.arguments[1].text);if(width<1||width>64||!Number.isInteger(width))throw Error('Invalid attachment shard');
            emit(key+'_SHARD','pub(super) const '+key+'_SHARD: usize = '+width+';');replace(slice.arguments[1],'1');
          }
        }
        if(name==='fileLeafName'&&ts.isCallExpression(n)&&n.expression.getText(tree)==='utf8Prefix'){
          const cap=n.arguments[1];if(!ts.isNumericLiteral(cap)||!Number.isSafeInteger(Number(cap.text))||Number(cap.text)<1)throw Error('Invalid file name byte bound');
          emit('NAME_BYTES','pub(super) const NAME_BYTES: usize = '+Number(cap.text)+';');replace(cap,'1');
        }
        if(name==='readFileStreamVerbatim'&&ts.isPropertyAssignment(n)&&n.name.text==='highWaterMark'){
          const size=n.initializer;if(!ts.isBinaryExpression(size)||size.left.getText(tree)!=='1'||size.operatorToken.kind!==ts.SyntaxKind.LessThanLessThanToken||!ts.isNumericLiteral(size.right)||Number(size.right.text)>30)throw Error('Invalid read chunk bound');
          emit('CHUNK_BYTES','pub(super) const CHUNK_BYTES: usize = 1 << '+Number(size.right.text)+';');replace(size,'1');
        }
        ts.forEachChild(n,visit);
      }
      visit(stmt);if(errors.length)throw Error('Missing publication diagnostic in '+name);
      let chunk=stmt.getText(tree);
      for(const [a,b,s] of changes.sort((a,b)=>b[0]-a[0]))chunk=chunk.slice(0,a)+s+chunk.slice(b);
      snippets.push(chunk);found.add(name);
    }
    if(found.size!==Object.keys(methods).length||seenVars.size!==constants.length)throw Error('Missing publication declarations in '+path);
    // The file and admission modules are fully owned; a newly exported entry point must be reviewed.
    if(id!=='store'&&tree.statements.some(s=>s.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)&&
        !(ts.isFunctionDeclaration(s)&&found.has(s.name?.text))))throw Error('Unknown publication export '+path);
    const hash=projectionHash(snippets.join('\n'));if(hash!==shapes[id])throw Error('Unreviewed attachment publication flow '+id+' '+hash);
  }
  return out.join('\n')+'\n';
}
