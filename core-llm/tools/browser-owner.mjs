import ts from 'typescript';

// Lower the owner's three listener registrations, including the navigation guard.
// Unexpected listener lifetimes or release targets require a new native mapping.
export function guestOwnerLifecycle(bind, tree, tokens) {
  const statements = bind.body.statements;
  const first = statements.findIndex(s => ts.isVariableStatement(s) &&
    s.declarationList.declarations.some(d => d.name.getText(tree) === 'releaseAll'));
  const cleanup = `const releaseAll = (): void => {
    for (const [id, lease] of this.leases) {
      if (lease.owner === owner) void this.release(owner, id).catch((error: unknown) => { console.error(error) })
    }
  }`;
  const unsupported = () => { throw Error('unsupported guest owner lifecycle'); };
  if (first < 0 || tokens(statements[first].getText(tree)) !== tokens(cleanup)) unsupported();
  const cases = new Map();
  for (const statement of statements.slice(first + 1)) {
    const call = ts.isExpressionStatement(statement) && statement.expression;
    if (!call || !ts.isCallExpression(call) || call.arguments.length !== 2) unsupported();
    const [event, handler] = call.arguments;
    if (!ts.isStringLiteral(event) || cases.has(event.text)) unsupported();
    const once = event.text === 'destroyed';
    if (call.expression.getText(tree) !== (once ? 'owner.once' : 'owner.on')) unsupported();
    if (event.text === 'did-start-navigation') {
      if (!ts.isArrowFunction(handler) || handler.parameters.length !== 4 || !ts.isBlock(handler.body) ||
          handler.body.statements.length !== 1) unsupported();
      const [test] = handler.body.statements;
      if (!ts.isIfStatement(test) || test.elseStatement || tokens(test.thenStatement.getText(tree)) !== tokens('releaseAll()')) unsupported();
      const fields = new Map([[handler.parameters[2].name.getText(tree),'in_place'],[handler.parameters[3].name.getText(tree),'main_frame']]);
      function predicate(node) {
        if (ts.isParenthesizedExpression(node)) return '('+predicate(node.expression)+')';
        if (ts.isIdentifier(node) && fields.has(node.text)) return fields.get(node.text);
        if (ts.isPrefixUnaryExpression(node) && node.operator === ts.SyntaxKind.ExclamationToken) return '!'+predicate(node.operand);
        if (ts.isBinaryExpression(node) && [ts.SyntaxKind.AmpersandAmpersandToken,ts.SyntaxKind.BarBarToken].includes(node.operatorToken.kind))
          return '('+predicate(node.left)+' '+node.operatorToken.getText(tree)+' '+predicate(node.right)+')';
        unsupported();
      }
      cases.set(event.text,'Self::Navigation { main_frame, in_place } => '+predicate(test.expression));
    } else if (['render-process-gone','destroyed'].includes(event.text) && handler.getText(tree)==='releaseAll') {
      cases.set(event.text,'Self::'+(once?'Destroyed':'RendererGone')+' => true');
    } else unsupported();
  }
  if (cases.size !== 3) unsupported();
  return ['pub(crate) enum GuestOwnerEvent { Navigation { main_frame: bool, in_place: bool }, RendererGone, Destroyed }',
    'impl GuestOwnerEvent {', '    pub(crate) fn ends_leases(self) -> bool {', '        match self {',
    ...[...cases.values()].map(arm=>'            '+arm+','), '        }', '    }', '}',''].join('\n');
}
