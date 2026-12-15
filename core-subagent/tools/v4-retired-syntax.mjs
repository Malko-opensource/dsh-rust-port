import ts from 'typescript';
import {createHash} from 'node:crypto';
import {rustString} from './contracts.mjs';

export const retiredSyntaxSource='packages/session/session-format-v3-to-v4/src/retired-syntax.ts';
export const retiredSyntaxTarget='runtime/src/session_generation/retired_syntax_contract.rs';
const names=new Map([
  ['assertBlock','assert_block'],['assertContent','assert_content'],
  ['assertMessageContent','assert_message_content'],['assertV4RetiredSyntax','assert_retired_syntax'],
]);
const requireShape=(ok,subject)=>{if(!ok)throw Error('Unsupported retired-syntax '+subject);};
const tag=n=>ts.SyntaxKind[n.kind];
const op=(n,k)=>ts.isBinaryExpression(n)&&n.operatorToken.kind===k;
const isCall=(n,text)=>ts.isCallExpression(n)&&n.expression.getText()===text;
const local=n=>{requireShape(ts.isIdentifier(n)&&/^[a-z][A-Za-z0-9_]*$/.test(n.text),'identifier');return 'v_'+n.text;};
const quoted=n=>{requireShape(ts.isStringLiteral(n),'string literal');return rustString(n.text);};
const unparen=n=>ts.isParenthesizedExpression(n)?unparen(n.expression):n;

// The storage fast path elides only an unused primitive diagnostic on an opaque
// payload. Keep its proof tied to the selected row keys, guards, loop dominance
// and branch order. Event labels and the exact diagnostic wording still emit.
function verifyShape(doc){
  const result=ts.transform(doc,[context=>{
    const f=context.factory;
    function visit(n){
      if(ts.isStringLiteral(n)&&(ts.isCaseClause(n.parent)
        ||ts.isBinaryExpression(n.parent)&&n.parent.right===n&&n.parent.left.getText()==="row['type']"
        ||ts.isNewExpression(n.parent)))return f.createStringLiteral('literal');
      if(ts.isTemplateExpression(n))return f.createTemplateExpression(f.createTemplateHead('head'),n.templateSpans.map((s,i)=>
        f.createTemplateSpan(ts.visitNode(s.expression,visit),i===n.templateSpans.length-1?f.createTemplateTail('end'):f.createTemplateMiddle('next'))));
      return ts.visitEachChild(n,visit,context);
    }
    return root=>ts.visitNode(root,visit);
  }]);
  try{
    const normalized=ts.createPrinter({removeComments:true,newLine:ts.NewLineKind.LineFeed}).printFile(result.transformed[0]);
    const hash=createHash('sha256').update(normalized).digest('hex');
    requireShape(hash==='2cde8144f6e9812bf120eda1522e5d48ee859a62f0efb90d51b82815ad5c455a','control flow or coercion sites '+hash);
  }finally{result.dispose();}
}

