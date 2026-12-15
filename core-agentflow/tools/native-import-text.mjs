import ts from 'typescript';
import {untyped} from './electron-forwarding-shape.mjs';

// Every operand is already a primitive string. This excludes observable JS
// ToPrimitive calls, arithmetic addition and property reads during construction.
export function constructorText(expression, stringParameter) {
  const node = untyped(expression);
  if (!ts.isTemplateExpression(node) &&
      !(ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.PlusToken)) return;
  const parts = [];
  function literal(text) {
    if (text.length) parts.push({text});
  }
  function visit(input) {
    const n = untyped(input);
    if (ts.isStringLiteralLike(n)) {
      literal(n.text);
      return true;
    }
    if (ts.isIdentifier(n)) {
      const parameter = stringParameter(n);
      if (!parameter) return false;
      parts.push({parameter});
      return true;
    }
    if (ts.isTemplateExpression(n)) {
      literal(n.head.text);
      for (const span of n.templateSpans) {
        if (!visit(span.expression)) return false;
        literal(span.literal.text);
      }
      return true;
    }
    return ts.isBinaryExpression(n) && n.operatorToken.kind === ts.SyntaxKind.PlusToken &&
      visit(n.left) && visit(n.right);
  }
  return visit(node) ? parts : undefined;
}

export function constructorTextRust(parts) {
  if (!parts.length) return '&crate::wire::WireText(vec![])';
  const slices = parts.map(part => {
    if ('parameter' in part) return 'p_' + part.parameter + '.0.as_slice()';
    const units = Array.from({length: part.text.length}, (_, index) => part.text.charCodeAt(index));
    return '[' + units.join(', ') + '].as_slice()';
  });
  return '&crate::wire::WireText([' + slices.join(', ') + '].concat())';
}
