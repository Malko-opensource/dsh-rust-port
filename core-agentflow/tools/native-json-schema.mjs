import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import ts from 'typescript';
import {binding,untyped} from './electron-forwarding-shape.mjs';
import {rustString} from './contracts.mjs';
import {schemaCompiler} from './native-json-schema-language.mjs';

export const nativeJsonSchemaTarget='runtime/src/native_json_schema/catalog.rs';
export const speechInputs=['speech-to-text-deepseek','text-to-speech-deepseek'].map(x=>'packages/experimental/'+x+'/src/request.ts');
const families=['account/deepseek-account','api/settings-controller','client/connection','core/system-prompt','interaction/action-cards',
  'interaction/user-questions','llm/token-meter','preset/agent-preset-registry','session/session-stats','session/session-title','session-query/session-query'];
export function nativeJsonSchemaInput(path) {
  return path.endsWith('.ts')&&!path.endsWith('.d.ts')&&(speechInputs.includes(path)||
    ['packages/session/session-persistence-sqlite/src/vacuum.ts','packages/core/agent/src/model-selection.ts'].includes(path)||
    families.some(f=>path.startsWith('packages/'+f+'/src/')&&!path.includes('/src/client/')&&!path.includes('/tests/')));
}
const sha=(raw,alg='sha256')=>createHash(alg).update(raw).digest('hex');
const gitBlob=b=>createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');
const asRust=(path,name)=>'S_'+sha(path+'#'+name).slice(0,18).toUpperCase();

function validateLock(upstream) {
  const pinned=JSON.parse(readFileSync(new URL('../package-lock.json',import.meta.url))).packages['node_modules/zod'];
  const installed=createRequire(import.meta.url)('zod/package.json');
  if(installed.version!=='4.6.6'||pinned.version!==installed.version||
      !upstream?.toString().includes('  zod@'+pinned.version+':\n    resolution: {integrity: '+pinned.integrity+'}'))
    throw Error('Unrecognized Zod release or package integrity');
}

function observations(call,file,checker) {
  const parent=call.parent,fields=new Set();
  if(ts.isPropertyAccessExpression(parent)&&parent.expression===call)fields.add(parent.name.text);
  else if(ts.isVariableDeclaration(parent)&&ts.isIdentifier(parent.name)&&parent.parent.flags&ts.NodeFlags.Const){
    const walk=n=>{
      if(ts.isTypeNode(n))return;
      if(ts.isIdentifier(n)&&n!==parent.name&&binding(n,checker)===parent){
        const p=n.parent;
        fields.add(ts.isPropertyAccessExpression(p)&&p.expression===n?p.name.text:'escape');
      }
      ts.forEachChild(n,walk);
    };
    walk(file);
  }else fields.add('escape');
  return [...fields].sort();
}

function sourceRow(path,raw) {
  const file=ts.createSourceFile(path,raw.toString(),ts.ScriptTarget.Latest,true);
  if(file.parseDiagnostics.length)throw Error('Invalid original schema source '+path);
  const {compile,checker,locals,changed}=schemaCompiler(file);
  const declarations=[],byDecl=new Map(),calls=[];
  for(const [decl,expr] of locals){
    if(changed.has(decl))continue;
    const code=compile(expr);
    if(!code)continue;
    const info={name:decl.name.text,start:expr.getStart(file),end:expr.end,schema:code,constant:asRust(path,decl.name.text)};
    declarations.push(info);byDecl.set(decl,info);
  }
  function visit(n){
    if(ts.isTypeNode(n))return;
    if(ts.isCallExpression(n)&&!n.questionDotToken&&n.arguments.length===1&&ts.isPropertyAccessExpression(n.expression)&&
        !n.expression.questionDotToken&&n.expression.name.text==='safeParse'){
      const r=untyped(n.expression.expression);
      const decl=ts.isIdentifier(r)?byDecl.get(binding(r,checker)):undefined;
      if(decl) {
        const observed=observations(n,file,checker);
        calls.push({binding:decl.name,start:n.getStart(file),end:n.end,observed,
          outputOnly:observed.length>0&&observed.every(o=>o==='data'||o==='success')});
      }
    }
    ts.forEachChild(n,visit);
  }
  visit(file);
  return {file,row:{path,gitBlob:gitBlob(raw),source:'upstream/native-json-schema/'+path,declarations,calls}};
}

