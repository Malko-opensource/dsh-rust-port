import ts from 'typescript';
import {namedFunction, popupTree, raw} from '../../../tools/popup-hooks.mjs';

const base = 'packages/client/ui-trajectory/src/client/';
const output = 'app/src/transcript-feedback/';
export const resultViewSource = base + 'TrajectoryTable.tsx';
export const resultOwnerSource = base + 'index.ts';

function exactlyOne(nodes, description) {
  if (nodes.length !== 1) throw Error('Unsupported trajectory result ' + description);
  return nodes[0];
}
function matches(root, predicate) {
  const nodes = [];
  function visit(n) {
    if (predicate(n)) nodes.push(n);
    ts.forEachChild(n,visit);
  }
  visit(root);
  return nodes;
}
function local(fn,name) {
  return exactlyOne(fn.body.statements.filter(ts.isVariableStatement)
    .flatMap(s => [...s.declarationList.declarations]).filter(d => raw(d.name) === name),'binding ' + name).initializer;
}
export function trajectoryResultOwnerFiles(source) {
  const tree = popupTree(resultOwnerSource,source);
  const apply = namedFunction(tree,'apply');
  const dependencies = local({body:tree}, 'inject');
  if (!ts.isArrayLiteralExpression(dependencies) || !['remote','remote.toolResults'].every(key =>
    dependencies.elements.some(item => ts.isStringLiteral(item) && item.text === key))) throw Error('Unexpected result owner dependencies');
  const property = exactlyOne(matches(apply,n => ts.isPropertyAssignment(n) && raw(n.name) === 'watchToolResult'),'owner injection');
  const factory = property.initializer;
  if (!ts.isCallExpression(factory) || raw(factory.expression) !== 'createToolResultWatcher' ||
    factory.arguments.length !== 3 || raw(factory.arguments[0]) !== 'ctx.remote' || raw(factory.arguments[1]) !== 'sessionId')
    throw Error('Unknown result watcher factory');
  const code = 'import {createToolResultWatcher} from "../client-modules/' + base + 'watch-tool-result.js";\n' +
    'export function createSessionResultWatcher(ctx, sessionId) {\n  return ' + raw(factory) + ';\n}\n';
  return new Map([[output + 'trajectory-result-owner.js',code]]);
}

export function trajectoryResultViewFiles(source) {
  const tree = popupTree(resultViewSource,source);
  const table = namedFunction(tree,'TrajectoryTable');
  const effect = exactlyOne(table.body.statements.filter(s => ts.isExpressionStatement(s) &&
    ts.isCallExpression(s.expression) && raw(s.expression.expression) === 'useEffect' &&
    raw(s.expression.arguments[1] ?? s).replace(/\s/g,'') === '[resultSeq,watchToolResult]'),'effect');
  const state = namedFunction(tree,'stateOf');
  const tabs = namedFunction(tree,'detailTabs');
  const outputTab = exactlyOne(matches(tabs,n => ts.isConditionalExpression(n) &&
    matches(n.whenTrue,x => ts.isPropertyAssignment(x) && raw(x.name) === 'id' &&
      ts.isStringLiteral(x.initializer) && x.initializer.text === 'output').length > 0),'output tab');
  const code = 'import {codeProgram} from "../client-modules/' + base + 'code-program.js";\n' +
    'export ' + raw(state) + '\n' +
    'export function hasResultTab(record) {\n  return (record.cell.kind === "tool" || record.cell.kind === "subtool") && Boolean(' +
    raw(outputTab.condition) + ');\n}\n' +
    'export function selectedResultSeq(activeTab, selected) { return ' + raw(local(table,'resultSeq')) + '; }\n' +
    'export function selectedResultValue(liveResult, resultSeq, watchToolResult) { return ' + raw(local(table,'resultValue')) + '; }\n' +
    'export function observeSelectedResult(resultSeq, watchToolResult, setLiveResult) ' +
    raw(effect.expression.arguments[0].body) + '\n';
  return new Map([[output + 'trajectory-result-controls.js',code]]);
}
