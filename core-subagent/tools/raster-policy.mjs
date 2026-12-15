import ts from 'typescript';
import {createHash} from 'node:crypto';
import {rustString} from './contracts.mjs';
export const local='packages/attachment/attachment-local/src/';
export const geometryPath='packages/attachment/attachment/src/request-projection.ts';
const base='packages/attachment/attachment/src/index.ts';
const printer=ts.createPrinter({newLine:ts.NewLineKind.LineFeed,removeComments:true});
function tree(p,s){const t=ts.createSourceFile(p,s,ts.ScriptTarget.Latest,true);if(t.parseDiagnostics.length)throw Error('Invalid raster source '+p);return t;}
const snake=s=>s.replace(/[A-Z]/g,c=>'_'+c.toLowerCase());
const k=ts.SyntaxKind;
const ops=new Map([[k.PlusToken,'+'],[k.MinusToken,'-'],[k.AsteriskToken,'*'],[k.SlashToken,'/'],[k.GreaterThanEqualsToken,'>='],[k.GreaterThanToken,'>'],[k.EqualsEqualsEqualsToken,'=='],[k.AmpersandAmpersandToken,'&&']]);
// Closed fragment for numeric functions returning a {width,height} record.
// Optional numeric bounds with an Infinity default become Option<f64>.
export function lowerGeometry(source){
  const t=tree(geometryPath,source),out=['use super::{Dimensions,js_min,js_max,js_round};'];
  for(const fn of t.statements){
    if(ts.isInterfaceDeclaration(fn)&&fn.name.text==='ProjectedDimensions'&&fn.members.map(m=>m.name.text+':'+m.type.getText(t)).join(',')==='width:number,height:number')continue;
    if(!ts.isFunctionDeclaration(fn)||fn.type?.getText(t)!=='ProjectedDimensions'||!fn.body||!fn.modifiers?.some(m=>m.kind===k.ExportKeyword))throw Error('Unknown geometry declaration');
    const locals=new Set(),params=[],defaults=[];
    const name=n=>{if(!ts.isIdentifier(n)||!/^[a-z][a-zA-Z0-9]*$/.test(n.text))throw Error('Invalid geometry name');return 'v_'+snake(n.text);};
    for(const p of fn.parameters){const id=name(p.name);if(locals.has(id)||(p.type?p.type.kind!==k.NumberKeyword:!p.initializer)||p.dotDotDotToken||p.questionToken||p.initializer&&p.initializer.getText(t)!=='Infinity')throw Error('Unknown geometry parameter');
      locals.add(id);params.push(id+': '+(p.initializer?'Option<f64>':'f64'));if(p.initializer)defaults.push('let '+id+' = '+id+'.unwrap_or(f64::INFINITY);');}
    function expr(n){
      if(ts.isNumericLiteral(n)){
        const value=Number(n.text);
        if(!Number.isFinite(value))throw Error('Non-finite geometry literal');
        return value.toString()+'_f64';
      }
      if(ts.isIdentifier(n)){const id=name(n);if(locals.has(id))return id;}
      if(ts.isParenthesizedExpression(n))return '('+expr(n.expression)+')';
      if(ts.isBinaryExpression(n)&&ops.has(n.operatorToken.kind))return '('+expr(n.left)+' '+ops.get(n.operatorToken.kind)+' '+expr(n.right)+')';
      if(ts.isCallExpression(n)){
        const keys=n.arguments.map(expr),op=n.expression.getText(t);
        if(keys.length===1&&['Math.round','Math.floor','Math.sqrt'].includes(op))return op==='Math.round'?'js_round('+keys[0]+')':'('+keys[0]+').'+op.slice(5)+'()';
        if(['Math.max','Math.min'].includes(op)&&keys.length)return keys.reduce((a,b)=>'js_'+op.slice(5)+'('+a+', '+b+')');
      }
      if(ts.isConditionalExpression(n))return 'if '+expr(n.condition)+' { '+expr(n.whenTrue)+' } else { '+expr(n.whenFalse)+' }';
      if(ts.isObjectLiteralExpression(n)&&n.properties.map(p=>p.name?.text).sort().join(',')==='height,width'){
        return 'Dimensions { '+n.properties.map(p=>p.name.text+': '+expr(ts.isShorthandPropertyAssignment(p)?p.name:p.initializer)).join(', ')+' }';
      }
      throw Error('Unknown geometry expression '+n.getText(t));
    }
    function block(n){
      if(ts.isBlock(n)){
        const old=new Set(locals),body=n.statements.map(block).join('\n');locals.clear();for(const x of old)locals.add(x);
        return '{\n'+body+'\n}';
      }
      if(ts.isVariableStatement(n)&&n.declarationList.declarations.length===1){
        const decl=n.declarationList.declarations[0],id=name(decl.name),value=expr(decl.initializer);
        if(locals.has(id)||!(n.declarationList.flags&ts.NodeFlags.BlockScoped))throw Error('Invalid geometry local');locals.add(id);
        return 'let '+(n.declarationList.flags&ts.NodeFlags.Let?'mut ':'')+id+' = '+value+';';
      }
      if(ts.isReturnStatement(n))return 'return '+expr(n.expression)+';';
      if(ts.isIfStatement(n)&&!n.elseStatement)return 'if '+expr(n.expression)+' '+(ts.isBlock(n.thenStatement)?block(n.thenStatement):'{ '+block(n.thenStatement)+' }');
      if(ts.isWhileStatement(n)&&ts.isBlock(n.statement))return 'while '+expr(n.expression)+' '+block(n.statement);
      if(ts.isExpressionStatement(n)&&ts.isBinaryExpression(n.expression)){
        const b=n.expression;if(ts.isIdentifier(b.left)&&[k.EqualsToken,k.MinusEqualsToken].includes(b.operatorToken.kind))return expr(b.left)+' '+b.operatorToken.getText(t)+' '+expr(b.right)+';';
      }
      throw Error('Unknown geometry statement '+n.getText(t));
    }
    out.push('pub fn '+snake(fn.name.text)+'('+params.join(', ')+') -> Dimensions {',...defaults,...fn.body.statements.map(block),'}');
  }
  return '#![allow(unused_parens)]\n'+out.join('\n')+'\n';
}

