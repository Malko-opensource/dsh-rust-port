import ts from 'typescript';

const primitive = ts.TypeFlags.StringLike | ts.TypeFlags.NumberLike | ts.TypeFlags.BigIntLike |
  ts.TypeFlags.BooleanLike | ts.TypeFlags.Undefined | ts.TypeFlags.Null;

// A ReactNode prop may become a Svelte snippet only when the original consumes
// it as content. Inspect lexical uses so typeof, identity tests or escaped props
// cannot start observing the Svelte representation.
export function presentationFields(fn, checker) {
  const param = fn?.parameters[0];
  const result = new Map();
  if (!param?.type || !fn.body) return result;
  const input = checker.getTypeAtLocation(param);
  const symbol = n => ts.isShorthandPropertyAssignment(n.parent) && n.parent.name === n
    ? checker.getShorthandAssignmentValueSymbol(n.parent)
    : checker.getSymbolAtLocation(n);
  const whole = ts.isIdentifier(param.name) && symbol(param.name);
  const fields = new Map(), content = new Set();
  for (const field of checker.getPropertiesOfType(input)) {
    const declaration = field.valueDeclaration;
    if (!declaration) continue;
    const type = checker.getTypeOfSymbolAtLocation(field, param);
    if ((type.isUnion() ? type.types : [type]).every(t => t.flags & primitive)) {
      result.set(field.name, 'scalar');
      continue;
    }
    const ref = declaration.type;
    if (field.declarations?.length !== 1 || !ts.isPropertySignature(declaration) || !ref ||
        !ts.isTypeReferenceNode(ref) || !ts.isIdentifier(ref.typeName) || ref.typeArguments) continue;
    const imported = symbol(ref.typeName)?.declarations;
    if (imported?.length !== 1 || !ts.isImportSpecifier(imported[0])) continue;
    const spec = imported[0];
    if ((spec.propertyName ?? spec.name).text === 'ReactNode' && spec.parent.parent.parent.moduleSpecifier.text === 'react') {
      content.add(field.name);
    }
  }
  if (!content.size) return result;
  if (ts.isObjectBindingPattern(param.name)) {
    for (const bind of param.name.elements) {
      const key = (bind.propertyName ?? bind.name).text;
      if (ts.isIdentifier(bind.name) && !bind.dotDotDotToken && !bind.initializer && content.has(key)) fields.set(symbol(bind.name), key);
    }
  }
  const rendered = new Set();
  function visit(n) {
    if (!ts.isIdentifier(n)) return ts.forEachChild(n, visit);
    const id = symbol(n);
    let node = n, key = fields.get(id);
    if (whole && id === whole) {
      const access = n.parent;
      if (!ts.isPropertyAccessExpression(access) || access.expression !== n || access.questionDotToken) {
        content.clear();
        return;
      }
      node = access;
      key = access.name.text;
    }
    if (!key || !content.has(key)) return;
    const parent = node.parent;
    if (ts.isJsxExpression(parent) && parent.expression === node &&
        (ts.isJsxElement(parent.parent) || ts.isJsxFragment(parent.parent))) rendered.add(key);
    else if (ts.isBinaryExpression(parent) && [ts.SyntaxKind.EqualsEqualsEqualsToken, ts.SyntaxKind.ExclamationEqualsEqualsToken].includes(parent.operatorToken.kind)) {
      const other = parent.left === node ? parent.right : parent.left;
      if (other.kind !== ts.SyntaxKind.NullKeyword && !(ts.isIdentifier(other) && other.text === 'undefined' &&
          !checker.getSymbolAtLocation(other)?.declarations?.length)) content.delete(key);
    } else content.delete(key);
  }
  visit(fn.body);
  for (const key of rendered) if (content.has(key)) result.set(key, 'content');
  return result;
}
