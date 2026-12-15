import ts from 'typescript';

const S = ts.SyntaxKind;
const operators = new Map([
  [S.EqualsEqualsEqualsToken, '=='], [S.ExclamationEqualsEqualsToken, '!='],
  [S.AmpersandAmpersandToken, '&&'], [S.BarBarToken, '||']
]);

export function units(text) {
  return Array.from({ length: text.length }, (_, i) => text.charCodeAt(i));
}

// Clause-level 'type' always erases the request. A list of inline type
// specifiers is different: verbatimModuleSyntax keeps an empty request.
// Never infer that an unmarked import is type-only from its spelling or uses.
function moduleRequest(node, verbatim) {
  if (ts.isImportEqualsDeclaration(node)) return node.isTypeOnly ? 'erase' : 'value import assignment';
  if (ts.isImportDeclaration(node)) {
    const clause = node.importClause;
    if (!clause) return 'side-effect import';
    if (clause.isTypeOnly) return 'erase';
    const list = clause.namedBindings;
    if (!clause.name && list && ts.isNamedImports(list)) {
      if (!list.elements.length) return 'empty runtime import';
      if (list.elements.every(e => e.isTypeOnly)) return verbatim ? 'retained module request' : 'erase';
    }
    return 'runtime value import';
  }
  if (ts.isExportDeclaration(node)) {
    if (node.isTypeOnly) return 'erase';
    const list = node.exportClause;
    if (list && ts.isNamedExports(list) && list.elements.every(e => e.isTypeOnly)) {
      if (!node.moduleSpecifier) return 'erase';
      if (list.elements.length && !verbatim) return 'erase';
      return 'retained module request';
    }
    return node.moduleSpecifier ? 'runtime value re-export' : 'local value export list';
  }
}

