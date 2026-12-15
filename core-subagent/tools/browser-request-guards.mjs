import ts from 'typescript';

// These three Electron handlers have distinct WebView2 events. Keep their source order
// and prove the denial uses the callback supplied to this particular handler.
export function guestRequestGuards(method) {
  const statements = method?.body?.statements;
  const session = method?.parameters[0]?.name;
  if (!statements || !session || !ts.isIdentifier(session)) throw Error('missing guest request policy');
  const kinds = [];
  const rest = [];
  for (const statement of statements) {
    const call = ts.isExpressionStatement(statement) && statement.expression;
    const access = call && ts.isCallExpression(call) && call.expression;
    const member = access && ts.isPropertyAccessExpression(access) && ts.isIdentifier(access.expression)
      && access.expression.text === session.text && access.name.text;
    const download = member === 'on' && call.arguments[0] && ts.isStringLiteral(call.arguments[0])
      && call.arguments[0].text === 'will-download';
    const kind = download ? 'Download' : member === 'setPermissionRequestHandler' ? 'Permission'
      : member === 'setDisplayMediaRequestHandler' ? 'ScreenCapture' : undefined;
    if (!kind) {
      rest.push(statement);
      continue;
    }
    const invalid = () => { throw Error('unsupported guest policy predicate: ' + kind); };
    const callback = call.arguments.at(-1);
    const arity = {Download: 1, Permission: 3, ScreenCapture: 2}[kind];
    if (call.arguments.length !== (download ? 2 : 1) || call.typeArguments ||
        call.questionDotToken || access.questionDotToken || !callback || !ts.isArrowFunction(callback) ||
        callback.modifiers || callback.parameters.length !== arity || callback.parameters.some(p =>
          !ts.isIdentifier(p.name) || p.initializer || p.dotDotDotToken || p.questionToken || p.modifiers) ||
        !ts.isBlock(callback.body) || callback.body.statements.length !== 1 || kinds.includes(kind)) invalid();
    const ref = callback.parameters.at(-1).name.text;
    const body = callback.body.statements[0];
    const action = ts.isExpressionStatement(body) && body.expression;
    if (!action || !ts.isCallExpression(action) || action.questionDotToken || action.typeArguments) invalid();
    if (download) {
      const target = action.expression;
      if (!ts.isPropertyAccessExpression(target) || target.questionDotToken || target.name.text !== 'preventDefault' ||
          !ts.isIdentifier(target.expression) || target.expression.text !== ref || action.arguments.length) invalid();
    } else {
      const decision = action.arguments[0];
      if (!ts.isIdentifier(action.expression) || action.expression.text !== ref || action.arguments.length !== 1 ||
          (kind === 'Permission' ? decision.kind !== ts.SyntaxKind.FalseKeyword
            : !ts.isObjectLiteralExpression(decision) || decision.properties.length !== 0)) invalid();
    }
    kinds.push(kind);
  }
  if (kinds.length !== 3) throw Error('missing guest policy predicate: request denial');
  return {
    rest,
    rust: '#[cfg(windows)]\n#[derive(Clone, Copy, Debug, Eq, PartialEq)]\n' +
      'pub(crate) enum GuestRequest { Permission, ScreenCapture, Download }\n' +
      '#[cfg(windows)]\npub(crate) const GUEST_REQUESTS: &[GuestRequest] = &[' +
      kinds.map(kind => 'GuestRequest::' + kind).join(', ') + '];\n',
  };
}
