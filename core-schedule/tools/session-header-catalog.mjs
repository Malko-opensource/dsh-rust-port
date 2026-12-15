import ts from 'typescript';
import {createHash} from 'node:crypto';
import {inclusiveRangeDecoder} from './inclusive-range-decoder.mjs';
import {recordKeyGuards} from './record-key-guards.mjs';
import {wireModuleId} from './wire-catalog.mjs';
import {rustString} from './contracts.mjs';

export const formatRoot = 'packages/session/session-format/src/';
export const assembly = 'packages/session/session-format-catalog/src/generated.ts';
export const releaseRoot = from => 'packages/session/session-format-v'+from+'-to-v'+(from+1)+'/src/';

function need(condition,message) {
  if (!condition) throw Error('Unsupported released header '+message);
}
function property(object,name) {
  while (ts.isSatisfiesExpression(object) || ts.isAsExpression(object) || ts.isParenthesizedExpression(object)) object=object.expression;
  need(ts.isObjectLiteralExpression(object),'object containing '+name);
  const field=object.properties.find(item=>item.name?.text===name);
  need(field,name);
  return field;
}
function binding(tree,name) {
  for(const stmt of tree.statements) if(ts.isVariableStatement(stmt))
    for(const item of stmt.declarationList.declarations) if(item.name.text===name) return item.initializer;
  throw Error('Missing released header binding '+name);
}
function strings(tree,name,utf16=false) {
  let init=binding(tree,name);
  if(ts.isAsExpression(init)) init=init.expression;
  need(ts.isArrayLiteralExpression(init) && init.elements.every(ts.isStringLiteral),name);
  return '&['+init.elements.map(i=>utf16?'&['+Array.from({length:i.text.length},(_,p)=>i.text.charCodeAt(p)+'u16').join(', ')+']':rustString(i.text)).join(', ')+']';
}
function number(node) {
  need(ts.isNumericLiteral(node) && Number.isSafeInteger(Number(node.text)), 'version');
  return Number(node.text);
}
function identifiers(node) {
  need(ts.isArrayLiteralExpression(node) && node.elements.every(ts.isIdentifier), 'inventory');
  return node.elements.map(i=>i.text);
}

// Only accept released header updates whose entire return is a spread of the
// validated source, a version write and optional string-to-string substitutions.
function headerEdits(method,from,to) {
  const data=method.parameters[0].name.text;
  const [guard,result]=method.body.statements;
  const validator=from===0 ? 'assertHeaderVersion' : 'assertReleasedV'+from+'Header';
  need(method.body.statements.length===2 && ts.isExpressionStatement(guard) &&
    ts.isCallExpression(guard.expression) && guard.expression.expression.text===validator &&
    guard.expression.arguments[0]?.text===data &&
    (from===0 ? guard.expression.arguments.length===2 && number(guard.expression.arguments[1])===0 : guard.expression.arguments.length===1),'source validator');
  need(ts.isReturnStatement(result) && ts.isObjectLiteralExpression(result.expression),'return');
  const [base,version,...changes]=result.expression.properties;
  need(ts.isSpreadAssignment(base) && base.expression.text===data && ts.isPropertyAssignment(version) &&
    version.name.text==='version' && number(version.initializer)===to,'version rewrite');
  const ops=[];
  for(const change of changes) {
    need(ts.isSpreadAssignment(change) && ts.isParenthesizedExpression(change.expression),'conditional spread');
    const choice=change.expression.expression;
    need(ts.isConditionalExpression(choice) && ts.isBinaryExpression(choice.condition) &&
      choice.condition.operatorToken.kind===ts.SyntaxKind.EqualsEqualsEqualsToken &&
      ts.isPropertyAccessExpression(choice.condition.left) && choice.condition.left.expression.text===data &&
      ts.isStringLiteral(choice.condition.right) && ts.isObjectLiteralExpression(choice.whenTrue) &&
      choice.whenTrue.properties.length===1 && ts.isObjectLiteralExpression(choice.whenFalse) && !choice.whenFalse.properties.length,'conditional header field');
    const write=choice.whenTrue.properties[0],field=choice.condition.left.name.text;
    need(ts.isPropertyAssignment(write) && write.name.text===field && field==='agentPreset' && ts.isStringLiteral(write.initializer),'preset assignment');
    ops.push('        if header.agent_preset.as_ref().is_some_and(|value| value.0.iter().copied().eq('+rustString(choice.condition.right.text)+'.encode_utf16())) {',
      '            header.agent_preset = Some(WireText::from('+rustString(write.initializer.text)+'));','        }');
  }
  return ops;
}

