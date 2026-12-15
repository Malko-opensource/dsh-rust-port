import ts from 'typescript';

const inert = n => n && (ts.isNumericLiteral(n) || ts.isStringLiteralLike(n) ||
  [ts.SyntaxKind.FalseKeyword, ts.SyntaxKind.TrueKeyword, ts.SyntaxKind.NullKeyword].includes(n.kind));

// The converted locals still run before the selected branch. Thus only inert
// literals can be moved out of a guarded tail. Keep the original test order.
export function earlyReturns(statements, symbol) {
  if (!statements.some(ts.isIfStatement)) return;
  const guards = [], locals = [], seen = new Set();
  function observe(n) {
    if (ts.isIdentifier(n)) seen.add(symbol(n));
    ts.forEachChild(n,observe);
  }
  for (const statement of statements) {
    if (ts.isIfStatement(statement)) {
      const body = statement.thenStatement;
      const list = ts.isBlock(body) ? body.statements : [body];
      if (statement.elseStatement || list.length !== 1 || !ts.isReturnStatement(list[0]) || !list[0].expression) return;
      guards.push({condition:statement.expression, value:list[0].expression});
    } else {
      if (!ts.isVariableStatement(statement) || !(statement.declarationList.flags & ts.NodeFlags.Const)) return;
      if (guards.length && !statement.declarationList.declarations.every(d => ts.isIdentifier(d.name) && inert(d.initializer) && !seen.has(symbol(d.name)))) return;
      locals.push(statement);
    }
    observe(statement);
  }
  return {guards, locals, inertLocals:locals.every(st => st.declarationList.declarations.every(d => inert(d.initializer)))};
}

// React reconciles all choices into one SVG node when its tag and position stay
// the same. A branch changes the full attribute record, including removals.
export function staticSvgChoice(expression, {unwrap, jsx, tags, attributes, attributeName, read}) {
  let tag;
  const literal = n => ts.isStringLiteralLike(n) ? n.text : ts.isNumericLiteral(n) ? Number(n.text) : undefined;
  function select(n) {
    n = unwrap(n);
    if (ts.isConditionalExpression(n)) {
      const yes = select(n.whenTrue), no = select(n.whenFalse);
      if (yes && no) return {condition:n.condition, yes, no};
      return;
    }
    if (!jsx(n) || n.arguments.length !== 2 || !ts.isStringLiteral(n.arguments[0])) return;
    const [name, props] = n.arguments;
    if (!tags.has(name.text) || tag && tag !== name.text) return;
    tag = name.text;
    const values = Object.create(null);
    if (props.kind === ts.SyntaxKind.NullKeyword) return {values};
    if (!ts.isObjectLiteralExpression(props)) return;
    for (const field of props.properties) {
      if (!ts.isPropertyAssignment(field) || !(ts.isIdentifier(field.name) || ts.isStringLiteral(field.name))) return;
      const key = field.name.text, value = literal(field.initializer);
      if (value === undefined || !attributes.has(key) || ['className','id','xmlns'].includes(key)) return;
      const dest = attributeName(key);
      if (Object.hasOwn(values,dest)) return;
      values[dest] = value;
    }
    return {values};
  }
  function code(choice) {
    if (choice.values) return JSON.stringify(choice.values).replaceAll('<','\\u003c');
    return '(' + read(choice.condition) + ' ? ' + code(choice.yes) + ' : ' + code(choice.no) + ')';
  }
  const choice = select(expression);
  if (choice) return '<' + tag + ' {...' + code(choice) + '}></' + tag + '>';
}