function speechContract(file,kind,row) {
  const {checker,locals}=schemaCompiler(file);
  const fn=kind===0?'classify':'serviceMessage';
  const expected=['574c7b4b63fe2cad952a7535e5352e7e738b6bdd35a6e3bbe74a6c7db72be347','6dcbb0949b69f244753237244de0b10ff317568c34e65d605b6e3484087f4065'];
  const owner=file.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name?.text===fn);
  const printer=ts.createPrinter({removeComments:true,newLine:ts.NewLineKind.LineFeed});
  if(!owner||sha(printer.printNode(ts.EmitHint.Unspecified,owner,file))!==expected[kind])throw Error('Unreviewed original speech response '+fn);
  const terms=new Map(file.statements.filter(s=>ts.isVariableStatement(s)&&s.declarationList.flags&ts.NodeFlags.Const)
    .flatMap(s=>s.declarationList.declarations.map(d=>[d.name.getText(file),d.initializer])));
  function limit(name){
    const expr=terms.get(name);
    function integer(n){if(n&&ts.isNumericLiteral(n))return Number(n.text);
      if(n&&ts.isBinaryExpression(n)&&n.operatorToken.kind===ts.SyntaxKind.AsteriskToken)return integer(n.left)*integer(n.right);
      return NaN;}
    const n=integer(expr);
    if(!Number.isSafeInteger(n)||n<0||n>0xffff_ffff)throw Error('Unrecognized speech limit '+name);
    return n;
  }
  const lines=[];
  const schema=(key,constant)=>{
    const candidate=row.declarations.find(d=>d.name===key);
    const expected=key==='recognized'?'Schema::Object(&[("text", Schema::Text(0), false), ("duration_ms", Schema::Number, true)])':
      'Schema::Object(&[("error", Schema::Object(&[("message", Schema::Text(0), false)]), false)])';
    if(candidate?.schema!==expected||!row.calls.some(c=>c.binding===key&&c.outputOnly&&c.start>=owner.getStart(file)&&c.end<=owner.end))throw Error('Missing response validator '+key);
    const declaration=[...locals.keys()].find(d=>d.name.text===key);
    // This consumer must see the same schema and method throughout its
    // lifetime. A published schema or an escape to arbitrary code is unproven.
    if(declaration.parent.parent.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword))throw Error('Unexpected public speech schema '+key);
    function uses(n) {
      if(ts.isTypeNode(n))return;
      if(ts.isIdentifier(n)&&n!==declaration.name&&binding(n,checker)===declaration){
        const p=n.parent;
        if(!ts.isPropertyAccessExpression(p)||p.expression!==n||p.name.text!=='safeParse'||
            !ts.isCallExpression(p.parent)||p.parent.expression!==p||p.parent.getStart(file)<owner.getStart(file)||p.parent.end>owner.end)
          throw Error('Unreviewed speech schema reference '+key);
      }
      ts.forEachChild(n,uses);
    }
    uses(file);
    lines.push('pub(super) const '+constant+': &Schema = '+candidate.constant+';');
  };
  if(kind===0){
    schema('recognized','RECOGNIZED');schema('failure','RECOGNITION_FAILURE');
    const init=terms.get('STATUS_FAILURES'),arg=init?.arguments?.[0];
    if(!init||!ts.isNewExpression(init)||init.expression.getText(file)!=='Map'||init.arguments.length!==1||!arg||!ts.isArrayLiteralExpression(arg))throw Error('Unrecognized speech status table');
    const table=new Map();
    for(const pair of arg.elements){
      if(!ts.isArrayLiteralExpression(pair)||pair.elements.length!==2||!ts.isNumericLiteral(pair.elements[0])||!ts.isStringLiteral(pair.elements[1]))throw Error('Invalid speech status');
      const code=Number(pair.elements[0].text);if(!Number.isInteger(code)||code<100||code>599)throw Error('Invalid HTTP status');
      table.set(code,pair.elements[1].text);
    }
    lines.push('pub(super) fn recognition_code(status: u16) -> &\'static str {','    match status {',
      ...[...table].map(([k,v])=>'        '+k+' => '+rustString(v)+','),'        _ => "service-error",','    }','}',
      'pub(super) const RECOGNITION_MESSAGE_LIMIT: usize = '+limit('MESSAGE_LIMIT')+';');
  }else{
    schema('failure','SYNTHESIS_FAILURE');
    lines.push('pub(super) const SYNTHESIS_MESSAGE_LIMIT: usize = '+limit('MESSAGE_LIMIT')+';',
      'pub(super) const SYNTHESIS_ERROR_LIMIT: usize = '+limit('ERROR_BODY_LIMIT')+';');
  }
  return lines;
}

export function nativeJsonSchemas(sources,{eligible,upstreamLock}){
  validateLock(upstreamLock);
  const rows=[],inputs=[],speech=[],lines=['// Generated Zod JSON validators for pinned original declarations.','use super::Schema;'];
  for(const p of [...eligible].filter(nativeJsonSchemaInput).sort()){
    const raw=sources.get(p);
    if(!raw)throw Error('Missing native schema candidate '+p);
    inputs.push({path:p,source:'upstream/native-json-schema/'+p,gitBlob:gitBlob(Buffer.from(raw))});
    if(!raw.includes('zod'))continue;
    const {file,row}=sourceRow(p,Buffer.from(raw));
    if(!row.declarations.length)continue;
    const kind=speechInputs.indexOf(p);
    if(kind>=0){speech[kind]=speechContract(file,kind,row);row.response=kind===0?'recognition-classification':'bounded-synthesis-error';}
    rows.push(row);
    for(const d of row.declarations){
      lines.push('#[doc = '+rustString(p+'#'+d.name)+']','const '+d.constant+': &Schema = &'+d.schema+';');
    }
  }
  if(!speech[0]||!speech[1])throw Error('Missing original speech response owners');
  lines.push(...speech.flat(),'pub fn lookup(path: &str, binding: &str) -> Option<&\'static Schema> {','    match (path, binding) {');
  for(const row of rows)for(const d of row.declarations)lines.push('        ('+rustString(row.path)+', '+rustString(d.name)+') => Some('+d.constant+'),');
  lines.push('        _ => None,','    }','}');
  const calls=rows.flatMap(r=>r.calls);
  return {rows,inputs,code:lines.join('\n')+'\n',target:nativeJsonSchemaTarget,coverage:{candidates:inputs.length,sources:rows.length,declarations:rows.reduce((n,r)=>n+r.declarations.length,0),
    directSafeParse:calls.length,outputOnly:calls.filter(c=>c.outputOnly).length,speechConsumers:2,completeModules:0}};
}
