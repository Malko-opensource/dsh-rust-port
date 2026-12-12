import ts from 'typescript';
import {identifier} from './native-import-owners.mjs';
import {text} from './native-host-types.mjs';

const K=ts.SyntaxKind;
const ref=(n,id)=>n&&ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName)&&n.typeName.text===id&&!n.typeArguments;
const clean=p=>p&&ts.isIdentifier(p.name)&&!p.modifiers&&!p.dotDotDotToken&&!p.questionToken&&!p.initializer;
const unwrap=n=>{while(n&&(ts.isParenthesizedExpression(n)||ts.isAsExpression(n)||ts.isTypeAssertionExpression(n)))n=n.expression;return n;};
const symbol=(checker,n)=>checker.getSymbolAtLocation(n);

// A generic synchronous callback that either returns its caller's exact value
// or formats the caught value's message and passes the original cause to a
// registered constructor. No class, code, text prefix or source path is fixed.
export function callbackHandler(entry,file,checker,lookup){
  const n=entry.node,p=n.parameters[0],t=n.typeParameters?.[0];
  if(!ts.isFunctionDeclaration(n)||!n.body||!identifier(n.name?.text)||n.asteriskToken||n.modifiers?.some(m=>m.kind!==K.ExportKeyword)||
    n.typeParameters?.length!==1||t.constraint||t.default||t.modifiers||!ref(n.type,t.name.text)||n.parameters.length!==1||!clean(p)||
    !p.type||!ts.isFunctionTypeNode(p.type)||p.type.parameters.length||p.type.typeParameters||!ref(p.type.type,t.name.text))return;
  const attempt=n.body.statements[0],c=attempt?.catchClause;
  if(n.body.statements.length!==1||!ts.isTryStatement(attempt)||attempt.finallyBlock||!c||!c.variableDeclaration||
    !ts.isIdentifier(c.variableDeclaration.name)||attempt.tryBlock.statements.length!==1||c.block.statements.length!==1)return;
  const success=attempt.tryBlock.statements[0],failure=c.block.statements[0],invoke=success.expression,ctor=failure.expression;
  if(!ts.isReturnStatement(success)||!invoke||!ts.isCallExpression(invoke)||invoke.arguments.length||invoke.typeArguments||invoke.questionDotToken||
    !ts.isIdentifier(invoke.expression)||symbol(checker,invoke.expression)!==symbol(checker,p.name)||!ts.isThrowStatement(failure)||!ctor||
    !ts.isNewExpression(ctor)||!ts.isIdentifier(ctor.expression)||ctor.typeArguments||ctor.arguments?.length!==3)return;
  const owner=lookup(ctor.expression),args=owner?.signature?.args;
  if(owner?.kind!=='constructor'||!owner.call||args?.length!==3||args[0].kind!=='string'||args[1].kind!=='string'||args[2].kind!=='options')return;
  const [message,code,opts]=ctor.arguments;
  if(!ts.isTemplateExpression(message)||message.templateSpans.length!==1||!ts.isStringLiteralLike(code)||
    args[1].choices&&!args[1].choices.includes(code.text)||!ts.isObjectLiteralExpression(opts)||opts.properties.length!==1)return;
  const span=message.templateSpans[0],read=unwrap(span.expression),field=opts.properties[0],caught=symbol(checker,c.variableDeclaration.name);
  if(!ts.isPropertyAccessExpression(read)||read.questionDotToken||read.name.text!=='message'||!ts.isIdentifier(unwrap(read.expression))||
    symbol(checker,unwrap(read.expression))!==caught||!ts.isPropertyAssignment(field)&&!ts.isShorthandPropertyAssignment(field)||
    !ts.isIdentifier(field.name)||field.name.text!=='cause')return;
  const cause=ts.isShorthandPropertyAssignment(field)?checker.getShorthandAssignmentValueSymbol(field):symbol(checker,unwrap(field.initializer));
  if(!caught||cause!==caught)return;
  const name=n.name.text,e='crate::native_callback_exception::CallbackException',head=message.head.text,tail=span.literal.text;
  return {name,exported:!!entry.exported,callee:ctor.expression.text,constructor:owner.call,operation:'callback-error-template',full:true,
    range:[n.getStart(file),n.end],prefix:head,suffix:tail,code:code.text,
    domain:'synchronous callback returns its original value or a thrown value with owner-supplied message coercion',
    rust:(entry.exported?'pub':'pub(crate)')+' fn f_'+name+'<T>(read: impl FnOnce() -> Result<T, '+e+'>) -> Result<T, '+e+'> {\n'+
      '    match read() {\n        Ok(value) => Ok(value),\n        Err(error) => {\n'+
      '            let mut message = '+text(head)+';\n            message.0.extend(error.template_message()?.0);\n'+(tail?'            message.0.extend('+text(tail)+'.0);\n':'')+
      '            Err('+e+'::from_native('+owner.call+'(&message, &'+text(code.text)+', Some(error.into_cause()))))\n        }\n    }\n}'};
}
