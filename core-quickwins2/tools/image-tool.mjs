import ts from 'typescript';
import {createHash} from 'node:crypto';
import {rustString} from './contracts.mjs';
import {emitSegments,field,plain,propertyMap,schemaNode,readRoot} from './read-tool.mjs';

export const imageSource=readRoot+'read-image.ts';
export const contextSource='packages/core/tools/src/contracts.ts';
export const attachmentErrorSource='packages/attachment/attachment/src/error.ts';

const expressions=[
  ['no_route',['requestedPath']],['unsupported_route',['requestedPath','model']],
  ['deployment',['displayPath','mediaType']],['same_scale',['x']],['axis_scale',['x','y']],
  ['scaled',['image.originalDimensions.width','image.originalDimensions.height','advice']],
  ['envelope',['displayPath','image.mediaType','image.width','image.height','image.bytes','scaled']],
  ['save_error',['facts.displayPath','detail']],['dimension_limit',['attachments.imageLimits.maxImageDimension']],
  ['pixel_limit',['attachments.imageLimits.maxImagePixels']],['unsupported_type',['mediaType']],
  ['signature_mismatch',['mediaType']],['extension_mismatch',['extension','mediaType']],
  ['unsupported_extension',['args.file_path','extension']],['no_store',['args.file_path']],
  ['unknown_content',['target.displayPath']],['call_title',['args.file_path']],
];
function printedHash(node) {
  return createHash('sha256').update(ts.createPrinter({removeComments:true,newLine:ts.NewLineKind.LineFeed}).printNode(ts.EmitHint.Unspecified,node,node.getSourceFile())).digest('hex');
}
function source(sources,path) {
  const tree=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  if(tree.parseDiagnostics.length)throw Error('Malformed '+path);
  return tree;
}
function unwrapped(n) { return ts.isAsExpression(n)?n.expression:n; }
function textExpression(n) {
  if(ts.isStringLiteral(n))return n.text;
  if(ts.isBinaryExpression(n)&&n.operatorToken.kind===ts.SyntaxKind.PlusToken)return textExpression(n.left)+textExpression(n.right);
  throw Error('Invalid tool description');
}
export function imageToolContract(sources) {
  const tree=source(sources,imageSource),out=['use crate::wire::WireText;'],changes=[];
  const replace=(n,s)=>changes.push([n.getStart(tree),n.end,s]);
  const literal=(name,value)=>out.push('pub(super) const '+name+': &str = '+rustString(value)+';');
  const vars=new Map(tree.statements.filter(ts.isVariableStatement).flatMap(s=>Array.from(s.declarationList.declarations,d=>[d.name.getText(tree),unwrapped(d.initializer)])));
  const extensions=vars.get('IMAGE_EXTENSIONS');
  out.push("pub(super) fn by_extension(value: &str) -> Option<&'static str> {","    match value {");
  for(const [ext,media] of Object.entries(plain(extensions))){
    if(!/^\.[a-z0-9]+$/.test(ext)||!['image/png','image/jpeg','image/webp','image/gif'].includes(media))throw Error('Unsupported image extension');
    out.push('        '+rustString(ext)+' => Some('+rustString(media)+'),');
  }
  out.push('        _ => None,','    }','}');
  replace(extensions,'{}');
  for(const name of ['PNG_SIGNATURE','JPEG_SIGNATURE']){
    const arr=vars.get(name);
    if(!ts.isArrayLiteralExpression(arr)||!arr.elements.length||arr.elements.some(e=>!ts.isNumericLiteral(e)||!Number.isInteger(Number(e.text))||Number(e.text)>255))throw Error('Invalid '+name);
    out.push('pub(super) const '+name+': &[u8] = &['+arr.elements.map(e=>Number(e.text)).join(', ')+'];');replace(arr,'[]');
  }
  const imageSchema=vars.get('IMAGE_VALUE_SCHEMA');
  replace(imageSchema,'{}');
  let index=0;
  function visit(n){
    if(ts.isTemplateExpression(n)){
      const [name,expected]=expressions[index++]??[];
      const exprs=n.templateSpans.map(s=>s.expression.getText(tree));
      if(JSON.stringify(exprs)!==JSON.stringify(expected))throw Error('Unsupported image template '+exprs.join(','));
      const params=expected.map(x=>x.split('.').at(-1));
      const pieces=[n.head.text,...n.templateSpans.flatMap((s,i)=>[{arg:params[i]},s.literal.text])];
      out.push(emitSegments(name,params,pieces));
      replace(n,"'__template__'");
    }
    if(ts.isCallExpression(n)&&n.expression.getText(tree)==='defineTool'){
      const def=n.arguments[0],schema=field(field(def,'output'),'schema'),props=field(schema,'properties');
      const descr=field(def,'description'),parameters=field(def,'parameters');
      const output=Object.fromEntries(schema.properties.filter(p=>p.name.text!=='properties').map(p=>[p.name.text,plain(p.initializer)]));
      output.properties=Object.fromEntries(props.properties.map(p=>[p.name.text,plain(p.initializer.getText(tree)==='IMAGE_VALUE_SCHEMA'?imageSchema:p.initializer)]));
      literal('DESCRIPTOR',JSON.stringify({name:plain(field(def,'name')),description:textExpression(descr),parameters:{type:'object',...propertyMap(plain(parameters))},output:{schema:schemaNode(output)}}));
      replace(descr,"'__description__'");replace(parameters,'{}');replace(schema,'{}');
    }
    if(ts.isStringLiteral(n)){
      const cases={'file_path must be a non-empty string':'EMPTY_PATH'};
      if(n.parent&&ts.isReturnStatement(n.parent)&&ts.isCaseClause(n.parent.parent)){
        const code=n.parent.parent.expression.text;
        if(code==='IMAGES_TOO_LARGE'||code==='INVALID_IMAGE')literal(code,n.text);
      }
      if(ts.isConditionalExpression(n.parent)&&n.parent.whenTrue===n&&n.parent.condition.getText(tree).includes('/16-bit PNG/iu'))literal('BIT_DEPTH',n.text);
      if(Object.hasOwn(cases,n.text))literal(cases[n.text],n.text);
    }
    ts.forEachChild(n,visit);
  }
  visit(tree);
  let normalized=tree.text;
  for(const [a,b,s] of changes.sort((a,b)=>b[0]-a[0]))normalized=normalized.slice(0,a)+s+normalized.slice(b);
  const flow=ts.createSourceFile(imageSource,normalized,ts.ScriptTarget.Latest,true),hash=printedHash(flow);
  if(index!==expressions.length||flow.parseDiagnostics.length||hash!=='f294597df69b77344d978d7141c3dd0cecdf85c66dd1d70effc37277c9146d62')throw Error('Unreviewed image flow '+hash);
  const contracts=source(sources,contextSource);
  const cls=contracts.statements.find(n=>ts.isClassDeclaration(n)&&n.name?.text==='ToolContextUnavailableError');
  if(!cls||printedHash(cls)!=='9880b1f3d335066cb540707bb784df1816c06883cd630939e03fe622b219b51a')throw Error('Unreviewed tool context error '+(cls&&printedHash(cls)));
  const guards=source(sources,attachmentErrorSource);
  for(const domain of ['ATTACHMENT_ERROR_CODES','IMAGE_ADMISSION_ERROR_CODES']){
    const setName=domain.slice(0,-1)+'_SET';
    const declaration=guards.statements.filter(ts.isVariableStatement).flatMap(s=>[...s.declarationList.declarations]).find(d=>d.name.getText(guards)===setName);
    const init=declaration?.initializer;
    if(!init||!ts.isNewExpression(init)||init.expression.getText(guards)!=='Set'||init.arguments?.length!==1||init.arguments[0].getText(guards)!==domain)
      throw Error('Unreviewed attachment error membership '+setName);
  }
  for(const [name,hash] of [['isAttachmentError','a0a457ce7ac81f90986bac2ed26a51c300d90acda3d1474251daf579071cf12d'],['isImageAdmissionError','d08995d3d53689dbcc93e5030cf16426fe547d156af453f48235177e1ece6e41']]){
    const guard=guards.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text===name);
    if(!guard||printedHash(guard)!==hash)throw Error('Unreviewed attachment error guard '+name+' '+(guard&&printedHash(guard)));
  }
  return out.join('\n')+'\n';
}
