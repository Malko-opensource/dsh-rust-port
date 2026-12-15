import ts from 'typescript';
import {createHash} from 'node:crypto';
import {rustString} from './contracts.mjs';
import {wireModuleId} from './wire-catalog.mjs';

export const readRoot='packages/fs/tool-fs/src/';
export const toolSchemaSource='packages/core/tools/src/schema.ts';
export const languageSource='packages/util/code-language/src/index.ts';
const shapes={'read': '0d2be2c1d9cddecce648dd4a7f00342ef12eb52cac3c0a94ceaafd4914b8c893','read-render':'e85d47f42cf50f322e8313844f6fed6846292c5f59a60fb349c8a874fc356a4a','read-target':'424eaa5c6f9755444ba9cdc0f8204f12976f29279f315b64bafbe8a8268cc7d5','session-cwd':'bb8717d4d18e44db66025db5294fca1f0afc73798f6e71056486cb4d9157f5fc','language':'4874395f6214ae03d1d776d0d59d9f091bf0c636bf6cc1907e98dfc158b2705a'};
const templates={
  read:[
    ['positive',[['name','name']]],['limit_error',[['maxLimit','limit']]],
    ['limit_description',[['caps.limit','limit']]],
    ['call_range',[['offset ?? 1','first'],['(offset ?? 1) + limit - 1','last']]],
    ['call_start',[['offset','first']]],['call_title',[['args.file_path','path'],['window','range']]],
  ],
  'read-target':[['missing',[['target.displayPath','path']]],['non_file',[['target.displayPath','path']]]],
  'read-render':[
    ['truncate',[['line.substring(0, maxLineLength)','prefix'],['maxLineLength','cap']]],
    ['past_end',[['request.offset','offset'],['displayPath','path'],['acc.totalLines','total']]],
    ['capped',[['outcome.offset','offset'],['endLine','end'],['endLine + 1','next']]],
    ['more',[['outcome.offset','offset'],['endLine','end'],['outcome.totalLines','total'],['endLine + 1','next']]],
    ['end_of_file',[['outcome.totalLines','total']]],
    ['with_footer',[['@numbered-lines','lines'],['footer','footer']]],
    ['numbered',[['line.number','number'],['line.text','text']]],
    ['envelope',[['displayPath','path'],['body','body']]],
  ],
};
export function field(obj,key) {
  const entry=obj?.properties?.find(p=>p.name?.getText()===key);
  if(!entry?.initializer)throw Error('Missing read descriptor field '+key);
  return entry.initializer;
}
export function plain(node) {
  if(ts.isObjectLiteralExpression(node))return Object.fromEntries(node.properties.map(p=>{
    if(!ts.isPropertyAssignment(p))throw Error('Dynamic read descriptor property');
    return [p.name.text,plain(p.initializer)];
  }));
  if(ts.isArrayLiteralExpression(node))return node.elements.map(plain);
  if(ts.isStringLiteral(node))return node.text;
  if(ts.isTemplateExpression(node)&&node.templateSpans.length===1&&node.templateSpans[0].expression.getText()==='caps.limit')return null;
  if(node.kind===ts.SyntaxKind.TrueKeyword)return true;
  if(node.kind===ts.SyntaxKind.FalseKeyword)return false;
  throw Error('Unsupported read descriptor '+node.getText().slice(0,90));
}
// Lower the declared read schema's object, array and scalar DSL into exactly
// the JSON Schema consumed by the registry. Required flags belong to the parent.
export function schemaNode(spec) {
  const {required: _flag,properties,items,...node}=spec;
  if(properties)Object.assign(node,propertyMap(properties));
  if(items)node.items=schemaNode(items);
  return node;
}
export function propertyMap(input) {
  const properties={},required=[];
  for(const [key,value] of Object.entries(input)){
    if(value.required===true)required.push(key);
    properties[key]=schemaNode(value);
  }
  return required.length?{properties,required}:{properties};
}
function numeric(node) {
  if(ts.isNumericLiteral(node))return Number(node.text);
  if(ts.isBinaryExpression(node)&&node.operatorToken.kind===ts.SyntaxKind.AsteriskToken)
    return numeric(node.left)*numeric(node.right);
  throw Error('Unsupported read bound');
}
export function emitSegments(name,params,parts) {
  const out=['pub(super) fn '+name+'('+params.map(p=>p+': &[u16]').join(', ')+') -> WireText {','    let mut out = Vec::new();'];
  for(const part of parts) {
    if(typeof part!=='string')out.push('    out.extend_from_slice('+part.arg+');');
    else if(part && part.isWellFormed())out.push('    out.extend('+rustString(part)+'.encode_utf16());');
    else if(part)out.push('    out.extend_from_slice(&['+Array.from({length:part.length},(_,i)=>part.charCodeAt(i)).join(',')+']);');
  }
  return [...out,'    WireText(out)','}'].join('\n');
}
export function readToolContract(sources) {
  const out=['use crate::wire::WireText;'];
  for(const [file,expect] of Object.entries(shapes)) {
    const path=file==='language'?languageSource:readRoot+file+'.ts',source=sources.get(path).toString();
    const tree=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true),changes=[];
    if(tree.parseDiagnostics.length)throw Error('Malformed read source '+path);
    const replace=(node,data)=>changes.push([node.getStart(tree),node.end,data]);
    const queue=[...(templates[file]??[])];
    let foundDescriptor=false;
    function visit(node) {
      if(ts.isTemplateExpression(node)) {
        const spec=queue.shift();
        if(!spec)throw Error('Unexpected read template '+file);
        const [name,mapping]=spec, params=new Map(mapping),seen=new Set(),parts=[node.head.text];
        replace(node.head,'`HEAD${');
        for(const span of node.templateSpans) {
          const e=span.expression.getText(tree);
          const param=params.get(name==='with_footer'&&e.startsWith('outcome.lines.map(')?'@numbered-lines':e);
          if(!param)throw Error('Unrecognized '+name+' expression '+e);
          parts.push({arg:param},span.literal.text);seen.add(param);
          replace(span.literal,ts.isTemplateTail(span.literal)?'}TAIL`':'}MID${');
        }
        if(seen.size!==params.size)throw Error('Missing read template expression '+name);
        // The scalar converter emits the complete truncateLine body.
        if(name!=='truncate')out.push(emitSegments(name,[...params.values()],parts));
      }
      if(ts.isVariableDeclaration(node)&&['READ_LIMIT','STREAM_MIN_SIZE','READ_MAX_BYTES','READ_MAX_LINE_LENGTH'].includes(node.name.getText(tree))) {
        const n=numeric(node.initializer);if(!Number.isSafeInteger(n)||n<=0)throw Error('Invalid read cap');
        out.push('pub const '+node.name.getText(tree)+': f64 = '+n+'.0;');replace(node.initializer,'1');
      }
      if(file==='read'&&ts.isCallExpression(node)&&node.expression.getText(tree)==='defineTool'){
        const def=node.arguments[0], descriptor=Object.fromEntries(['name','guidance','description','parameters'].map(k=>[k,plain(field(def,k))]));
        descriptor.parameters={type:'object',...propertyMap(descriptor.parameters)};
        descriptor.output={schema:schemaNode(plain(field(field(def,'output'),'schema')))};
        out.push('pub(super) const DESCRIPTOR: &str = '+rustString(JSON.stringify(descriptor))+';');
        foundDescriptor=true;
      }
      if(file==='read'&&ts.isStringLiteral(node)&&node.text==='file_path must be a non-empty string')
        out.push('pub(super) const EMPTY_PATH: &str = '+rustString(node.text)+';');
      ts.forEachChild(node,visit);
    }
    visit(tree);
    if(queue.length || (file==='read'&&!foundDescriptor))throw Error('Missing read definitions');
    if(file==='language') {
      function decl(name) {
        const value=tree.statements.filter(ts.isVariableStatement).flatMap(s=>[...s.declarationList.declarations]).find(d=>d.name.getText(tree)===name);
        if(!value)throw Error('Missing '+name);return value.initializer;
      }
      const ext=decl('LANGUAGE_EXTENSIONS'),short=decl('SHORT_BY_LANGUAGE'),over=decl('READ_LANG_BY_EXTENSION');
      const groups=plain(ext),alias=plain(short),overrides=new Map(plain(over.arguments[0])),ids=new Map();
      for(const [lang,extensions] of Object.entries(groups)) {
        if(typeof alias[lang]!=='string'||!Array.isArray(extensions))throw Error('Unknown read language '+lang);
        for(const key of extensions){
          if(typeof key!=='string'||!key.isWellFormed())throw Error('Unsupported code extension');
          ids.set(key,lang);
        }
      }
      for(const key of overrides.keys())if(!ids.has(key))throw Error('Unknown language override '+key);
      out.push('pub const CODE_HIGHLIGHT_EXTENSIONS: &[&str] = &['+[...ids.keys()].map(rustString).join(', ')+'];',
        'pub(super) fn language_entry(extension: &str) -> Option<(&\'static str, &\'static str)> {','    match extension {',
        ...[...ids].map(([ext,lang])=>'        '+rustString(ext)+' => Some(('+rustString(lang)+', '+rustString(overrides.get(ext)??alias[lang])+')),'),
        '        _ => None,','    }','}');
      replace(ext,'{}');replace(short,'{}');replace(over.arguments[0],'[]');
    }
    let normalized=source;
    for(const [a,b,value] of changes.sort((x,y)=>y[0]-x[0]))normalized=normalized.slice(0,a)+value+normalized.slice(b);
    const ast=ts.createSourceFile(path,normalized,ts.ScriptTarget.Latest,true);
    if(ast.parseDiagnostics.length)throw Error('Invalid normalized read AST '+file);
    const actual=createHash('sha256').update(ts.createPrinter({removeComments:true,newLine:ts.NewLineKind.LineFeed}).printFile(ast)).digest('hex');
    if(actual!==expect)throw Error('Unreviewed read flow '+file+' '+actual);
  }
  const schema=ts.createSourceFile(toolSchemaSource,sources.get(toolSchemaSource).toString(),ts.ScriptTarget.Latest,true);
  const cls=schema.statements.find(s=>ts.isClassDeclaration(s)&&s.name?.text==='ToolArgsError');
  const ctor=cls?.members.find(ts.isConstructorDeclaration),[sup,setName,setFields]=ctor?.body?.statements??[];
  if(cls?.heritageClauses?.[0]?.types[0]?.expression.getText(schema)!=='HarnessError'||ctor.body.statements.length!==3||
     sup?.expression?.expression?.kind!==ts.SyntaxKind.SuperKeyword||setName?.expression?.left?.getText(schema)!=='this.name'||
     setFields?.expression?.getText(schema)!=='this.violations = violations')throw Error('Unsupported tool argument error class');
  const [msg,code]=sup.expression.arguments, name=setName.expression.right;
  if(!ts.isTemplateExpression(msg)||msg.templateSpans.length!==1||msg.templateSpans[0].expression.getText(schema)!=="violations.join('; ')"||
    !ts.isStringLiteral(code)||!ts.isStringLiteral(name))throw Error('Unsupported tool argument diagnostic');
  out.push('pub(super) const ARG_ERROR_CODE: &str = '+rustString(code.text)+';',
    'pub(super) const ARG_ERROR_NAME: &str = '+rustString(name.text)+';',
    emitSegments('args_error',['issues'],[msg.head.text,{arg:'issues'},msg.templateSpans[0].literal.text]));
  const wire=p=>'crate::wire_records::'+wireModuleId(readRoot+p+'.ts')+'::';
  out.push('pub use '+wire('read-render')+'{T_FileTextLine as Line,T_ReadWindow as ReadWindow,T_WindowResult as Window,T_FileReadOutcome as FileReadOutcome,T_FsReadMeta as ReadMeta};',
    'pub use '+wire('read')+'T_ReadToolCaps as Caps;');
  return out.join('\n')+'\n';
}
