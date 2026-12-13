import ts from 'typescript';
import {popupMarkup} from '../../../tools/popup-markup.mjs';
import {namedFunction, popupTree, raw} from '../../../tools/popup-hooks.mjs';

export const trajectoryToolbarSource = 'packages/client/ui-trajectory/src/client/TrajectoryToolbar.tsx';
const directory = 'app/src/trajectory-toolbar/';
const name = 'TrajectoryToolbar';
const nativeTags = new Set(['div','button','svg','circle','path','span','input']);
const icons = '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
const css = '../ported/packages/client/ui-trajectory/src/client/TrajectoryToolbar.module.css';
const imports = new Map([
  ['@deepseek-ai/dsh-client-ui-slots/client',['type','TranslateNS']],
  ['@deepseek-ai/dsh-client-ui-primitives/client',['value','IconSearchOutlineRegular']],
  ['./locales.ts',['type','NS']],
  ['./TrajectoryToolbar.module.css',['default','css']],
]);

function check(condition, detail) {
  if (!condition) throw Error('Unsupported trajectory toolbar ' + detail);
}

function checkedModule(tree) {
  const component = namedFunction(tree,name);
  const types = tree.statements.filter(ts.isInterfaceDeclaration);
  const props = types[0];
  check(types.length === 1 && props.name.text === name + 'Props' && !props.heritageClauses, 'props declaration');
  check([component,props].every(node => node.modifiers?.some(modifier => modifier.kind === ts.SyntaxKind.ExportKeyword)), 'exports');
  const found = new Set();
  for (const node of tree.statements) {
    if (node === component || node === props) continue;
    check(ts.isImportDeclaration(node), 'module initialization');
    const path = node.moduleSpecifier.text, expected = imports.get(path), clause = node.importClause;
    check(expected && clause && !found.has(path), 'import ' + path);
    const [kind, symbol] = expected;
    if (kind === 'default') check(!clause.isTypeOnly && clause.name?.text === symbol && !clause.namedBindings, 'CSS binding');
    else {
      const named = clause.namedBindings;
      check(!clause.name && clause.isTypeOnly === (kind === 'type') && named && ts.isNamedImports(named) &&
        named.elements.length === 1 && !named.elements[0].propertyName && named.elements[0].name.text === symbol, 'binding ' + path);
    }
    found.add(path);
  }
  check(found.size === imports.size, 'module imports');
  const input = component.parameters[0];
  check(component.parameters.length === 1 && ts.isObjectBindingPattern(input.name) &&
    input.type?.getText(tree) === props.name.text && input.name.elements.every(binding =>
      ts.isIdentifier(binding.name) && !binding.propertyName && !binding.initializer && !binding.dotDotDotToken), 'props bindings');
  check(props.members.every(member => ts.isPropertySignature(member) && ts.isIdentifier(member.name) && !member.questionToken) &&
    props.members.map(v => v.name.text).sort().join() === input.name.elements.map(v => v.name.text).sort().join(), 'props coverage');
  return props;
}

export function trajectoryToolbarFiles(source) {
  const rawText = String(source);
  const tree = ts.createSourceFile(trajectoryToolbarSource, rawText, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  check(!tree.parseDiagnostics.length, 'syntax');
  const props = checkedModule(tree);
  const js = popupTree(trajectoryToolbarSource,rawText);
  const component = namedFunction(js,name);
  const body = component.body.statements;
  check(body.length === 1 && ts.isReturnStatement(body[0]) && body[0].expression, 'render body');
  const native = popupMarkup(name,{}, {nativeTags});
  let controls = 0;
  const markup = popupMarkup(name,{}, {nativeTags, expression:node => {
    if (!ts.isJsxSelfClosingElement(node) || raw(node.tagName) !== 'input') return;
    const attributes = new Map(node.attributes.properties.map(a => [raw(a.name),a.initializer]));
    const change = attributes.get('onChange'), value = attributes.get('value'), type = attributes.get('type');
    check(type && ts.isStringLiteral(type) && type.text === 'search' &&
      change && ts.isJsxExpression(change) && ts.isArrowFunction(change.expression) &&
      value && ts.isJsxExpression(value) && ts.isIdentifier(value.expression), 'controlled search');
    controls++;
    const handler = raw(change.expression), binding = raw(value.expression);
    const printed = native.render(node);
    const attr = 'onchange={' + handler + '}';
    check(printed.includes(attr) && printed.endsWith('></input>'), 'input rendering');
    return printed.replace(attr, '{...controlledInput(() => ' + binding + ', ' + handler + ')}').slice(0,-9) + ' />';
  }});
  const rendered = markup.render(body[0].expression);
  check(controls === 1 && [...markup.imports].join() === 'IconSearchOutlineRegular', 'control ownership');
  const sourceProps = raw(component.parameters[0].name);
  const svelte = '<script>\n  import {flushSync} from "svelte";\n  import {IconSearchOutlineRegular} from "' + icons +
    '";\n  import css from "' + css + '";\n' +
    (markup.helpers.has('primaryClick') || native.helpers.has('primaryClick') ? '  import {primaryClick} from "../primitives/control-dom.js";\n' : '') +
    '  let ' + sourceProps + ' = $props();\n' +
    '  function controlledInput(read, notify) {\n' +
    '    function change(event) {\n      const field = event.currentTarget;\n      if (field.value === read()) return;\n' +
    '      try { notify(event); } finally {\n        flushSync();\n        const current = read();\n        if (field.value !== current) field.value = current;\n      }\n' +
    '    }\n    return {oninput:change, onchange:change};\n  }\n</script>\n' + rendered + '\n';
  const declaration = 'import type {Component} from "svelte";\n' +
    'import type {TranslateNS} from "../ported/packages/client/ui-slots/src/client/locale-types.js";\n' +
    'import type {NS} from "../client-modules/packages/client/ui-trajectory/src/client/locales.js";\n' +
    props.getText(tree) + '\nexport declare const ' + name + ': Component<' + props.name.text + '>;\n';
  return new Map([
    [directory + name + '.svelte', svelte],
    [directory + name + '.svelte.d.ts', 'export {' + name + ' as default} from "./index.js";\n'],
    [directory + 'index.js', 'export {default as ' + name + '} from "./' + name + '.svelte";\n'],
    [directory + 'index.d.ts', declaration],
  ]);
}
