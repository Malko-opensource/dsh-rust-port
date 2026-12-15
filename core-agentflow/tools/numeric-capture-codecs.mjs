import ts from 'typescript';
import {binding,preloadChecker} from './electron-forwarding-shape.mjs';
import {scalarRegex,rustPattern} from './scalar-regex.mjs';

const S=ts.SyntaxKind;
const bad=Symbol('unsupported numeric capture codec');
const need=value=>{if(!value)throw bad;return value;};
const id=n=>n&&ts.isIdentifier(n)&&/^[A-Za-z_]\w*$/.test(n.text);
const words=(text,owned=false)=>(owned?'vec![':'&[')+Array.from({length:text.length},(_,i)=>text.charCodeAt(i)+'u16').join(', ')+']';
const plainCall=(n,count)=>n&&ts.isCallExpression(n)&&!n.questionDotToken&&!n.typeArguments&&n.arguments.length===count;
const access=(n,key)=>n&&ts.isPropertyAccessExpression(n)&&!n.questionDotToken&&n.name.text===key;
function variable(s){
  need(ts.isVariableStatement(s)&&!s.modifiers&&(s.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const&&s.declarationList.declarations.length===1);
  const d=s.declarationList.declarations[0];need(id(d.name)&&d.initializer&&!d.type&&!d.exclamationToken);return d;
}
function equality(n){
  need(n&&ts.isBinaryExpression(n)&&n.operatorToken.kind===S.EqualsEqualsEqualsToken);return n;
}
function guard(s){
  need(ts.isIfStatement(s)&&!s.elseStatement);
  const b=s.thenStatement,ret=ts.isBlock(b)&&b.statements.length===1?b.statements[0]:b;
  need(ts.isReturnStatement(ret)&&ret.expression);return {test:equality(s.expression),result:ret.expression};
}
function returned(s){need(ts.isReturnStatement(s)&&s.expression);return s.expression;}

// Convert a closed pair of text/number functions. The formatter's imported
// validator must be the actual shared Rust owner selected by the caller.
export function numericCaptureCodec(path,source,resolveValidator){
  try{
    const file=ts.createSourceFile(path,source.toString(),ts.ScriptTarget.Latest,true);
    need(!file.parseDiagnostics.length&&ts.isExternalModule(file));
    const checker=preloadChecker(new Map([[path,file]])),regex=new Map(),imports=new Map(),out=[],names=new Set();
    const same=(n,d)=>id(n)&&binding(n,checker)===d;
    const builtin=(n,name)=>id(n)&&n.text===name&&!binding(n,checker);
    for(const s of file.statements){
      if(ts.isImportDeclaration(s)){
        const c=s.importClause,ns=c?.namedBindings;
        need(!s.attributes&&!c?.name&&!c?.isTypeOnly&&!c?.phaseModifier&&ns&&ts.isNamedImports(ns));
        for(const e of ns.elements){need(!e.isTypeOnly);const owner=resolveValidator(s.moduleSpecifier.text,(e.propertyName??e.name).text);
          need(owner&&/^crate::[a-z_\d:]+$/.test(owner));imports.set(e,owner);}
      }else if(ts.isVariableStatement(s)){
        const d=variable(s);need(ts.isRegularExpressionLiteral(d.initializer));const pattern=scalarRegex(d.initializer.text);
        need(pattern&&!pattern.global);regex.set(d,pattern);
      }else need(ts.isFunctionDeclaration(s));
    }
    function parameter(fn,type){
      const p=fn.parameters[0];need(fn.parameters.length===1&&id(p.name)&&!p.dotDotDotToken&&!p.initializer&&!p.questionToken&&!p.modifiers&&p.type?.kind===type);
      return p;
    }
    const usedRegex=new Set(),usedImports=new Set();
    for(const fn of file.statements.filter(ts.isFunctionDeclaration)){
      need(id(fn.name)&&!names.has(fn.name.text)&&fn.modifiers?.length===1&&fn.modifiers[0].kind===S.ExportKeyword&&
        !fn.asteriskToken&&!fn.typeParameters&&fn.body);names.add(fn.name.text);
      const body=fn.body.statements,rust='f_'+fn.name.text;
      if(body.length===2){
        const p=parameter(fn,S.NumberKeyword),d=variable(body[0]),call=d.initializer,cond=returned(body[1]);
        need(fn.type?.kind===S.StringKeyword&&plainCall(call,2)&&same(call.arguments[0],p)&&ts.isStringLiteralLike(call.arguments[1]));
        const source=binding(call.expression,checker),owner=need(imports.get(source));usedImports.add(source);
        need(ts.isConditionalExpression(cond)&&same(equality(cond.condition).left,d)&&ts.isNumericLiteral(cond.condition.right)&&ts.isStringLiteralLike(cond.whenTrue));
        const n=Number(cond.condition.right.text),t=cond.whenFalse;need(Number.isSafeInteger(n)&&ts.isTemplateExpression(t)&&t.templateSpans.length===1&&same(t.templateSpans[0].expression,d));
        out.push({name:fn.name.text,rust,kind:'format',code:[
          '#[allow(non_snake_case)]','pub fn '+rust+'(value:f64) -> Result<Vec<u16>, crate::error_classes::NativeError> {',
          '    let value = '+owner+'(value, '+words(call.arguments[1].text)+')?;',
          '    if value == '+n+'.0 { return Ok('+words(cond.whenTrue.text,true)+'); }',
          '    let mut text = '+words(t.head.text,true)+';','    text.extend(crate::scalar_ops::number_text(value).encode_utf16());',
          '    text.extend_from_slice('+words(t.templateSpans[0].literal.text)+');','    Ok(text)','}'].join('\n')});
      }else{
        need(body.length===5&&fn.type&&ts.isUnionTypeNode(fn.type)&&fn.type.types.length===2&&fn.type.types.some(t=>t.kind===S.NumberKeyword)&&fn.type.types.some(t=>t.kind===S.UndefinedKeyword));
        const p=parameter(fn,S.StringKeyword),m=variable(body[0]),exec=m.initializer;
        need(plainCall(exec,1)&&access(exec.expression,'exec')&&same(exec.arguments[0],p));const patternDecl=binding(exec.expression.expression,checker);
        const pattern=need(regex.get(patternDecl));usedRegex.add(patternDecl);
        const missed=guard(body[1]),absent=guard(body[2]);
        need(same(missed.test.left,m)&&missed.test.right.kind===S.NullKeyword&&builtin(missed.result,'undefined'));
        const index=n=>{need(ts.isElementAccessExpression(n)&&!n.questionDotToken&&same(n.expression,m)&&ts.isNumericLiteral(n.argumentExpression));
          const i=Number(n.argumentExpression.text);need(Number.isSafeInteger(i)&&i>=0&&i<=0xffffffff);return i;};
        const group=index(absent.test.left);need(builtin(absent.test.right,'undefined')&&ts.isNumericLiteral(absent.result)&&Number.isSafeInteger(Number(absent.result.text)));
        const d=variable(body[3]),num=d.initializer;need(plainCall(num,1)&&builtin(num.expression,'Number')&&index(num.arguments[0])===group);
        const cond=returned(body[4]);need(ts.isConditionalExpression(cond)&&same(cond.whenTrue,d)&&builtin(cond.whenFalse,'undefined'));
        const valid=cond.condition;need(plainCall(valid,1)&&same(valid.arguments[0],d)&&access(valid.expression,'isSafeInteger')&&builtin(valid.expression.expression,'Number'));
        out.push({name:fn.name.text,rust,kind:'parse',code:[
          '#[allow(non_snake_case)]','pub fn '+rust+'(text:&[u16]) -> Option<f64> {',
          '    static RE: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();',
          '    let capture = RE.get_or_init(|| '+rustPattern(pattern)+').capture(text, '+group+')?;',
          '    let Some(capture) = capture else { return Some('+Number(absent.result.text)+'.0); };',
          '    let number = crate::scalar_ops::number_from_units(capture);','    crate::scalar_ops::safe_integer(number).then_some(number)','}'].join('\n')});
      }
    }
    need(usedRegex.size===regex.size&&usedImports.size===imports.size&&out.some(r=>r.kind==='format')&&out.some(r=>r.kind==='parse'));return out;
  }catch(e){if(e!==bad)throw e;}
}
