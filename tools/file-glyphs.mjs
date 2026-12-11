import ts from 'typescript';

const attrNames = new Map(Object.entries({
  width: 'width', height: 'height', className: 'class', viewBox: 'viewBox', fill: 'fill',
  xmlns: 'xmlns', 'aria-hidden': 'aria-hidden', d: 'd', color: 'color', transform: 'transform',
  'data-file-type-mark': 'data-file-type-mark', stroke: 'stroke', strokeWidth: 'stroke-width',
  fillOpacity: 'fill-opacity', fillRule: 'fill-rule', clipRule: 'clip-rule'
}));
const elements = new Set(['svg', 'path', 'g']);
const sizeProp = Symbol('size'), classProp = Symbol('className');
const escape = value => String(value).replace(/[&"<>{}]/g, c => '&#' + c.charCodeAt(0) + ';');

// Expand the source's closed switch and local JSX glyph factories without
// executing component code. Only size and the CSS class stay dynamic.
export function fileGlyphs(tree) {
  const functions = new Map(), literals = new Map([['undefined', undefined]]);
  const fail = node => { throw Error('Unsupported file glyph expression: ' + node.getText(tree).slice(0, 80)); };
  for (const stmt of tree.statements) {
    if (ts.isFunctionDeclaration(stmt) && stmt.name) functions.set(stmt.name.text, stmt);
    if (ts.isVariableStatement(stmt)) for (const decl of stmt.declarationList.declarations) {
      if (ts.isIdentifier(decl.name) && decl.initializer && ts.isStringLiteral(decl.initializer)) literals.set(decl.name.text, decl.initializer.text);
    }
  }
  function scalar(node, env) {
    if (ts.isStringLiteral(node)) return node.text;
    if (node.kind === ts.SyntaxKind.FalseKeyword) return false;
    if (ts.isIdentifier(node)) {
      if (env.has(node.text)) return env.get(node.text);
      if (literals.has(node.text)) return literals.get(node.text);
    }
    if (ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.ExclamationEqualsEqualsToken) {
      return scalar(node.left, env) !== scalar(node.right, env);
    }
    return fail(node);
  }
  function render(node, env, stack) {
    if (ts.isParenthesizedExpression(node)) return render(node.expression, env, stack);
    if (ts.isJsxText(node)) return node.text.trim() === '' ? '' : fail(node);
    if (ts.isJsxExpression(node)) return node.expression ? render(node.expression, env, stack) : '';
    if (ts.isConditionalExpression(node)) return render(scalar(node.condition, env) ? node.whenTrue : node.whenFalse, env, stack);
    if (ts.isBinaryExpression(node) && node.operatorToken.kind === ts.SyntaxKind.AmpersandAmpersandToken) {
      return scalar(node.left, env) ? render(node.right, env, stack) : '';
    }
    if (ts.isIdentifier(node) && node.text === 'children') return env.get('children') ?? '';
    const tag = ts.isJsxElement(node) ? node.openingElement : node;
    if (!ts.isJsxOpeningElement(tag) && !ts.isJsxSelfClosingElement(tag)) return fail(node);
    const name = tag.tagName.getText(tree);
    const props = new Map();
    for (const attr of tag.attributes.properties) {
      if (!ts.isJsxAttribute(attr)) fail(attr);
      const value = attr.initializer;
      props.set(attr.name.getText(tree), value ? scalar(ts.isJsxExpression(value) ? value.expression : value, env) : true);
    }
    const children = ts.isJsxElement(node) ? node.children.map(c => render(c, env, stack)).join('') : '';
    if (elements.has(name)) {
      const attrs = [];
      for (const [key, value] of props) {
        if (!attrNames.has(key)) fail(tag);
        if (value === undefined) continue;
        const expr = value === sizeProp ? '{size}' : value === classProp ? '{className}' : '"' + escape(value) + '"';
        attrs.push(attrNames.get(key) + '=' + expr);
      }
      return '<' + [name, ...attrs].join(' ') + '>' + children + '</' + name + '>';
    }
    const fn = functions.get(name);
    if (!fn || stack.has(name) || fn.parameters.length !== 1 || !ts.isObjectBindingPattern(fn.parameters[0].name)
        || fn.body?.statements.length !== 1 || !ts.isReturnStatement(fn.body.statements[0])) fail(tag);
    if (children) props.set('children', children);
    const local = new Map();
    for (const p of fn.parameters[0].name.elements) {
      if (!ts.isIdentifier(p.name) || p.dotDotDotToken || p.propertyName) fail(p);
      const key = p.name.text;
      local.set(key, props.get(key) ?? (p.initializer ? scalar(p.initializer, env) : undefined));
    }
    return render(fn.body.statements[0].expression, local, new Set([...stack, name]));
  }
  const selector = functions.get('glyph')?.body?.statements[0];
  if (!selector || !ts.isSwitchStatement(selector) || selector.expression.getText(tree) !== 'type') throw Error('Missing file glyph selector');
  const branches = [];
  for (const clause of selector.caseBlock.clauses) {
    if (ts.isDefaultClause(clause)) continue;
    if (!ts.isStringLiteral(clause.expression) || clause.statements.length !== 1 || !ts.isReturnStatement(clause.statements[0])) fail(clause);
    const kind = JSON.stringify(clause.expression.text);
    const env = new Map([['size', sizeProp], ['className', classProp]]);
    branches.push((branches.length ? '{:else if' : '{#if') + ' type === ' + kind + '}\n  ' + render(clause.statements[0].expression, env, new Set()));
  }
  if (!branches.length) throw Error('Empty file glyph selector');
  const script = '<script>\n  let { type, size, className } = $props();\n' +
    '  function invalid(value) { throw new Error("unreachable traditional file type: " + String(value)); }\n</script>';
  return [script, ...branches, '{:else}{invalid(type)}{/if}', ''].join('\n');
}