const proof={
  image:'ece01051de94f2bbd9250a546a7da03a2997229f2fc4a6e3744dd3aea0e1b53e',normalization:'8b35bf6d1a33d7c476c574a4e2b40958fc300cf36f68db5a97de50b455f81d48',encoding:'8dc8c3f81650f92b77b556b97c53c392d547690ef2b7fbc44bdb9e29b2fcb45c',store:'dcca3de7db8380da5fa6731d23aa831b1302fd396ae4d7c17854655dc0e69cea',index:'5178b26079878a8c05c6197fd927bc5087c159714a8fd61b73a3df8744f8a321',batch:'92bbb1ca8054a43b4cb652f434adf42db97c2b214b7ddcfba2758159777793d9'
};
const errors={
  image:{imageMetadata:['unsupported_image'],probeImage:['bad_decode'],detectImage:['pixel_limit','side_limit','bad_decode']},
  normalization:{verifyNormalizedImage:['invalid_normalized']},
  store:{inspectMetadata:['empty_image','wrong_image_type'],prepareImageFile:['source_bytes']},
  batch:{assertMessageImages:['image_count','message_bytes']},
};
const storeMethods=['displayName','inspectMetadata','prepareImageFile','validateImageFile','saveImageFile'];
const indexMethods=['saveImages','saveImage','validateImage'];
export function rasterPolicy(sources){
  const out=[],emitted=new Map();
  function emit(key,code){if(emitted.has(key)&&emitted.get(key)!==code)throw Error('Ambiguous '+key);if(!emitted.has(key)){emitted.set(key,code);out.push(code);}}
  for(const group of Object.keys(proof)){
    const path=group==='batch'?base:local+group+'.ts',t=tree(path,sources.get(path).toString()),chunks=[];
    for(const n of t.statements){
      let nodes=[];
      if(group==='index'){
        if(ts.isClassDeclaration(n)&&n.name?.text==='LocalAttachmentStore')nodes=n.members.filter(m=>indexMethods.includes(m.name?.text));
        if(ts.isVariableStatement(n)&&n.declarationList.declarations[0].name.text.startsWith('DEFAULT_')&&!n.declarationList.declarations[0].name.text.startsWith('DEFAULT_REQUEST'))nodes=[n];
        if(ts.isVariableStatement(n)&&n.declarationList.declarations[0].name.text==='MAX_IMAGE_COMPRESSION_CONCURRENCY')nodes=[n];
      }else if(group==='batch'){
        if(ts.isFunctionDeclaration(n)&&n.name.text==='assertMessageImages')nodes=[n];
        if(ts.isClassDeclaration(n)&&n.name?.text==='AttachmentStore')nodes=n.members.filter(m=>m.name?.text==='validateImageBatch');
      }else if(group==='store'){if(ts.isFunctionDeclaration(n)&&storeMethods.includes(n.name.text))nodes=[n];}
      else nodes=[n];
      for(const stmt of nodes){
        const owner=stmt.name?.text,changes=[],diagnostics=[...(errors[group]?.[owner]??[])];
        const replace=(node,value)=>changes.push([node.getStart(t)-stmt.getStart(t),node.end-stmt.getStart(t),value]);
        function numeric(n){
          if(ts.isNumericLiteral(n))return Number(n.text);
          if(ts.isBinaryExpression(n)&&n.operatorToken.kind===k.AsteriskToken)return numeric(n.left)*numeric(n.right);
          throw Error('Unsupported numeric raster setting');
        }
        function visit(n){
          if(ts.isVariableDeclaration(n)&&group==='index'&&(n.name.text?.startsWith('DEFAULT_')||n.name.text==='MAX_IMAGE_COMPRESSION_CONCURRENCY')){
            const value=numeric(n.initializer);if(!Number.isSafeInteger(value)||value<1)throw Error('Invalid image default');
            emit(n.name.text,'pub(super) const '+n.name.text+': usize = '+value+';');replace(n.initializer,'1');
          }
          if(ts.isVariableDeclaration(n)&&n.name.text==='IMAGE_ENCODING_QUALITIES'){
            const a=n.initializer.expression;if(!ts.isArrayLiteralExpression(a))throw Error('Invalid encoding ladder');
            const qs=a.elements.map(numeric);if(!qs.length||qs.some(q=>!Number.isInteger(q)||q<1||q>100))throw Error('Invalid encoding qualities');
            emit('qs','pub const IMAGE_ENCODING_QUALITIES: &[i32] = &['+qs.join(', ')+'];');replace(a,'[]');
          }
          if(ts.isVariableDeclaration(n)&&n.name.text==='WEBP_ENCODING_EFFORT'){
            const effort=numeric(n.initializer);if(!Number.isInteger(effort)||effort<0||effort>6)throw Error('Invalid WebP effort');
            emit('effort','pub const WEBP_ENCODING_EFFORT: i32 = '+effort+';');replace(n.initializer,'0');
          }
          if(ts.isVariableDeclaration(n)&&n.name.text==='MEDIA_TYPES'){
            const rows=n.initializer.properties.map(p=>[p.name.text,p.initializer.text]);
            if(rows.some(([a,b])=>!a||!['image/png','image/jpeg','image/webp','image/gif'].includes(b)))throw Error('Invalid codec format');
            emit('media',"pub(super) fn media(s:&str)->Option<&'static str>{match s{"+rows.map(([a,b])=>rustString(a)+'=>Some('+rustString(b)+'),').join('')+'_=>None}}');replace(n.initializer,'{}');
          }
          if(ts.isNewExpression(n)&&n.expression.getText(t)==='AttachmentError'&&diagnostics.length){
            const label=diagnostics.shift(),[msg,code,cause]=n.arguments;
            if(!ts.isStringLiteral(msg)||!ts.isStringLiteral(code)||cause&&cause.getText(t)!=='{ cause: error }')throw Error('Unknown raster error');
            emit(label,'pub(super) const '+label.toUpperCase()+': (&str,&str) = ('+rustString(code.text)+','+rustString(msg.text)+');');replace(msg,"'message'");replace(code,"'code'");
          }
          ts.forEachChild(n,visit);
        }
        visit(stmt);if(diagnostics.length)throw Error('Missing error in '+owner);
        let s=stmt.getText(t);for(const [a,b,v] of changes.sort((x,y)=>y[0]-x[0]))s=s.slice(0,a)+v+s.slice(b);
        chunks.push(ts.isMethodDeclaration(stmt)?'class Owner { '+s+' }':s);
      }
    }
    const normalized=tree(path,chunks.join('\n'));
    const h=createHash('sha256').update(printer.printFile(normalized)).digest('hex');
    if(proof[group]!==h)throw Error('Unreviewed raster flow '+group+' '+h);
  }
  return out.join('\n')+'\n';
}