export function parseModule(name, source, { verbatimModuleSyntax = false } = {}) {
  const file = ts.createSourceFile(name, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
  const constants = [];
  const functions = [];
  const globals = new Map();
  const names = new Set();
  function reject(node, reason) {
    const { line, character } = file.getLineAndCharacterOfPosition(node.getStart(file));
    throw new Error(`${name}:${line + 1}:${character + 1}: ${reason}`);
  }
  if (file.parseDiagnostics.length) {
    const error = file.parseDiagnostics[0];
    const { line, character } = file.getLineAndCharacterOfPosition(error.start ?? 0);
    throw new Error(`${name}:${line + 1}:${character + 1}: ${ts.flattenDiagnosticMessageText(error.messageText, '\n')}`);
  }
  function identifier(node) {
    if (!node || !ts.isIdentifier(node) || !/^[A-Za-z_][A-Za-z0-9_]*$/.test(node.text)) {
      reject(node ?? file, 'expected a plain identifier');
    }
    return node.text;
  }
  function primitive(node) {
    if (node?.kind === S.StringKeyword) return 'string';
    if (node?.kind === S.BooleanKeyword) return 'boolean';
    reject(node ?? file, 'an explicit string or boolean type is required');
  }
  function literal(node) {
    if (ts.isStringLiteral(node)) return { kind: 'literal', type: 'string', value: node.text };
    if (node.kind === S.TrueKeyword || node.kind === S.FalseKeyword) {
      return { kind: 'literal', type: 'boolean', value: node.kind === S.TrueKeyword };
    }
    return null;
  }
  function expect(node, actual, expected) {
    if (actual !== expected) reject(node, `expected ${expected}, found ${actual}`);
  }
  function expression(node, scope) {
    const value = literal(node);
    if (value) return value;
    if (ts.isParenthesizedExpression(node)) return expression(node.expression, scope);
    if (ts.isIdentifier(node)) {
      const symbol = scope.get(node.text);
      if (!symbol) reject(node, 'unbound or unsupported identifier');
      return { kind: 'ref', ...symbol };
    }
    if (ts.isConditionalExpression(node)) {
      const condition = expression(node.condition, scope);
      const yes = expression(node.whenTrue, scope);
      const no = expression(node.whenFalse, scope);
      expect(node.condition, condition.type, 'boolean');
      expect(node.whenFalse, no.type, yes.type);
      return { kind: 'select', type: yes.type, condition, yes, no };
    }
    if (ts.isPrefixUnaryExpression(node) && node.operator === S.ExclamationToken) {
      const operand = expression(node.operand, scope);
      expect(node.operand, operand.type, 'boolean');
      return { kind: 'not', type: 'boolean', operand };
    }
    if (ts.isBinaryExpression(node) && operators.has(node.operatorToken.kind)) {
      const op = operators.get(node.operatorToken.kind);
      const left = expression(node.left, scope);
      const right = expression(node.right, scope);
      expect(node.right, right.type, left.type);
      if (op === '&&' || op === '||') expect(node.left, left.type, 'boolean');
      return { kind: 'binary', type: 'boolean', op, left, right };
    }
    reject(node, `unsupported expression ${S[node.kind]}`);
  }

  // Only closed, effect-free modules are accepted. Reject the entire file on any gap.
  function declare(node) {
    const name = identifier(node);
    if (names.has(name)) reject(node, 'duplicate top-level name');
    names.add(name);
    return name;
  }
  for (const statement of file.statements) {
    const request = moduleRequest(statement, verbatimModuleSyntax);
    if (request === 'erase' || ts.isInterfaceDeclaration(statement) || ts.isTypeAliasDeclaration(statement)) continue;
    if (request) reject(statement, `unsupported module statement ${S[statement.kind]} (${request})`);
    if (statement.modifiers?.some(modifier => modifier.kind !== S.ExportKeyword)) {
      reject(statement, 'unsupported declaration modifier');
    }
    const exported = !!statement.modifiers?.length;
    if (ts.isVariableStatement(statement) && (statement.declarationList.flags & ts.NodeFlags.BlockScoped) === ts.NodeFlags.Const) {
      for (const declaration of statement.declarationList.declarations) {
        const name = declare(declaration.name);
        const value = declaration.initializer && literal(declaration.initializer);
        if (!value || declaration.exclamationToken) reject(declaration, 'expected constant literal');
        if (declaration.type) expect(declaration, primitive(declaration.type), value.type);
        // The prefix is stable and disjoint from parameter, function and pooled literal names.
        const rust = 'C_' + name;
        constants.push({ name, rust, exported, ...value });
        globals.set(name, { rust, type: value.type });
      }
    } else if (ts.isFunctionDeclaration(statement)) {
      functions.push({ node: statement, name: declare(statement.name), exported });
    } else {
      reject(statement, `unsupported module statement ${S[statement.kind]}`);
    }
  }
  const bindings = functions.map(({ node, name, exported }) => {
    if (node.asteriskToken || node.typeParameters || node.body?.statements.length !== 1) {
      reject(node, 'expected a synchronous function with a single return');
    }
    const result = node.body.statements[0];
    if (!ts.isReturnStatement(result) || !result.expression) reject(result, 'expected a return expression');
    const scope = new Map(globals);
    const locals = new Set();
    const params = node.parameters.map(param => {
      if (param.dotDotDotToken || param.questionToken || param.initializer || param.modifiers) {
        reject(param, 'optional, rest, decorated and default parameters are outside this fragment');
      }
      const name = identifier(param.name);
      if (name === 'this' || locals.has(name)) reject(param, 'unsupported parameter binding');
      locals.add(name);
      const binding = { name, type: primitive(param.type), rust: 'p_' + name };
      scope.set(name, binding);
      return binding;
    });
    const body = expression(result.expression, scope);
    const type = primitive(node.type);
    expect(result, body.type, type);
    return { name, rust: 'f_' + name, exported, params, type, body };
  });
  return { constants, functions: bindings };
}

function constItem(symbol, value, exported) {
  const prefix = exported ? 'pub ' : '';
  if (typeof value === 'boolean') return `${prefix}const ${symbol}: bool = ${value};`;
  if (typeof value === 'number') {
    const bits = Buffer.alloc(8);
    bits.writeDoubleBE(value);
    return `${prefix}const ${symbol}: f64 = f64::from_bits(0x${bits.toString('hex')});`;
  }
  return `${prefix}const ${symbol}: &[u16] = &[${units(value).join(', ')}];`;
}

export function renderRust(module) {
  const pool = new Map();
  function emit(expr) {
    switch (expr.kind) {
      case 'literal':
        if (expr.type === 'boolean') return String(expr.value);
        if (!pool.has(expr.value)) pool.set(expr.value, 'TEXT_' + pool.size);
        return pool.get(expr.value);
      case 'ref': return expr.rust;
      case 'not': return `(!${emit(expr.operand)})`;
      case 'binary': return `(${emit(expr.left)} ${expr.op} ${emit(expr.right)})`;
      case 'select': return `(if ${emit(expr.condition)} { ${emit(expr.yes)} } else { ${emit(expr.no)} })`;
      default: throw new Error('unhandled expression: ' + expr.kind);
    }
  }
  const functionItems = module.functions.map(fn => {
    const hasInputString = fn.params.some(p => p.type === 'string');
    const borrow = hasInputString && fn.type === 'string';
    const params = fn.params.map(p => {
      const ty = p.type === 'boolean' ? 'bool' : borrow ? "&'a [u16]" : '&[u16]';
      return p.rust + ': ' + ty;
    });
    const ty = fn.type === 'boolean' ? 'bool' : borrow ? "&'a [u16]" : "&'static [u16]";
    return `${fn.exported ? 'pub ' : ''}fn ${fn.rust}${borrow ? "<'a>" : ''}(${params.join(', ')}) -> ${ty} {\n    ${emit(fn.body)}\n}`;
  });
  return [
    '// Generated from TypeScript. String values are borrowed UTF-16 code units.',
    '#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]',
    ...module.constants.map(c => constItem(c.rust, c.value, c.exported)),
    ...Array.from(pool, ([value, symbol]) => constItem(symbol, value, false)),
    ...functionItems
  ].join('\n\n') + '\n';
}

// This pass proves individual exported primitive values after successful ESM
// initialization. It does not translate the module, load dependencies, or
// establish that the enclosing module can be initialized by Rust.
const numericOperation = new Map([
  [S.MinusToken, (a, b) => a - b], [S.AsteriskToken, (a, b) => a * b],
  [S.SlashToken, (a, b) => a / b], [S.PercentToken, (a, b) => a % b],
  [S.AsteriskAsteriskToken, (a, b) => a ** b],
  [S.AmpersandToken, (a, b) => a & b], [S.BarToken, (a, b) => a | b],
  [S.CaretToken, (a, b) => a ^ b], [S.LessThanLessThanToken, (a, b) => a << b],
  [S.GreaterThanGreaterThanToken, (a, b) => a >> b],
  [S.GreaterThanGreaterThanGreaterThanToken, (a, b) => a >>> b],
]);
function primitiveLiteral(node) {
  if (ts.isStringLiteralLike(node)) return node.text;
  if (ts.isNumericLiteral(node)) return Number(node.text);
  if (node.kind === S.TrueKeyword) return true;
  if (node.kind === S.FalseKeyword) return false;
}
function typeMatches(type, value, aliases, seen = new Set()) {
  if (ts.isParenthesizedTypeNode(type)) return typeMatches(type.type, value, aliases, seen);
  if (ts.isLiteralTypeNode(type)) {
    const n = type.literal;
    if (ts.isPrefixUnaryExpression(n) && n.operator === S.MinusToken && ts.isNumericLiteral(n.operand)) {
      return value === -Number(n.operand.text);
    }
    return value === primitiveLiteral(n);
  }
  if (ts.isTypeReferenceNode(type) && ts.isIdentifier(type.typeName) && !type.typeArguments) {
    const alias = type.typeName.text;
    if (!aliases.get(alias) || seen.has(alias)) return false;
    seen.add(alias);
    return typeMatches(aliases.get(alias), value, aliases, seen);
  }
  return type.kind === ({ string:S.StringKeyword, boolean:S.BooleanKeyword, number:S.NumberKeyword })[typeof value];
}
function constantValue(node, locals, aliases, reads) {
  if (!node) return;
  const literal = primitiveLiteral(node);
  if (literal !== undefined) return literal;
  const get = n => constantValue(n, locals, aliases, reads);
  if (ts.isParenthesizedExpression(node)) return get(node.expression);
  if (ts.isIdentifier(node)) {
    const binding = locals.get(node.text);
    if (binding) {
      reads.add(node.text);
      return binding.value;
    }
  }
  if (ts.isAsExpression(node) || ts.isTypeAssertionExpression(node) || ts.isSatisfiesExpression(node)) {
    const value = get(node.expression), t = node.type;
    if (value === undefined) return;
    if (!ts.isSatisfiesExpression(node) && ts.isTypeReferenceNode(t) && ts.isIdentifier(t.typeName)
      && t.typeName.text === 'const' && !t.typeArguments) return value;
    if (typeMatches(t, value, aliases)) return value;
  }
  if (ts.isPrefixUnaryExpression(node)) {
    const value = get(node.operand);
    if (value === undefined) return;
    if (node.operator === S.ExclamationToken) return !value;
    if (typeof value !== 'number') return;
    if (node.operator === S.PlusToken) return value;
    if (node.operator === S.MinusToken) return -value;
    if (node.operator === S.TildeToken) return ~value;
  }
  if (ts.isBinaryExpression(node)) {
    const a = get(node.left), b = get(node.right), op = node.operatorToken.kind;
    if (a === undefined || b === undefined) return;
    if (op === S.EqualsEqualsEqualsToken) return a === b;
    if (op === S.ExclamationEqualsEqualsToken) return a !== b;
    if (op === S.AmpersandAmpersandToken) return a && b;
    if (op === S.BarBarToken) return a || b;
    if (op === S.PlusToken && (typeof a === 'string' || typeof b === 'string')) return String(a) + String(b);
    if (typeof a === 'number' && typeof b === 'number') {
      if (op === S.PlusToken) return a + b;
      return numericOperation.get(op)?.(a, b);
    }
  }
  if (ts.isConditionalExpression(node)) {
    const condition = get(node.condition), yes = get(node.whenTrue), no = get(node.whenFalse);
    if (condition !== undefined && yes !== undefined && no !== undefined) return condition ? yes : no;
  }
}
const rustName = name => /^[A-Za-z_][A-Za-z0-9_]*$/.test(name);

export function partialScalarDeclarations(path, source, { exclude = [], localOnly = false } = {}) {
  const file = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true);
  if (file.parseDiagnostics.length || !ts.isExternalModule(file)) return;
  const blocked = new Set(), seen = new Set(), aliases = new Map();
  function declare(name) {
    if (!name) return;
    if (ts.isIdentifier(name)) {
      if (seen.has(name.text)) blocked.add(name.text);
      seen.add(name.text);
    } else if (ts.isBindingPattern(name)) {
      for (const e of name.elements) if (ts.isBindingElement(e)) declare(e.name);
    }
  }
  for (const s of file.statements) {
    if (ts.isTypeAliasDeclaration(s)) {
      aliases.set(s.name.text, aliases.has(s.name.text) || s.typeParameters ? null : s.type);
    } else if (!ts.isInterfaceDeclaration(s)) declare(s.name);
    if (ts.isImportDeclaration(s) && s.importClause) {
      declare(s.importClause.name);
      const list = s.importClause.namedBindings;
      if (list && ts.isNamedImports(list)) for (const spec of list.elements) declare(spec.name);
      else if (list) declare(list.name);
    }
    if (ts.isVariableStatement(s)) for (const d of s.declarationList.declarations) declare(d.name);
  }
  const locals = new Map(), names = new Map(), excluded = new Set(exclude);
  function publish(name, local, value) {
    // A conflicting public binding must not be reconstructed from just one declaration.
    names.set(name, names.has(name) ? null : { local, value });
  }
  for (const s of file.statements) {
    if (ts.isVariableStatement(s)) {
      const exported = s.modifiers?.some(m => m.kind === S.ExportKeyword);
      const simple = !s.modifiers?.some(m => m.kind !== S.ExportKeyword) &&
        (s.declarationList.flags & ts.NodeFlags.BlockScoped) === ts.NodeFlags.Const;
      for (const d of s.declarationList.declarations) {
        if (!ts.isIdentifier(d.name)) continue;
        const local = d.name.text;
        if (simple && !d.exclamationToken && !blocked.has(local)) {
          const reads = new Set();
          const value = constantValue(d.initializer, locals, aliases, reads);
          if (value !== undefined && (!d.type || typeMatches(d.type, value, aliases))) {
            locals.set(local, { value, dependencies:[...reads], declaration:d });
          }
        }
        if (exported) publish(local, local);
      }
    } else if (ts.isExportDeclaration(s) && !s.isTypeOnly) {
      const list = s.exportClause;
      if (list && ts.isNamedExports(list)) {
        for (const e of list.elements) {
          if (!e.isTypeOnly) publish(e.name.text, s.moduleSpecifier ? undefined : (e.propertyName ?? e.name).text);
        }
      } else if (list) publish(list.name.text);
    } else if (ts.isExportAssignment(s) && !s.isExportEquals) {
      const reads = new Set();
      const value = constantValue(s.expression, locals, aliases, reads);
      publish('default', undefined, value === undefined ? undefined : { value, dependencies:[...reads] });
    } else if (s.modifiers?.some(m => m.kind === S.ExportKeyword) && !ts.isTypeAliasDeclaration(s) && !ts.isInterfaceDeclaration(s)) {
      if (s.modifiers.some(m => m.kind === S.DefaultKeyword)) publish('default');
      else if (s.name && ts.isIdentifier(s.name)) publish(s.name.text);
    }
  }
  if (localOnly) {
    const published = new Set([...names.values()].map(binding => binding?.local));
    for (const stmt of file.statements) {
      if (!ts.isExportAssignment(stmt)) continue;
      let expression = stmt.expression;
      while (ts.isParenthesizedExpression(expression) || ts.isAsExpression(expression) || ts.isSatisfiesExpression(expression)) expression = expression.expression;
      if (ts.isIdentifier(expression)) published.add(expression.text);
    }
    const bindings = [], lines = ['#![allow(non_upper_case_globals, dead_code)]'];
    for (const [name, {value, dependencies, declaration}] of locals) {
      if (published.has(name) || !rustName(name)) continue;
      const symbol = 'LOCAL_' + name;
      lines.push(constItem(symbol, value, false));
      bindings.push({name, symbol, type:typeof value, dependencies, range:[declaration.getStart(), declaration.end]});
    }
    if (bindings.length) return {bindings, code:lines.join('\n') + '\n'};
    return;
  }
  const exports = [], lines = ['// Exported primitive values after successful TypeScript module initialization.', '#![allow(non_upper_case_globals, dead_code)]'];
  for (const [name, binding] of names) {
    if (!binding || excluded.has(name) || !rustName(name)) continue;
    const result = binding.value ?? locals.get(binding.local);
    if (!result) continue;
    const rust = 'C_' + name;
    exports.push({ name, rust, type:typeof result.value, local:binding.local ?? null, dependencies:result.dependencies });
    lines.push(constItem(rust, result.value, true));
  }
  if (exports.length) return { exports, code:lines.join('\n') + '\n' };
}

