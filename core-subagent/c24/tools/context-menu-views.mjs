import ts from 'typescript';
import {browserModule} from './browser-declarations.mjs';
import {namedFunction, popupTree, raw, unwrap} from './popup-hooks.mjs';
import {popupMarkup} from './popup-markup.mjs';

const base = 'packages/client/ui-context-menu/src/client/';
const out = 'app/src/context-menu/';
export const contextMenuSources = ['index.ts', 'Button.tsx', 'View.tsx'].map(name => base + name);

function check(ok, label) {
  if (!ok) throw Error('Unknown context-menu ' + label);
}

function menuPlugin(source) {
  const path = base+'index.ts', tree = ts.createSourceFile(path, source.toString(), ts.ScriptTarget.Latest, true);
  const imports = {
    '@deepseek-ai/dsh-client-store':'../ported/packages/client/store/src/client/index.ts',
    '@deepseek-ai/dsh-client-ui-primitives/client':'../component-menu.js',
    './external-trigger.ts':'../ported/'+base+'external-trigger.ts',
    './locales.ts':'../ported/'+base+'locales.ts',
    './View.tsx':'./MenuOverlay.svelte',
    './Button.tsx':'./ContextMenuButton.svelte',
  };
  for (const file of ['target-key', 'registry', 'store', 'trigger'])
    imports['./'+file+'.ts'] = '../client-modules/'+base+file+'.js';
  let code = browserModule(tree, {target:out+'index.js', imports});
  for (const component of ['MenuOverlay','ContextMenuButton']) {
    const named = 'import { '+component+' } from "./'+component+'.svelte";';
    check(code.includes(named), component+' import');
    code = code.replace(named,'import '+component+' from "./'+component+'.svelte";');
  }
  return code;
}

function reactiveDeclaration(statement) {
  const declarations = statement.declarationList?.declarations;
  check(declarations?.length === 1, 'render declaration');
  const declaration = declarations[0];
  return 'let '+raw(declaration.name)+' = $derived('+raw(declaration.initializer)+');';
}

function menuOverlay(tree) {
  const fn = namedFunction(tree,'MenuOverlay');
  const [catalog, state, body, ...rest] = fn.body.statements;
  check(!rest.length && ts.isReturnStatement(body), 'overlay body');
  const markup = popupMarkup('MenuOverlay', {renderSlot:node=>'<ForwardSlot request={'+raw(node)+'} />'}, {componentSpread:new Set(['Toast'])});
  const html = markup.render(body.expression);
  return [
    '<script module>','export {menuEntries} from "./menu-entries.js";','</script>',
    '<script>', 'import Menu from "../primitives/Menu.svelte";','import Toast from "../primitives/Toast.svelte";',
    'import ForwardSlot from "../ForwardSlot.svelte";','import {menuEntries} from "./menu-entries.js";',
    'import {isContextMenuTrigger} from "../ported/'+base+'external-trigger.ts";',
    ...(markup.helpers.has('primaryClick') ? ['import {primaryClick} from "../primitives/control-dom.js";'] : []),
    'let '+raw(fn.parameters[0].name)+' = $props();',reactiveDeclaration(catalog),reactiveDeclaration(state),
    '</script>', html, '',
  ].join('\n');
}

function menuButton(tree) {
  const fn = namedFunction(tree,'ContextMenuButton');
  const [own, id, expanded, available, hidden, attributes, row, small, ...rest] = fn.body.statements;
  check(!rest.length && own.declarationList.declarations[0].initializer.expression.text === 'useId' &&
    ts.isIfStatement(hidden) && ts.isPrefixUnaryExpression(hidden.expression) && hidden.expression.operator === ts.SyntaxKind.ExclamationToken && hidden.thenStatement.expression.kind===ts.SyntaxKind.NullKeyword &&
    ts.isIfStatement(row) && ts.isReturnStatement(small), 'button branches');
  const tooltip = unwrap(small.expression);
  const child = tooltip.children.find(ts.isJsxSelfClosingElement);
  check(tooltip.openingElement.tagName.text==='Tooltip' && child?.tagName.text==='Button', 'tooltip anchor');
  check(child.attributes.properties.some(a=>ts.isJsxSpreadAttribute(a)&&raw(a.expression)==='attributes'), 'button attributes');
  const {render,helpers} = popupMarkup('ContextMenuButton', {}, {componentSpread:new Set(['Button'])});
  const rowBody = row.thenStatement.statements[0].expression, rowHtml = render(rowBody);
  const smallBody = render(small.expression).replace('<Button {...attributes}', '<Button {attach} {...attributes}');
  check(smallBody.includes('use:attach') && smallBody.includes('<Button {attach}'), 'tooltip attachment');
  // Tooltip passes an attachment and composed event handlers to this component anchor.
  const smallButton = smallBody.replace('{...attributes}', '{...nativeControlProps(attributes)}');
  const composed = smallButton.replace('use:attach {...anchorEvents({})}', '{...anchorEvents(nativeControlProps(attributes))}');
  check(!composed.includes('use:attach'), 'composed anchor events');
  return [
    '<script>', 'import Button from "../primitives/Button.svelte";','import Tooltip from "../primitives/Tooltip.svelte";',
    helpers.has('primaryClick') ? 'import {nativeControlProps,primaryClick} from "../primitives/control-dom.js";' : 'import {nativeControlProps} from "../primitives/control-dom.js";',
    'import IconEllipsisOutlineRegular from "../ported/packages/client/ui-primitives/src/client/icons/components/IconEllipsisOutlineRegular.svelte";',
    'import css from "../ported/'+base+'Button.module.css";',
    'let '+raw(fn.parameters[0].name)+' = $props();',
    'const '+raw(own.declarationList.declarations[0].name)+' = $props.id();',
    ...[id, expanded, available, attributes].map(reactiveDeclaration), '</script>',
    '{#if '+raw(hidden.expression.operand)+'}{#if '+raw(row.expression)+'}'+rowHtml+'{:else}'+composed+'{/if}{/if}', '',
  ].join('\n');
}

export function contextMenuViews(sources) {
  const [plugin, button, view] = contextMenuSources.map(path => sources.get(path));
  const overlay = popupTree('View.tsx',view);
  return new Map([
    [out+'index.js', menuPlugin(plugin)],
    [out+'ContextMenuButton.svelte', menuButton(popupTree('Button.tsx',button))],
    [out+'MenuOverlay.svelte', menuOverlay(overlay)],
    [out+'menu-entries.js', raw(namedFunction(overlay,'menuEntries'))+'\n'],
  ]);
}