export function retiredSyntaxContract(sources){
  const doc=ts.createSourceFile(retiredSyntaxSource,sources.get(retiredSyntaxSource).toString(),ts.ScriptTarget.Latest,true);
  requireShape(!doc.parseDiagnostics.length,'syntax');
  verifyShape(doc);
  const [imports,...fns]=doc.statements;
  requireShape(ts.isImportDeclaration(imports)&&imports.moduleSpecifier.text==='@deepseek-ai/dsh-session-format'
    &&imports.importClause.namedBindings.elements.map(e=>e.getText()).join(',')==='SessionFormatError,SessionFormatUnsupportedMigrationError,isSessionFormatJsonObject','imports');
  requireShape(fns.map(n=>n.name?.text).join(',')===[...names.keys()].join(','),'function owners');
  const out=['// Generated from the pinned V4 retired-syntax declarations.'];
  const handled=new Set();
  function key(n){
    if(ts.isStringLiteral(n))return quoted(n);
    if(ts.isConditionalExpression(n))return '(if '+condition(n.condition)+' { '+key(n.whenTrue)+' } else { '+key(n.whenFalse)+' })';
    throw Error('Unsupported retired-syntax field selector');
  }
  function value(n){
    if(ts.isIdentifier(n))return local(n);
    if(ts.isElementAccessExpression(n))return value(n.expression)+'.and_then(|v| v.member('+key(n.argumentExpression)+'))';
    throw Error('Unsupported retired-syntax value '+tag(n));
  }
  function condition(node){
    const n=unparen(node);
    if(ts.isPrefixUnaryExpression(n)&&n.operator===ts.SyntaxKind.ExclamationToken)return '!('+condition(n.operand)+')';
    for(const [kind,operator] of [[ts.SyntaxKind.BarBarToken,' || '],[ts.SyntaxKind.AmpersandAmpersandToken,' && ']]){
      if(op(n,kind))return '('+condition(n.left)+operator+condition(n.right)+')';
    }
    if(op(n,ts.SyntaxKind.EqualsEqualsEqualsToken)||op(n,ts.SyntaxKind.ExclamationEqualsEqualsToken)){
      const kept=op(n,ts.SyntaxKind.EqualsEqualsEqualsToken);
      if(ts.isStringLiteral(n.right)){
        if(n.left.getText()==="row['type']")handled.add(n.right.text);
        return (kept?'':'!')+'text_is('+value(n.left)+', '+quoted(n.right)+')';
      }
      requireShape(n.right.kind===ts.SyntaxKind.TrueKeyword,'comparison operand');
      return value(n.left)+'.and_then(JsonRef::boolean) '+(kept?'==':'!=')+' Some(true)';
    }
    if(isCall(n,'isSessionFormatJsonObject'))return value(n.arguments[0])+'.is_some_and(is_object)';
    if(isCall(n,'Array.isArray'))return value(n.arguments[0])+'.and_then(JsonRef::items).is_some()';
    if(isCall(n,'Object.hasOwn'))return value(n.arguments[0])+'.and_then(|v| v.member('+quoted(n.arguments[1])+')).is_some()';
    throw Error('Unsupported retired-syntax condition '+tag(n));
  }
  function wireText(n){
    if(ts.isStringLiteral(n))return 'WireText::from('+quoted(n)+')';
    requireShape(ts.isTemplateExpression(n),'diagnostic expression');
    const body=['let mut text = WireText::from('+rustString(n.head.text)+');'];
    for(const span of n.templateSpans){
      const e=span.expression;
      if(ts.isIdentifier(e)&&e.text==='subject')body.push('text.0.extend_from_slice(&v_subject.0);');
      else body.push('append_js_text(&mut text.0, '+value(isCall(e,'String')?e.arguments[0]:e)+')?;');
      if(span.literal.text)body.push('text.0.extend('+rustString(span.literal.text)+'.encode_utf16());');
    }
    return '{ '+body.join(' ')+' text }';
  }
  function block(n,depth){
    const pad='    '.repeat(depth);
    const write=s=>out.push(pad+s);
    if(ts.isBlock(n)){for(const stmt of n.statements)block(stmt,depth);return;}
    if(ts.isVariableStatement(n)){
      const list=n.declarationList;requireShape((list.flags&ts.NodeFlags.Const)!==0&&list.declarations.length===1,'binding');
      const d=list.declarations[0],v=d.initializer;
      write('let '+local(d.name)+' = '+(ts.isTemplateExpression(v)?wireText(v):value(v))+';');return;
    }
    if(ts.isIfStatement(n)){
      requireShape(!n.elseStatement,'else branch');write('if '+condition(n.expression)+' {');block(n.thenStatement,depth+1);write('}');return;
    }
    if(ts.isSwitchStatement(n)){
      let cases=[];
      for(const clause of n.caseBlock.clauses){
        requireShape(ts.isCaseClause(clause)&&ts.isStringLiteral(clause.expression),'case');
        handled.add(clause.expression.text);cases.push('text_is('+value(n.expression)+', '+quoted(clause.expression)+')');
        if(!clause.statements.length)continue;
        let stmts=[...clause.statements];if(stmts.length===1&&ts.isBlock(stmts[0]))stmts=[...stmts[0].statements];
        requireShape(ts.isBreakStatement(stmts.pop()),'switch fall-through');
        write('if '+cases.join(' || ')+' {');for(const s of stmts)block(s,depth+1);write('}');cases=[];
      }
      requireShape(!cases.length,'trailing cases');return;
    }
    if(ts.isForOfStatement(n)){
      const init=n.initializer;requireShape(ts.isVariableDeclarationList(init)&&init.declarations.length===1&&(init.flags&ts.NodeFlags.Const),'iteration binding');
      write('for item in '+value(n.expression)+'.and_then(JsonRef::items).into_iter().flatten() {');
      out.push(pad+'    let '+local(init.declarations[0].name)+' = Some(item);');block(n.statement,depth+1);write('}');return;
    }
    if(ts.isExpressionStatement(n)){
      const call=n.expression;requireShape(ts.isCallExpression(call),'statement expression');
      if(ts.isPropertyAccessExpression(call.expression)&&call.expression.name.text==='forEach'){
        const fn=call.arguments[0];requireShape(ts.isArrowFunction(fn)&&fn.parameters.length===1&&ts.isBlock(fn.body),'forEach callback');
        write('for item in '+value(call.expression.expression)+'.and_then(JsonRef::items).into_iter().flatten() {');
        out.push(pad+'    let '+local(fn.parameters[0].name)+' = Some(item);');block(fn.body,depth+1);write('}');return;
      }
      const target=names.get(call.expression.getText());requireShape(target&&call.arguments.length===2&&call.arguments[1].text==='subject','helper invocation');
      write(target+'('+value(call.arguments[0])+', &v_subject)?;');return;
    }
    if(ts.isReturnStatement(n)&&!n.expression){write('return Ok(());');return;}
    if(ts.isContinueStatement(n)&&!n.label){write('continue;');return;}
    if(ts.isThrowStatement(n)){
      const e=n.expression;
      requireShape(ts.isNewExpression(e)&&['SessionFormatError','SessionFormatUnsupportedMigrationError'].includes(e.expression.text)&&e.arguments?.length===1,'exception owner');
      write('return Err('+e.expression.text+'(Some(&'+wireText(e.arguments[0])+'), None));');return;
    }
    throw Error('Unsupported retired-syntax statement '+tag(n));
  }
  for(const fn of fns){
    requireShape(ts.isFunctionDeclaration(fn)&&fn.body&&fn.type?.kind===ts.SyntaxKind.VoidKeyword,'signature');
    const params=fn.parameters.map(p=>{
      requireShape(!p.initializer&&!p.dotDotDotToken&&!p.questionToken,'parameter');
      const name=local(p.name);if(p.type.kind===ts.SyntaxKind.UnknownKeyword)return name+": Option<JsonRef<'_>>";
      requireShape(p.type.kind===ts.SyntaxKind.StringKeyword&&p.name.text==='subject','parameter type');return name+': &WireText';
    });
    const pub=fn.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)?'pub ':'';
    out.push('#[allow(unused_parens)]',pub+'fn '+names.get(fn.name.text)+'('+params.join(', ')+') -> Result<(), NativeError> {');
    block(fn.body,1);out.push('    Ok(())','}');
  }
  out.push('fn selects_payload(name: &str) -> bool { matches!(name, '+[...handled].map(rustString).join(' | ')+') }');
  return out.join('\n')+'\n';
}
