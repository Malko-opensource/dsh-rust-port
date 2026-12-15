import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const protocolPath = 'packages/api/gateway/src/stream-protocol.ts';
export const protocolTarget = 'runtime/src/gateway_protocol_contract.rs';

function requireForm(value, part) {
  if (!value) throw Error('Unsupported Gateway protocol shape: '+part);
  return value;
}

// The input of these predicates is the result of JSON.parse. Keep fields as
// wire references to retain omitted values, non-finite numbers and UTF-16 ids.
export function compileGatewayProtocol(bytes) {
  const file = ts.createSourceFile(protocolPath,bytes.toString(),ts.ScriptTarget.Latest,true);
  requireForm(!file.parseDiagnostics.length, 'syntax');
  const functionBody = name => requireForm(file.statements.find(node =>
    ts.isFunctionDeclaration(node) && node.name?.text === name)?.body, name);
  const constants = new Map(file.statements.filter(ts.isVariableStatement)
    .flatMap(statement => [...statement.declarationList.declarations]).map(node => [node.name.getText(file),node.initializer]));
  const out = ['// Generated from the pinned stream validators.'];
  for (const name of ['REMOTE_STREAM_MUX_PATH','REMOTE_EVENT_STREAM_ENDPOINT','REMOTE_EVENT_RESULT_ENDPOINT']) {
    const value = requireForm(constants.get(name),name);
    requireForm(ts.isStringLiteral(value),name);
    out.push('pub const '+name+': &str = '+rustString(value.text)+';');
  }
  function thrown(statement) {
    requireForm(ts.isThrowStatement(statement) && ts.isNewExpression(statement.expression)
      && statement.expression.expression.getText(file) === 'Error', 'throw');
    const literal = statement.expression.arguments[0];
    return rustString(requireForm(ts.isStringLiteral(literal) && literal.text,'message'));
  }
  const parse = functionBody('parseMessage').statements;
  requireForm(parse.length === 4 && ts.isTryStatement(parse[1]) && ts.isIfStatement(parse[2])
    && parse[1].tryBlock.getText(file).includes('JSON.parse(text)')
    && parse[2].expression.getText(file) === '!isRecord(decoded)', 'JSON parse');
  out.push('pub(super) const INVALID_JSON: &str = '+thrown(parse[1].catchClause.block.statements[0])+';',
    'pub(super) const NON_OBJECT: &str = '+thrown(parse[2].thenStatement)+';');

  const helpers = {
    validId:"return typeof value === 'string' && value.length > 0",
    isRecord:"return typeof value === 'object' && value !== null && !Array.isArray(value)",
    exactKeys:"const keys = Reflect.ownKeys(value) return keys.length === expected.length && expected.every(key => Object.hasOwn(value, key))",
  };
  for (const [name,body] of Object.entries(helpers)) {
    const normalized = functionBody(name).statements.map(n=>n.getText(file)).join(' ').replace(/\s+/g,' ');
    requireForm(normalized === body, name+' helper');
  }
  function field(node) {
    if (ts.isIdentifier(node) && node.text === 'value') return 'Some(root)';
    requireForm(ts.isPropertyAccessExpression(node), node.getText(file));
    if (node.expression.getText(file) === 'value') return 'root.member('+rustString(node.name.text)+')';
    return field(node.expression)+'.and_then(|v| v.member('+rustString(node.name.text)+'))';
  }
  function predicate(node) {
    if (ts.isParenthesizedExpression(node)) return predicate(node.expression);
    if (ts.isPrefixUnaryExpression(node) && node.operator===ts.SyntaxKind.ExclamationToken)
      return '!('+predicate(node.operand)+')';
    if (ts.isBinaryExpression(node)) {
      const operator=node.operatorToken.getText(file);
      if (['&&','||'].includes(operator)) return '('+predicate(node.left)+' '+operator+' '+predicate(node.right)+')';
      if (operator==='===' && ts.isStringLiteral(node.right)) {
        if (ts.isTypeOfExpression(node.left) && node.right.text==='string') return 'is_text('+field(node.left.expression)+')';
        return 'text_equals('+field(node.left)+', '+rustString(node.right.text)+')';
      }
      if (operator==='>' && node.right.getText(file)==='0' && ts.isPropertyAccessExpression(node.left) && node.left.name.text==='length')
        return 'nonempty_text('+field(node.left.expression)+')';
    }
    if (ts.isCallExpression(node)) {
      const name=node.expression.getText(file);
      const [input,arg]=node.arguments;
      if (name==='exactKeys' && ts.isArrayLiteralExpression(arg) && arg.elements.every(ts.isStringLiteral)) {
        return 'exact_keys('+field(input)+', &['+arg.elements.map(key=>rustString(key.text)).join(', ')+'])';
      }
      if (name==='Object.hasOwn' && ts.isStringLiteral(arg)) return field(input)+'.and_then(|v| v.member('+rustString(arg.text)+')).is_some()';
      const check = {validId:'nonempty_text',isRemoteJsonValue:'lossless',isRecord:'is_object'}[name];
      if (check && node.arguments.length===1) return check+'('+field(input)+')';
    }
    throw Error('Unsupported Gateway predicate: '+node.getText(file));
  }
  for (const [source,name] of [['parseRemoteStreamClientMessage','client_frame'],['parseRemoteStreamServerMessage','server_frame']]) {
    const body=functionBody(source).statements;
    const call=body[0]?.expression;
    requireForm(body.length===1 && ts.isReturnStatement(body[0]) && ts.isCallExpression(call)
      && call.expression.getText(file)==='parseMessage' && call.arguments[0].getText(file)==='text','parse wrapper');
    const callback=call.arguments[1];
    requireForm(ts.isArrowFunction(callback) && callback.parameters[0].name.text==='value' && ts.isBlock(callback.body), 'callback');
    const branches=callback.body.statements;
    out.push("fn "+name+"(root: JsonRef<'_>) -> Result<(), &'static str> {");
    for (const branch of branches.slice(0,-1)) {
      const result=branch.thenStatement?.statements?.[0];
      requireForm(ts.isIfStatement(branch) && !branch.elseStatement && branch.thenStatement.statements.length===1
        && ts.isReturnStatement(result) && ts.isAsExpression(result.expression) && result.expression.expression.getText(file)==='value',source+' branch');
      const clauses = [];
      function conjunction(test) {
        if (ts.isBinaryExpression(test) && test.operatorToken.kind === ts.SyntaxKind.AmpersandAmpersandToken) {
          conjunction(test.left);
          conjunction(test.right);
        } else clauses.push(predicate(test));
      }
      conjunction(branch.expression);
      out.push('    if '+clauses.join('\n        && ')+' {','        return Ok(());','    }');
    }
    out.push('    Err('+thrown(branches.at(-1))+')','}');
  }
  return out.join('\n')+'\n';
}

