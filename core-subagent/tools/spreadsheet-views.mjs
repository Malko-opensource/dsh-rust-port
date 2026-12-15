import ts from 'typescript';
import {namedFunction, popupTree, raw} from './popup-hooks.mjs';
import {popupMarkup} from './popup-markup.mjs';

const base = 'packages/client/ui-sidebar-documentpreview/src/client/';
const sheet = base + 'excel/';
const out = 'app/src/documents/';
export const spreadsheetViewSources = [sheet + 'excel.tsx', sheet + 'LazyExcelBody.tsx'];

function check(condition, detail) {
  if (!condition) throw Error('Unsupported spreadsheet preview ' + detail);
}
const variable = (stmt, name) => stmt?.declarationList?.declarations.find(decl => raw(decl.name) === name);

function convertBody(tree) {
  const fn = namedFunction(tree, 'ExcelBody');
  const lines = [
    'import {untrack} from "svelte";',
    'import {popupRef} from "../primitives/popup-dom.svelte.js";',
    'import Workbook from "./Workbook.svelte";',
    'import {parseExcel} from "./excel/parse.js";',
    'import Button from "../primitives/Button.svelte";',
    'import Tooltip from "../primitives/Tooltip.svelte";',
    'import IconWarningTriangleOutlineRegular from "../ported/packages/client/ui-primitives/src/client/icons/components/IconWarningTriangleOutlineRegular.svelte";',
    'import css from "../ported/' + sheet + 'ExcelBody.module.css";',
    'import fortuneCss from "./Workbook.css?raw";',
  ];
  const styles = tree.statements.find(st => variable(st, 'scopedStyles'));
  check(styles, 'scoped styles');
  lines.push(raw(styles), 'let ' + raw(fn.parameters[0].name) + ' = $props();');
  const {render, helpers} = popupMarkup('ExcelBody', {}, {
    nativeTags: new Set(['div', 'section', 'span', 'button', 'p']),
    snippets: new Set(['loading']),
    expression(node) {
      if (ts.isJsxElement(node) && raw(node.openingElement.tagName) === 'style') {
        check(node.children.length === 1 && raw(node.children[0].expression) === 'scopedStyles', 'style content');
        return '<svelte:element this={"style"}>{scopedStyles}</svelte:element>';
      }
    },
  });
  const guards = [];
  let markup;
  for (const stmt of fn.body.statements) {
    if (ts.isIfStatement(stmt)) {
      check(!stmt.elseStatement && ts.isReturnStatement(stmt.thenStatement), 'return guard');
      guards.push('{#if ' + raw(stmt.expression) + '}' + render(stmt.thenStatement.expression) + '{:else}');
    } else if (ts.isExpressionStatement(stmt)) {
      const call = stmt.expression;
      check(ts.isCallExpression(call) && raw(call.expression) === 'useEffect', 'hook');
      const [callback, deps] = call.arguments;
      check(ts.isArrowFunction(callback) && ts.isArrayLiteralExpression(deps) && deps.elements.every(ts.isIdentifier), 'hook dependencies');
      // Keep callbacks for a retiring request bound to that request's inputs.
      const names = deps.elements.map(raw).join(', ');
      lines.push('$effect(() => ((' + names + ') => untrack(' + raw(callback) + '))(' + names + '));');
    } else if (ts.isVariableStatement(stmt)) {
      const [decl] = stmt.declarationList.declarations;
      const name = raw(decl.name), init = decl.initializer;
      if (ts.isCallExpression(init) && raw(init.expression) === 'useState') {
        check(ts.isArrayBindingPattern(decl.name) && decl.name.elements.length === 2, 'state');
        const [value, setter] = decl.name.elements.map(raw);
        lines.push('let ' + value + ' = $state.raw(' + init.arguments.map(raw).join(', ') + ');',
          'function ' + setter + '(next) { ' + value + " = typeof next === 'function' ? next(" + value + ') : next; }');
      } else if (ts.isCallExpression(init) && raw(init.expression) === 'useRef') {
        lines.push('const ' + name + ' = popupRef(' + raw(init.arguments[0]) + ');');
      } else if (guards.length) {
        guards.push('{@const ' + name + ' = ' + raw(init) + '}');
      } else {
        lines.push('let ' + name + ' = $derived(' + raw(init) + ');');
      }
    } else {
      check(ts.isReturnStatement(stmt), 'body statement');
      markup = render(stmt.expression);
    }
  }
  if (helpers.has('primaryClick')) lines.splice(2, 0, 'import {primaryClick} from "../primitives/control-dom.js";');
  return '<script>\n' + lines.join('\n') + '\n</script>\n\n' +
    guards.join('\n') + '\n' + markup + '\n' + '{/if}'.repeat(guards.filter(g => g.startsWith('{#if')).length) + '\n';
}

function convertLazy(tree) {
  const fn = namedFunction(tree, 'LazyExcelBody');
  const [format, loading, result] = fn.body.statements;
  check(variable(format, 'format') && variable(loading, 'loading') && ts.isReturnStatement(result), 'lazy inputs');
  const boundary = result.expression;
  const {render, helpers} = popupMarkup('LazyExcelBody', {}, {componentSpread: new Set(['LoadedExcelBody'])});
  const lazy = tree.statements.flatMap(st => st.declarationList?.declarations ?? []).find(d => d.name.text === 'LoadedExcelBody');
  check(lazy && raw(lazy.initializer).includes("import('./excel.tsx')") && raw(lazy.initializer).includes('.ExcelBody'), 'lazy import');
  check(ts.isJsxElement(boundary) && raw(boundary.openingElement.tagName) === 'Suspense' &&
    raw(boundary.openingElement.attributes.properties[0].initializer.expression) === 'loading', 'lazy fallback');
  const [body] = boundary.children.filter(ts.isJsxSelfClosingElement);
  check(body && raw(body.tagName) === 'LoadedExcelBody', 'lazy body');
  const loadingHtml = render(variable(loading, 'loading').initializer), bodyHtml = render(body);
  const clickImport = helpers.has('primaryClick') ? 'import {primaryClick} from "../primitives/control-dom.js";\n' : '';
  return `<script module>
let loaded, pending;
function loadBody() {
  return pending ??= import('./ExcelBody.svelte').then(module => loaded = module.default);
}
</script>
<script>
import {excelFormat} from "../ported/${sheet}format.ts";
import {hostFileOf} from "../client-modules/${base}rpc.js";
import LoadingIndicator from "./LoadingIndicator.svelte";
${clickImport}let ${raw(fn.parameters[0].name)} = $props();
let format = $derived(${raw(variable(format, 'format').initializer)});
const cached = loaded;
const request = cached ? undefined : loadBody();
</script>

{#snippet loading()}${loadingHtml}{/snippet}
{#if cached}
  {@const LoadedExcelBody = cached}
  ${bodyHtml}
{:else}
  {#await request}
    {@render loading()}
  {:then LoadedExcelBody}
    ${bodyHtml}
  {/await}
{/if}
`;
}

export function spreadsheetViews(sources) {
  const [body, lazy] = spreadsheetViewSources.map(path => popupTree(path, sources.get(path)));
  return new Map([[out + 'ExcelBody.svelte', convertBody(body)], [out + 'LazyExcelBody.svelte', convertLazy(lazy)]]);
}