// Hash the portions implemented by the native reader. Inventory arrays and
// conditional writes are compiled below, so their values remain source-driven.
export function headerValidationFingerprint(sources) {
  const sections=[
    [releaseRoot(0)+'codec.ts','decodePhysicalHeader decodeHeader'],
    [releaseRoot(0)+'validation-helpers.ts','releasedV0Record assertReleasedV0Keys'],
    [releaseRoot(0)+'validation.ts','HEADER_REQUIRED HEADER_OPTIONAL assertReleasedSessionFormatHeader assertReleasedV1Header'],
    [releaseRoot(1)+'codec.ts','decodePhysicalHeader jsonRecord exactKeys'],
    [releaseRoot(1)+'validation.ts','HEADER_REQUIRED HEADER_OPTIONAL assertReleasedV2Header releasedV2Record assertReleasedV2Keys'],
    [releaseRoot(2)+'codec.ts','v2PhysicalHeader releasedV3SessionFormatCodec.decodeHeader'],
    [releaseRoot(2)+'validation.ts','assertReleasedV3Header'],
    [releaseRoot(3)+'codec.ts','splitSideOrigin physicalV2 releasedV4SessionFormatCodec.decodeHeader'],
    [releaseRoot(3)+'validation.ts','assertReleasedV4Header'],
    [formatRoot+'catalog.ts','createSessionFormatCatalog.readHeader malformed'],
    [formatRoot+'chain.ts','CompiledSessionFormatChain.migrateHeader CompiledSessionFormatChain.advanceHeader CompiledSessionFormatChain.plan'],
    ['packages/session/session-format-catalog/src/current.ts','validateInstalledCurrentSessionHeader'],
    ['packages/core/session/src/validation.ts','validateSessionHeader validateRestoredSessionHeader validateInheritedCut checkSessionLog validateSessionLog'],
  ];
  const hash=createHash('sha256'),printer=ts.createPrinter({removeComments:true});
  for(const [path,names] of sections) {
    const tree=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
    for(const selector of names.split(' ')) {
      const [name,member]=selector.split('.');
      let node=tree.statements.find(s=>s.name?.text===name) ?? binding(tree,name);
      if(member) {
        if(ts.isClassDeclaration(node)) node=node.members.find(m=>m.name?.text===member);
        else if(ts.isFunctionDeclaration(node)) node=node.body.statements.find(s=>s.name?.text===member);
        else node=property(node.arguments[0],member);
      }
      need(node,selector);
      hash.update(path+'#'+selector+'\n'+printer.printNode(ts.EmitHint.Unspecified,node,tree)+'\n');
    }
  }
  return hash.digest('hex');
}

