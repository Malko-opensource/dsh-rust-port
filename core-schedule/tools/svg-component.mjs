// Translate closed presentational SVG functions. Other React components need
// lifecycle, slot, or DOM-specific rules and stay in the worklist.
import ts from 'typescript';

const elements = new Set('svg g path circle ellipse rect line polyline polygon'.split(' '));
const attributes = new Set(('width height viewBox fill stroke d cx cy r rx ry x y x1 y1 x2 y2 points opacity '
  + 'xmlns aria-hidden role focusable className fillRule clipRule strokeWidth strokeLinecap strokeLinejoin '
  + 'strokeDasharray strokeDashoffset fillOpacity strokeOpacity vectorEffect transform').split(' '));
const attrName = name => name === 'className' ? 'class' : name === 'viewBox' ? name : name.replace(/[A-Z]/g, c => '-' + c.toLowerCase());
const isId = node => node && ts.isIdentifier(node) && /^[a-zA-Z_][a-zA-Z0-9_]*$/.test(node.text);
const unwrap = node => ts.isParenthesizedExpression(node) ? unwrap(node.expression) : node;

export function svgComponent(path, source) {
  const tree = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  function fail(node, reason) {
    const pos = tree.getLineAndCharacterOfPosition(node.getStart(tree));
    throw new Error(`${path}:${pos.line + 1}:${pos.character + 1}: ${reason}`);
  }
  if (tree.parseDiagnostics.length) fail(tree, 'invalid TSX');
  const statements = tree.statements.filter(s => !(ts.isImportDeclaration(s) && s.importClause?.isTypeOnly));
  const propDeclarations = statements.filter(s => ts.isInterfaceDeclaration(s) || ts.isTypeAliasDeclaration(s));
  const fn = statements.find(ts.isFunctionDeclaration);
  if (propDeclarations.length > 1 || statements.length !== propDeclarations.length + 1 || !fn || !isId(fn.name)
      || fn.modifiers?.length !== 1 || fn.modifiers[0].kind !== ts.SyntaxKind.ExportKeyword
      || fn.typeParameters || fn.asteriskToken || fn.parameters.length > 1) {
    fail(tree, 'requires component or dependency adapter');
  }
  const props = new Map();
  const param = fn.parameters[0];
  const declaration = propDeclarations[0];
  let namedType;
  if (declaration) {
    const type = param?.type;
    if (!isId(declaration.name) || declaration.typeParameters ||
        declaration.modifiers?.some(m => m.kind !== ts.SyntaxKind.ExportKeyword) ||
        !type || !ts.isTypeReferenceNode(type) || type.typeArguments ||
        !isId(type.typeName) || type.typeName.text !== declaration.name.text) {
      fail(declaration, 'requires one local props declaration used by the SVG parameter');
    }
    if (ts.isInterfaceDeclaration(declaration) ? declaration.heritageClauses :
        !ts.isTypeLiteralNode(declaration.type)) fail(declaration, 'requires a closed scalar props object');
    namedType = declaration.name.text;
  }
  if (param) {
    if (!ts.isObjectBindingPattern(param.name) || param.initializer || param.dotDotDotToken
        || !param.type || (!declaration && !ts.isTypeLiteralNode(param.type))) fail(param, 'requires typed scalar props');
    const members = declaration ? (ts.isInterfaceDeclaration(declaration) ? declaration.members : declaration.type.members) : param.type.members;
    const names = new Set();
    for (const member of members) {
      if (!ts.isPropertySignature(member) || !isId(member.name) || !member.type) fail(member, 'unsupported prop');
      if (names.has(member.name.text) || member.modifiers?.some(m => m.kind !== ts.SyntaxKind.ReadonlyKeyword)) fail(member, 'unsupported prop');
      names.add(member.name.text);
      const types = ts.isUnionTypeNode(member.type) ? member.type.types : [member.type];
      if (!types.every(t => [ts.SyntaxKind.StringKeyword, ts.SyntaxKind.NumberKeyword, ts.SyntaxKind.UndefinedKeyword].includes(t.kind))) {
        fail(member, 'requires string or numeric SVG props');
      }
    }
    for (const binding of param.name.elements) {
      if (!isId(binding.name) || binding.propertyName || binding.dotDotDotToken
          || props.has(binding.name.text) || !names.has(binding.name.text)) fail(binding, 'unsupported prop binding');
      const initial = binding.initializer;
      if (initial && !ts.isNumericLiteral(initial) && !ts.isStringLiteral(initial)) fail(initial, 'requires a literal default');
      const value = initial && (ts.isNumericLiteral(initial) ? String(Number(initial.text)) : JSON.stringify(initial.text));
      if (value?.includes('<')) fail(initial, 'unsupported default text');
      props.set(binding.name.text, value);
    }
  }
  const statement = fn.body?.statements[0];
  if (fn.body?.statements.length !== 1 || !ts.isReturnStatement(statement) || !statement.expression) fail(fn, 'requires a pure SVG return');
  function draw(node, depth) {
    const leaf = ts.isJsxSelfClosingElement(node);
    if (!leaf && !ts.isJsxElement(node)) fail(node, 'unsupported SVG child');
    const opening = leaf ? node : node.openingElement;
    const tag = opening.tagName.getText(tree);
    if (!elements.has(tag) || (!depth && tag !== 'svg')) fail(node, 'requires intrinsic SVG elements');
    const attrs = opening.attributes.properties.map(attr => {
      if (!ts.isJsxAttribute(attr) || !attributes.has(attr.name.getText(tree))) fail(attr, 'unsupported SVG attribute');
      const key = attrName(attr.name.getText(tree));
      const value = attr.initializer;
      if (value && ts.isStringLiteral(value) && !/[&<>{}"\r\n]/.test(value.text)) return key + '="' + value.text + '"';
      if (value && ts.isJsxExpression(value) && value.expression) {
        if (ts.isNumericLiteral(value.expression)) return key + '="' + Number(value.expression.text) + '"';
        if (isId(value.expression) && props.has(value.expression.text)) return key + '={' + value.expression.text + '}';
      }
      fail(attr, 'requires literal or bound attribute');
    });
    const children = leaf ? [] : node.children.filter(child => !(ts.isJsxText(child) && /^\s*$/.test(child.text) && child.text.includes('\n')));
    const head = [tag, ...attrs].join(' ');
    const indent = '  '.repeat(depth);
    if (!children.length) return indent + '<' + head + '></' + tag + '>';
    return indent + '<' + head + '>\n' + children.map(child => draw(child, depth + 1)).join('\n') + '\n' + indent + '</' + tag + '>';
  }
  const bindings = [...props].map(([key, initial]) => initial === undefined ? key : key + ' = ' + initial);
  // The module script preserves a source export (or its privacy) while sharing
  // the single validated declaration with the component's typed props binding.
  const typeScript = declaration ? '<script module lang="ts">\n' +
    ts.createPrinter({ removeComments: true }).printNode(ts.EmitHint.Unspecified, declaration, tree) +
    '\n</script>\n\n' : '';
  const script = bindings.length || namedType ? '<script' + (namedType ? ' lang="ts"' : '') +
    '>\n  let { ' + bindings.join(', ') + ' }' + (namedType ? ': ' + namedType : '') + ' = $props();\n</script>\n\n' : '';
  return { name: fn.name.text, code: typeScript + script + draw(unwrap(statement.expression), 0) + '\n' };
}
