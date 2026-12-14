import ts from 'typescript';
import { browserModule } from './browser-declarations.mjs';

const client = './ported/packages/client/';
const browser = client + 'ui-sidebar-browser/src/client/';
const icons = client + 'ui-primitives/src/client/icons/index.ts';
const prefix = 'packages/client/ui-sidebar-browser/src/client/';
const html = new Set(['div','form','button','input','span','section','p','svg','path']);
const components = new Set(['IconGlobeOutlineRegular','IconChevronLeftOutlineRegular','IconChevronRightOutlineRegular',
  'IconRefreshOutlineRegular','IconRightUpOutlineRegular','IconLinkOutlineRegular','Tooltip','Button','SandboxPolicyIcon']);
const attributes = new Map([['onSubmit','onsubmit'],['onClick','onclick'],['onChange','oninput'],['spellCheck','spellcheck'],
  ['strokeWidth','stroke-width'],['strokeLinejoin','stroke-linejoin'],['strokeLinecap','stroke-linecap']]);
const voidTags = new Set(['input']);

export function renderReturn(tree, name, extraComponents = [], snippets = []) {
  const fn = tree.statements.find(n => ts.isFunctionDeclaration(n) && n.name?.text === name);
  const returns = fn?.body?.statements.filter(ts.isReturnStatement);
  if (returns?.length !== 1) throw Error('Missing view return: ' + name);
  const text = n => n.getText(tree);
  function markup(raw, tooltipAnchor = false) {
    const n = ts.isJsxExpression(raw) ? raw.expression : raw;
    if (!n) return '';
    if (ts.isIdentifier(n) && snippets.includes(n.text)) return '{@render '+n.text+'()}';
    if (ts.isParenthesizedExpression(n)) return markup(n.expression, tooltipAnchor);
    if (ts.isJsxText(n)) {
      if (n.text.trim()) throw Error('Unexpected literal text in ' + name);
      return '';
    }
    if (ts.isJsxFragment(n)) return n.children.map(child => markup(child)).join('');
    if (ts.isBinaryExpression(n) && n.operatorToken.kind === ts.SyntaxKind.AmpersandAmpersandToken &&
        (ts.isJsxElement(n.right) || ts.isJsxSelfClosingElement(n.right)))
      return '{#if ' + text(n.left) + '}' + markup(n.right) + '{/if}';
    if (ts.isConditionalExpression(n) && ts.isJsxSelfClosingElement(n.whenTrue) && ts.isJsxSelfClosingElement(n.whenFalse))
      return '{#if ' + text(n.condition) + '}' + markup(n.whenTrue) + '{:else}' + markup(n.whenFalse) + '{/if}';
    if (!ts.isJsxSelfClosingElement(n) && !ts.isJsxElement(n)) {
      let nested = false;
      function check(x) {
        if (ts.isJsxElement(x) || ts.isJsxSelfClosingElement(x) || ts.isJsxFragment(x)) nested = true;
        ts.forEachChild(x, check);
      }
      check(n);
      if (nested) throw Error('Unsupported nested JSX in ' + name);
      return '{' + text(n) + '}';
    }
    const tag = ts.isJsxElement(n) ? n.openingElement : n;
    const tagName = text(tag.tagName);
    if (!html.has(tagName) && !components.has(tagName) && !extraComponents.includes(tagName)) throw Error('Unsupported browser view tag: ' + tagName);
    const attrs = [], handlers = [];
    for (const attr of tag.attributes.properties) {
      if (!ts.isJsxAttribute(attr)) throw Error('Unsupported browser props spread');
      const key = text(attr.name);
      if (/^on[A-Z]/.test(key) && !attributes.has(key)) throw Error('Unsupported browser event: ' + key);
      const prop = key === 'className' && html.has(tagName) ? 'class' : attributes.get(key) ?? key;
      const value = attr.initializer;
      if (tooltipAnchor && prop.startsWith('on')) {
        if (!value || !ts.isJsxExpression(value) || !value.expression) throw Error('Invalid tooltip callback');
        handlers.push(prop + ': ' + text(value.expression));
      } else attrs.push(prop + (value ? '=' + text(value) : '={true}'));
    }
    if (tagName === 'SandboxPolicyIcon') {
      if (attrs.join(' ') !== 'sandboxed={sandboxed}') throw Error('Unsupported sandbox icon props');
      return '{@render sandboxPolicyIcon(sandboxed)}';
    }
    if (tooltipAnchor) attrs.push('use:attach', '{...anchorEvents({' + handlers.join(', ') + '})}');
    const open = '<' + tagName + (attrs.length ? ' ' + attrs.join(' ') : '') + '>';
    if (voidTags.has(tagName)) return open;
    const children = ts.isJsxElement(n) ? [...n.children] : [];
    let content;
    if (tagName === 'Tooltip') {
      const anchors = children.filter(x => !ts.isJsxText(x) || x.text.trim());
      if (anchors.length !== 1 || !ts.isJsxElement(anchors[0]) || text(anchors[0].openingElement.tagName) !== 'button')
        throw Error('Unsupported browser tooltip anchor');
      content = '{#snippet children(attach, anchorEvents)}' + markup(anchors[0], true) + '{/snippet}';
    } else content = children.map(child => markup(child)).join('');
    return open + content + '</' + tagName + '>';
  }
  return markup(returns[0].expression);
}

