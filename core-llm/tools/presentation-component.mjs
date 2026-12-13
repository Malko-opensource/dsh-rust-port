import ts from 'typescript';
import { posix } from 'node:path';

const nodes = new Set(['button', 'span', 'div', 'img']);
const attributes = new Set(['type', 'className', 'alt', 'src', 'title', 'role', 'onClick']);

// Lower one exported DOM-only function. The expression subset distinguishes
// text, optional text, attributes, snippets and zero-argument callbacks.
export function presentationComponent(path, source, cssFiles) {
  const file = ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const types = new Map(), props = new Map(), css = new Map(), snippets = new Set();
  const script = [], bindings = [];
  let component;
  const fail = () => { throw Error('component requires another presentation rule'); };
  function shape(node) {
    if (!node) fail();
    if (ts.isTypeReferenceNode(node)) {
      const name = node.typeName.getText(file);
      if (snippets.has(name)) return 'snippet';
      if (types.has(name)) return types.get(name);
    }
    if (ts.isTypeLiteralNode(node)) return fields(node.members);
    if (ts.isFunctionTypeNode(node)) return {args: node.parameters.map(p => shape(p.type)), returns: shape(node.type)};
    if (ts.isUnionTypeNode(node)) {
      const members = new Set(node.types.map(shape));
      if (members.size===2 && members.has('string') && members.has('undefined')) return 'string?';
      if (members.size===1) return [...members][0];
    }
    if (ts.isLiteralTypeNode(node) && ts.isStringLiteral(node.literal)) return 'string';
    return new Map([[ts.SyntaxKind.StringKeyword,'string'],[ts.SyntaxKind.VoidKeyword,'void'],
      [ts.SyntaxKind.BooleanKeyword,'boolean'],[ts.SyntaxKind.NumberKeyword,'number'],
      [ts.SyntaxKind.UndefinedKeyword,'undefined']]).get(node.kind) ?? fail();
  }
  function fields(members) {
    const result = new Map();
    for (const m of members) {
      if (!ts.isPropertySignature(m) || !ts.isIdentifier(m.name) || result.has(m.name.text)) fail();
      let t = shape(m.type);
      if (m.questionToken && t === 'string') t = 'string?';
      else if (m.questionToken && t !== 'string?') fail();
      result.set(m.name.text,t);
    }
    return result;
  }
  if (file.parseDiagnostics.length) fail();
  for (const s of file.statements) {
    if (ts.isImportDeclaration(s)) {
      const clause=s.importClause, target=s.moduleSpecifier.text;
      if (!clause) fail();
      if (clause.isTypeOnly) {
        if (target==='react' && clause.namedBindings && ts.isNamedImports(clause.namedBindings)) {
          for (const item of clause.namedBindings.elements) {
            if ((item.propertyName??item.name).text==='ReactNode') snippets.add(item.name.text);
          }
        }
      } else {
        if (!clause.name || clause.namedBindings || !target.startsWith('.') || !target.endsWith('.module.css')) fail();
        const src=posix.normalize(posix.join(posix.dirname(path),target));
        if (!cssFiles.has(src)) fail();
        css.set(clause.name.text, src);
        script.push('import '+clause.name.text+' from '+JSON.stringify(target)+';');
      }
    } else if (ts.isInterfaceDeclaration(s) && !s.modifiers?.length && !s.heritageClauses && !s.typeParameters) {
      types.set(s.name.text,fields(s.members));
    } else if (ts.isFunctionDeclaration(s) && s.modifiers?.length===1 && s.modifiers[0].kind===ts.SyntaxKind.ExportKeyword && !component) component=s;
    else fail();
  }
  if (!component?.name || component.asteriskToken || component.typeParameters || component.parameters.length!==1 ||
      component.body?.statements.length!==1 || !ts.isReturnStatement(component.body.statements[0])) fail();
  const param=component.parameters[0];
  if (!ts.isObjectBindingPattern(param.name) || param.initializer || param.dotDotDotToken) fail();
  const declared=shape(param.type);
  if (!(declared instanceof Map)) fail();
  for (const binding of param.name.elements) {
    if (!ts.isIdentifier(binding.name) || binding.propertyName || binding.dotDotDotToken) fail();
    const name=binding.name.text;
    if (!declared.has(name) || props.has(name)) fail();
    let t=declared.get(name), value=name;
    if (binding.initializer) {
      if (!ts.isStringLiteral(binding.initializer) || !['string?','string'].includes(t)) fail();
      value+=' = '+JSON.stringify(binding.initializer.text); t='string';
    }
    props.set(name,t); bindings.push(value);
  }
  function expression(n) {
    if (ts.isParenthesizedExpression(n)) return expression(n.expression);
    if (ts.isIdentifier(n) && props.has(n.text)) return props.get(n.text);
    if (ts.isStringLiteralLike(n)) return 'string';
    if (ts.isPropertyAccessExpression(n) && !n.questionDotToken) {
      if (ts.isIdentifier(n.expression) && css.has(n.expression.text)) return 'string';
      const object=expression(n.expression);
      if (object instanceof Map && object.has(n.name.text)) return object.get(n.name.text);
    }
    if (ts.isTemplateExpression(n) && n.templateSpans.every(s => ['string','string?','number','boolean'].includes(expression(s.expression)))) return 'string';
    if (ts.isConditionalExpression(n) && expression(n.condition)==='boolean') {
      const yes=expression(n.whenTrue);
      if (yes===expression(n.whenFalse)) return yes;
    }
    if (ts.isBinaryExpression(n) && n.operatorToken.kind===ts.SyntaxKind.EqualsEqualsEqualsToken &&
        expression(n.left)===expression(n.right)) return 'boolean';
    if (ts.isCallExpression(n) && !n.questionDotToken && !n.typeArguments) {
      const signature=expression(n.expression);
      if (signature?.args?.length===n.arguments.length && signature.args.every((t,i)=>t===expression(n.arguments[i]))) return signature.returns;
    }
    fail();
  }
  function js(node) {
    const text=node.getText(file);
    if (/<\/script|[\u2028\u2029]/i.test(text)) fail();
    return text;
  }
  function render(node) {
    if (!node) fail();
    if (ts.isParenthesizedExpression(node)) return render(node.expression);
    if (ts.isJsxExpression(node)) {
      const e=node.expression;
      if (!e) fail();
      const t=expression(e);
      if (t==='snippet' && ts.isIdentifier(e)) return '{@render '+e.text+'?.()}';
      if (t==='string' || t==='number') return '{'+js(e)+'}';
      fail();
    }
    if (ts.isJsxText(node)) {
      if (!node.text.trim() && /[\r\n]/.test(node.text)) return '';
      fail();
    }
    const element=ts.isJsxElement(node) ? node.openingElement : node;
    if (!ts.isJsxOpeningElement(element) && !ts.isJsxSelfClosingElement(element)) fail();
    const tag=element.tagName.getText(file);
    if (!nodes.has(tag)) fail();
    const attrs=[], names=new Set();
    for (const a of element.attributes.properties) {
      if (!ts.isJsxAttribute(a) || !ts.isIdentifier(a.name)) fail();
      let name=a.name.text;
      if (names.has(name) || (!attributes.has(name) && !/^(?:aria|data)-[a-z][a-z0-9-]*$/.test(name))) fail();
      names.add(name);
      const init=a.initializer;
      let v;
      if (!init) {
        if (!name.startsWith('data-') && !name.startsWith('aria-')) fail();
        v='"true"';
      } else if (ts.isStringLiteral(init)) {
        if (!/^[\w -]*$/.test(init.text) || name==='onClick') fail();
        v=JSON.stringify(init.text);
      } else if (ts.isJsxExpression(init) && init.expression) {
        const t=expression(init.expression), raw=js(init.expression);
        if (name==='onClick') {
          if (tag!=='button' || !ts.isIdentifier(init.expression) || t?.args?.length!==0 || t.returns!=='void') fail();
          name='onclick'; v='{() => '+raw+'()}';
        } else {
          if (!['string','string?'].includes(t) && !(name.startsWith('aria-') && t==='boolean')) fail();
          v=name==='src' ? '{('+raw+') || null}' : '{'+raw+'}';
        }
      } else fail();
      attrs.push((name==='className'?'class':name)+'='+v);
    }
    const head='<'+[tag,...attrs].join(' ');
    const content=ts.isJsxElement(node)?node.children.map(render).join(''):'';
    if (tag==='img') { if (content) fail(); return head+' />'; }
    return head+'>'+content+'</'+tag+'>';
  }
  const markup=render(component.body.statements[0].expression);
  script.push('let { '+bindings.join(', ')+' } = $props();');
  function describe(value) {
    if (value instanceof Map) return {fields:Object.fromEntries([...value].map(([k,v]) => [k,describe(v)]))};
    if (value?.args) return {args:value.args.map(describe),returns:describe(value.returns)};
    return value;
  }
  return {name:component.name.text, props:Object.fromEntries([...props].map(([k,v])=>[k,describe(v)])), code:'<script>\n  '+script.join('\n  ')+'\n</script>\n\n'+markup+'\n', styles:[...css.values()]};
}
