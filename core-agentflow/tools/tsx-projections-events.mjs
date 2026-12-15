import ts from 'typescript';

const primitive = value => !value || ts.isStringLiteralLike(value) || ts.isNumericLiteral(value) ||
  [ts.SyntaxKind.FalseKeyword, ts.SyntaxKind.TrueKeyword, ts.SyntaxKind.NullKeyword].includes(value.kind);

// Only direct, unconditional useState with a literal initial value. Setters are
// retained privately and must subsequently be accounted for by an owned event.
export function directState(declaration, symbol, refs) {
  const binding = declaration.name, call = declaration.initializer;
  if (!ts.isArrayBindingPattern(binding) || binding.elements.length !== 2 ||
      binding.elements.some(e => !ts.isBindingElement(e) || !ts.isIdentifier(e.name) || e.initializer || e.dotDotDotToken) ||
      !call || !ts.isCallExpression(call) || call.questionDotToken || !ts.isIdentifier(call.expression)) return;
  const ref = refs.get(symbol(call.expression));
  if (ref?.specifier !== 'react' || ref.name !== 'useState' || call.arguments.length > 1 || !primitive(call.arguments[0])) return;
  return { value: binding.elements[0].name, setter: binding.elements[1].name, initial: call.arguments[0] };
}

// An inline handler ignores the native/synthetic event entirely. Capture the
// render's lexical prop values before installing it. Member access in its body
// still runs at dispatch time, as it did in the React closure.
export function noEventArgument(arrow, { symbol, prop, setters, safeSource, unique, locals, claimed }) {
  if (!ts.isArrowFunction(arrow) || arrow.modifiers || arrow.parameters.length) return;
  const body = arrow.body;
  const expression = ts.isBlock(body) && body.statements.length === 1 && ts.isExpressionStatement(body.statements[0])
    ? body.statements[0].expression : body;
  if (!ts.isCallExpression(expression) || expression.questionDotToken || !ts.isIdentifier(expression.expression)) return;
  const root = expression.expression, setter = setters.get(symbol(root));
  if (!setter && !prop(root)) return;
  if (setter && expression.arguments.length !== 1) return;
  const captures = new Map();
  function capture(node) {
    if (primitive(node)) return true;
    if (ts.isPropertyAccessExpression(node)) return capture(node.expression);
    if (!ts.isIdentifier(node) || !prop(node)) return false;
    captures.set(node.text, node);
    return true;
  }
  if (!setter) captures.set(root.text, root);
  if (!expression.arguments.every(capture)) return;
  if (setter) claimed.add(root);
  const names = [...captures.keys()];
  const handler = unique('eventHandler');
  locals.push('let ' + handler + ' = $derived(((' + names.join(', ') + ') => (' +
    safeSource(arrow) + '))(' + names.join(', ') + '));');
  return handler;
}