export function browserViews(sources) {
  function tree(file) {
    const path = prefix + 'view/' + file + '.tsx';
    const source = ts.createSourceFile(path, sources.get(path).toString(), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
    if (source.parseDiagnostics.length) throw Error('Invalid browser JSX: ' + file);
    return source;
  }
  const body = tree('BrowserBody'), title = tree('BrowserTitle');
  function locals(source, name) {
    const fn = source.statements.find(n => ts.isFunctionDeclaration(n) && n.name?.text === name);
    const declarations = fn?.body?.statements.filter(ts.isVariableStatement).flatMap(s => [...s.declarationList.declarations]);
    if (!declarations) throw Error('Missing browser component: ' + name);
    return key => {
      const decl = declarations.find(d => d.name.getText(source) === key);
      if (!decl?.initializer) throw Error('Missing browser state binding: ' + key);
      return decl.initializer;
    };
  }
  const bodyLocal = locals(body, 'BrowserBody'), titleLocal = locals(title, 'BrowserTitle');
  const submit = bodyLocal('submit');
  if (!ts.isArrowFunction(submit) || submit.parameters.length !== 1 || !ts.isBlock(submit.body))
    throw Error('Unsupported address-bar submit handler');
  const paint = renderReturn(body,'BrowserBody');
  const shield = renderReturn(body,'SandboxPolicyIcon');
  const glyphs = [...new Set([...paint.matchAll(/<(Icon[A-Za-z]+)/g)].map(m => m[1]))];
  const component = (script, markup) => '<script>\n' + script.join('\n') + '\n</script>\n\n' + markup + '\n';
  const artworkPath = 'packages/client/ui-primitives/src/client/guide-artwork.tsx';
  const artwork = ts.createSourceFile(artworkPath, sources.get(artworkPath).toString(), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const guide = {};
  for (const fn of artwork.statements.filter(ts.isFunctionDeclaration)) {
    const prop = fn.parameters[0]?.name;
    if (fn.parameters.length !== 1 || !prop || !ts.isObjectBindingPattern(prop) ||
        prop.elements.length !== 2 || prop.elements[0].name.getText(artwork) !== 'size' ||
        !prop.elements[0].initializer || !ts.isNumericLiteral(prop.elements[0].initializer) ||
        prop.elements[1].getText(artwork) !== 'className') throw Error('Unsupported guide artwork props');
    guide[fn.name.text] = component(['  let { size = ' + prop.elements[0].initializer.text + ', className } = $props();'],
      renderReturn(artwork,fn.name.text));
  }
  if (!guide.GuideArtworkBrowser || !guide.GuideArtworkFiles) throw Error('Missing sidebar guide art');
  return {
    guide,
    chrome: component([
      '  import Button from "./primitives/Button.svelte";', '  import Tooltip from "./primitives/Tooltip.svelte";',
      '  import { ' + [...glyphs, 'SHIELD_OUTLINE_PATH', 'ICON_REGULAR_STROKE'].join(', ') + ' } from "' + icons + '";',
      '  import css from "' + browser + 'view/Browser.module.css";',
      '  let { tab, frame, restoreTarget, target, draft, setDraft, mountEpoch, viewportId, t, failure, loadUrl, restore, goBack, goForward, reload, setSandbox } = $props();',
      ...['unknown','externalUrl','sandboxed','error'].map(key =>
        '  const ' + key + ' = $derived(' + bodyLocal(key).getText(body) + ');'),
      '  function submit(' + submit.parameters[0].name.getText(body) + ') ' + submit.body.getText(body)
    ], '{#snippet sandboxPolicyIcon(sandboxed)}' + shield + '{/snippet}\n' + paint),
    title: component([
      '  import { IconGlobeOutlineRegular } from "' + icons + '";',
      '  import css from "' + browser + 'view/Browser.module.css";',
      '  import { currentBrowserTarget } from "' + browser + 'browser/BrowserPersistence.ts";',
      '  let { useTabInfo, useStore } = $props();', '  const tab = $derived(' + titleLocal('{ tab }').getText(title) + '.tab);',
      '  const entry = $derived(' + titleLocal('entry').getText(title) + ');'
    ], renderReturn(title,'BrowserTitle'))
  };
}


// The package asks its boot host for the native page factory. All shortcut,
// locale, slot and per-session registrations still come from the pinned plugin.
export function sidebarBrowserPlugin(sources) {
  const path = prefix + 'index.ts';
  const tree = ts.createSourceFile(path, sources.get(path).toString(), ts.ScriptTarget.Latest, true);
  const js = browserModule(tree, {target:'sidebar-browser-plugin.js',imports:{
    './view/BrowserBody.tsx':'./BrowserBody.svelte', './view/BrowserTitle.tsx':'./BrowserTitle.svelte',
    './browser/BrowserController.ts':browser + 'browser/BrowserController.js', './pages.ts':browser + 'pages.js',
    './electron/pages.ts':'./native-page-factory.js', './electron/workspace.ts':'./client-modules/' + prefix + 'electron/workspace.js',
    './definition.tsx':browser + 'definition.js', './locales.ts':browser + 'locales.js', './browser/store.ts':browser + 'browser/store.js'
  }});
  const ast = ts.createSourceFile('sidebar-plugin.js',js,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  const imports = ast.statements.filter(ts.isImportDeclaration);
  const native = imports.find(i => i.moduleSpecifier.text === './native-page-factory.js');
  const bindings = native?.importClause?.namedBindings;
  const apply = ast.statements.find(n => ts.isFunctionDeclaration(n) && n.name?.text === 'apply');
  const required = ast.statements.find(n => ts.isVariableStatement(n) && n.declarationList.declarations[0]?.name.getText(ast) === 'inject');
  if (!bindings || !ts.isNamedImports(bindings) || bindings.elements.length !== 1 ||
      bindings.elements[0].getText(ast) !== 'createElectronPage' || !apply?.body || !required ||
      ast.statements.length !== imports.length + 2) throw Error('Unsupported sidebar plugin assembly');
  const linked = imports.filter(i => i !== native).map(decl => {
    if (!decl.moduleSpecifier.text.endsWith('.svelte')) return decl.getText(ast);
    const names = decl.importClause?.namedBindings;
    if (!names || !ts.isNamedImports(names) || names.elements.length !== 1 || names.elements[0].propertyName)
      throw Error('Unsupported component import in browser plugin');
    return 'import ' + names.elements[0].name.text + ' from ' + JSON.stringify(decl.moduleSpecifier.text) + ';';
  });
  return linked.join('\n') + '\n' + required.getText(ast) +
    '\nexport function apply(ctx, createNativePage) ' +
    apply.body.getText(ast).replace(/\bcreateElectronPage\(/g,'createNativePage(') + '\n';
}