export function releasedHeaderContract(sources) {
  need(headerValidationFingerprint(sources)==='df736f13283d01e106e058dc2dc54daf5480a3b704cd11b96c228f37bbc66d52','validation behavior');
  const tree=path=>ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  const catalog=tree(assembly);
  const options=binding(catalog,'sessionFormatCatalogOptions');
  const current=number(property(options,'currentVersion').initializer);
  const codecs=identifiers(property(options,'codecs').initializer);
  const edges=identifiers(property(options,'migrations').initializer);
  const core=tree('packages/core/session/src/types.ts');
  need(current===number(binding(core,'SESSION_FORMAT_VERSION')) && current===4,'installed version or codec layout');
  function imported(name,from,pkg) {
    const item=catalog.statements.find(s=>ts.isImportDeclaration(s) && s.moduleSpecifier.text===pkg &&
      s.importClause?.namedBindings?.elements?.some(e=>e.name.text===name && (e.propertyName??e.name).text===from));
    need(item,'catalog import '+name);
  }
  const owner=v=>'@deepseek-ai/dsh-session-format-v'+v+'-to-v'+(v+1);
  need(codecs.length===current+1 && edges.length===current,'inventory sizes');
  for (const [v,codec] of codecs.entries())
    imported(codec,'releasedV'+v+'SessionFormatCodec',owner(Math.max(0,v-1)));
  need(property(options,'currentEncoder').initializer.text===codecs[current],'encoder');
  const old=tree(releaseRoot(0)+'codec.ts'), modern=tree(releaseRoot(1)+'codec.ts');
  const guardFile=tree(releaseRoot(0)+'validation-helpers.ts');
  const guardOwners=new Map([
    ['SessionFormatJsonValue',{kind:'type'}],
    ['isSessionFormatJsonObject',{kind:'predicate',rust:'crate::session_format_json::is_object'}],
    ['SessionFormatError',{kind:'error',rust:'crate::error_classes::'+wireModuleId(formatRoot+'error.ts')+'::SessionFormatError'}],
  ]);
  const guards=recordKeyGuards(guardFile,(pkg,name)=>pkg==='@deepseek-ai/dsh-session-format'&&guardOwners.get(name));
  need(guards?.some(r=>r.kind==='record'&&r.name==='releasedV0Record')&&guards.some(r=>r.kind==='keys'&&r.name==='assertReleasedV0Keys'),'v0 object and own-key guard bodies');
  const rangeOwners=new Map([
    ['SessionFormatJsonValue',{kind:'Json'}],
    ['sessionFormatCount',{kind:'count',rust:'crate::session_format_json::count'}],
    ['SessionFormatError',{kind:'Failure',rust:guardOwners.get('SessionFormatError').rust}],
  ]);
  const ranges=inclusiveRangeDecoder(modern,'decodeSeqRanges',(pkg,name)=>pkg==='@deepseek-ai/dsh-session-format'&&rangeOwners.get(name));
  need(ranges,'inclusive physical event ranges');
  const code=['// Generated from the installed codec catalog and adjacent released header migrations.',
    'pub const CURRENT: u64 = '+current+';',
    'const OLD_REQUIRED: &[&[u16]] = '+strings(old,'PHYSICAL_HEADER_REQUIRED',true)+';',
    'const OLD_OPTIONAL: &[&[u16]] = '+strings(old,'PHYSICAL_HEADER_OPTIONAL',true)+';',
    'const MODERN_REQUIRED: &[&str] = '+strings(modern,'HEADER_REQUIRED')+';',
    'const MODERN_OPTIONAL: &[&str] = '+strings(modern,'HEADER_OPTIONAL')+';',
    'fn advance(header: &mut Header) {','    match header.version {'];
  for(const [from,edge] of edges.entries()) {
    const name='sessionFormatV'+from+'ToV'+(from+1);
    imported(edge,name,owner(from));
    const init=binding(tree(releaseRoot(from)+'migration.ts'),name);
    need(ts.isCallExpression(init) && init.expression.text==='defineSessionFormatMigration' && init.arguments.length===1,'definition');
    const migration=init.arguments[0], to=number(property(migration,'toVersion').initializer);
    need(number(property(migration,'fromVersion').initializer)===from && to===from+1 &&
      property(migration,'validateTargetHeader').initializer.text==='assertReleasedV'+to+'Header','adjacency and target validator');
    code.push('    '+from+' => {',...headerEdits(property(migration,'migrateHeader'),from,to),
      '        header.version = '+to+';','    }');
  }
  code.push('    _ => unreachable!("only registered historical versions are advanced"),','    }','}','');
  code.push(...guards.map(g=>g.code),ranges,'');
  return code.join('\n');
}
