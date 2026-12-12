import ts from 'typescript';
import path from 'node:path/posix';
import {timedFeedbackButton} from '../../../tools/tsx-projections-timed-buttons.mjs';
import {dataView} from '../../../tools/tsx-projections-guarded-views.mjs';
import {browserDeclarations} from '../../../tools/browser-declarations.mjs';
import {popupMarkup} from '../../../tools/popup-markup.mjs';
import {namedFunction, popupTree, raw} from '../../../tools/popup-hooks.mjs';

const directory = 'packages/client/ui-trajectory/src/client/';
export const trajectoryCellSource = directory + 'TrajectoryCell.tsx';
export const trajectoryRecordSource = directory + 'trajectory-record.ts';
export const trajectoryUsageViewSource = directory + 'TrajectoryView.tsx';
export const trajectoryTableSource = directory + 'TrajectoryTable.tsx';
const owner = 'app/src/trajectory-cell/';
const records = 'app/src/client-modules/' + directory;
const linkedRecord = '../client-modules/' + directory + 'trajectory-record.js';
const css = name => '../ported/' + directory + name + '.module.css';

function check(ok, detail) {
  if (!ok) throw Error('Unsupported trajectory cell ' + detail);
}

// Both the standalone cell and the inspector section are pure render functions.
// Bind the original destructuring once and derive the local values from those props.
function renderBody(fn, markup) {
  const statements = [...fn.body.statements], last = statements.pop();
  check(fn.parameters.length === 1 && ts.isObjectBindingPattern(fn.parameters[0].name) &&
    ts.isReturnStatement(last) && last.expression, 'render function');
  const script = ['let ' + raw(fn.parameters[0].name) + ' = $props();'];
  for (const statement of statements) {
    check(ts.isVariableStatement(statement) && (statement.declarationList.flags & ts.NodeFlags.Const) &&
      statement.declarationList.declarations.length === 1, 'local statement');
    const [decl] = statement.declarationList.declarations;
    check(ts.isIdentifier(decl.name) && decl.initializer, 'local binding');
    script.push('const ' + raw(decl.name) + ' = $derived(' + raw(decl.initializer) + ');');
  }
  const rendered = markup.render(last.expression);
  check(!markup.imports.size, 'unresolved render component');
  return {script:script.join('\n'), rendered};
}

function namedBindings(clause) {
  check(clause && ts.isNamedExports(clause) && clause.elements.every(e => !e.propertyName), 'named exports');
  return clause.elements.map(e => e.name.text).join(', ');
}

export function trajectoryCellFiles(source) {
  const original = ts.createSourceFile(trajectoryCellSource, String(source), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const tree = popupTree(trajectoryCellSource, source);
  check(!original.parseDiagnostics.length, 'source syntax');
  const fn = namedFunction(tree, 'TrajectoryCell');
  const proto = namedFunction(original, 'TrajectoryCell');
  check(fn.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword), 'component export');
  const [fmt, style, exported, labels, tags, ...rest] = tree.statements;
  check(rest.length === 1 && rest[0] === fn, 'module initialization');
  check(ts.isImportDeclaration(fmt) && fmt.moduleSpecifier.text === './trajectory-record.ts' &&
    !fmt.importClause.name && ts.isNamedImports(fmt.importClause.namedBindings) &&
    fmt.importClause.namedBindings.elements.length === 1 && raw(fmt.importClause.namedBindings.elements[0]) === 'formatElapsedSeconds', 'duration import');
  check(ts.isImportDeclaration(style) && style.moduleSpecifier.text === './TrajectoryCell.module.css' &&
    raw(style.importClause) === 'css', 'stylesheet');
  check(ts.isExportDeclaration(exported) && !exported.moduleSpecifier &&
    namedBindings(exported.exportClause) === 'formatElapsedSeconds', 'duration export');
  const constants = [labels,tags].map((stmt,index) => {
    check(ts.isVariableStatement(stmt) && (stmt.declarationList.flags & ts.NodeFlags.Const) &&
      stmt.declarationList.declarations.length === 1 && !stmt.modifiers, 'module constant');
    const [decl] = stmt.declarationList.declarations;
    check(raw(decl.name) === ['KIND_LABEL_KEY','TAG_CLASS'][index] &&
      ts.isObjectLiteralExpression(decl.initializer) &&
      decl.initializer.properties.every(p => ts.isPropertyAssignment(p) && ts.isIdentifier(p.name) &&
        (index === 0 ? ts.isStringLiteral(p.initializer) :
          ts.isPropertyAccessExpression(p.initializer) && raw(p.initializer.expression) === 'css')), 'kind map');
    return raw(stmt);
  });
  const typeExports = original.statements.filter(s => ts.isExportDeclaration(s) && s.isTypeOnly);
  check(typeExports.length === 1 && typeExports[0].moduleSpecifier?.text === './trajectory-record.ts', 'public type owner');
  const exportedTypes = namedBindings(typeExports[0].exportClause);
  const signature = raw(proto.parameters[0].type);
  check(signature === 'TrajectoryCellProps & { t: TrajectoryTranslate }', 'public props');
  const markup = popupMarkup('TrajectoryCell', {}, {nativeTags:new Set(['div','span']),
    expression:n => ts.isIdentifier(n) && n.text === 'text' ? '{text}' : undefined});
  let {script, rendered} = renderBody(fn, markup);
  const spread = '{...nativeControlProps(rest ?? {})}';
  check(rendered.startsWith('<div ') && rendered.indexOf(spread) === rendered.lastIndexOf(spread) &&
    rendered.includes(spread + '>'), 'root prop spread');
  rendered = rendered.replace(spread, '{...cellAttributes(rest)} {@attach controlRef(rest.ref)}');
  const view = '<script module>\nimport css from "' + css('TrajectoryCell') + '";\n' +
    constants.join('\n') + '\n</script>\n<script>\n' +
    'import {formatElapsedSeconds} from "' + linkedRecord + '";\n' +
    'import {controlRef' + (markup.helpers.has('primaryClick') ? ',primaryClick' : '') + '} from "../primitives/control-dom.js";\nimport {cellAttributes} from "./attributes.js";\n' +
    script + '\n</script>\n' + rendered + '\n';
  const formatExport = 'export {formatElapsedSeconds} from "' + linkedRecord + '";\n';
  return new Map([
    [owner + 'TrajectoryCell.svelte',view],
    [owner + 'TrajectoryCell.svelte.d.ts','export {TrajectoryCell as default} from "./index.js";\n'],
    [owner + 'index.js',formatExport + 'export {default as TrajectoryCell} from "./TrajectoryCell.svelte";\n'],
    [owner + 'index.d.ts','import type {Component} from "svelte";\n' +
      'import type {TrajectoryCellProps} from "' + linkedRecord + '";\n' +
      'import type {TrajectoryTranslate} from "../client-modules/' + directory + 'locales.js";\n' +
      'export type {' + exportedTypes + '} from "' + linkedRecord + '";\n' + formatExport +
      'export declare const TrajectoryCell: Component<' + signature + '>;\n'],
  ]);
}

export function trajectoryRecordTypes(source) {
  const result = ts.transpileDeclaration(String(source), {fileName:trajectoryRecordSource, reportDiagnostics:true,
    compilerOptions:{module:ts.ModuleKind.ESNext, target:ts.ScriptTarget.ES2022}});
  check(!result.diagnostics?.length, 'record public declaration');
  const tree = ts.createSourceFile('trajectory-record.d.ts', result.outputText, ts.ScriptTarget.Latest, true);
  const imports = new Map([
    ['react','react'],
    ['./locales.ts','./locales.js'],
    ['@deepseek-ai/dsh-attachment',path.relative(records,'app/src/gateway/declarations/packages/attachment/attachment/src/index.js')],
    ['@deepseek-ai/dsh-client-ui-conversation/client',path.relative(records,'app/src/client-modules/packages/client/ui-conversation/src/client/contract/request-inspection.js')],
  ]);
  let text = result.outputText;
  for (const declaration of tree.statements.filter(ts.isImportDeclaration).reverse()) {
    const spec = declaration.moduleSpecifier;
    check(declaration.importClause?.isTypeOnly && imports.has(spec.text), 'record type owner ' + spec.text);
    text = text.slice(0,spec.getStart(tree)) + JSON.stringify(imports.get(spec.text)) + text.slice(spec.end);
    imports.delete(spec.text);
  }
  check(!imports.size, 'record imports');
  return new Map([[records + 'trajectory-record.d.ts',text]]);
}

export function trajectoryTokenRowsFiles(source) {
  const tree = popupTree(trajectoryTableSource, source);
  const fn = namedFunction(tree,'TokenRows');
  const markup = popupMarkup('TokenRows', {}, {nativeTags:new Set(['div','dt','dd'])});
  const {script, rendered} = renderBody(fn,markup);
  check(/selected\.cell\.kind === 'message' && \(\s*<TokenRows cell=\{selected\.cell\} t=\{t\}\s*\/>/.test(String(source)), 'token rows caller');
  const view = '<script>\nimport css from "' + css('TrajectoryTable') + '";\n' +
    (markup.helpers.has('primaryClick') ? 'import {primaryClick} from "../primitives/control-dom.js";\n' : '') + script + '\n</script>\n' + rendered + '\n';
  const recordFields = ['input','cacheRead','cacheWrite','output','reasoning'];
  const stylesheet = tree.statements.find(st => ts.isImportDeclaration(st) && st.moduleSpecifier.text === './TrajectoryTable.module.css');
  check(stylesheet?.importClause?.name?.text === 'css', 'request usage stylesheet');
  const cssModule = {name:'css',path:css('TrajectoryTable')};
  const rows = dataView(namedFunction(tree,'UsageRows'),{records:new Map([['usage',recordFields]]),
    translate:'t',calculations:[namedFunction(tree,'inputTotal')],css:cssModule});
  const panel = dataView(namedFunction(tree,'RequestUsagePanel'),{records:new Map([['usage',recordFields],['cumulative',recordFields]]),
    translate:'t',children:new Map([['UsageRows',['usage','t']]]),imports:{UsageRows:'./UsageRows.svelte'},css:cssModule});
  const table = namedFunction(tree,'TrajectoryTable');
  const callers=[];
  function scan(n) {
    if(ts.isJsxSelfClosingElement(n)&&raw(n.tagName)==='RequestUsagePanel') callers.push(n);
    ts.forEachChild(n,scan);
  }
  scan(table.body);
  check(callers.length === 1 && callers[0].attributes.properties.map(a => raw(a)).join(' ') ===
    'usage={selectedRequestUsage} cumulative={selectedRequestCumulativeUsage} t={t}', 'request usage caller');
  const primitives='@deepseek-ai/dsh-client-ui-primitives/client';
  const linked='../ported/packages/client/ui-primitives/src/client/';
  const icons=Object.fromEntries(['IconCheckOutlineRegular','IconCopyOutlineRegular'].map(name=>[name,{spec:primitives,target:linked+'icons/index.ts'}]));
  const button=timedFeedbackButton(tree,namedFunction(tree,'InspectorCopyButton'),{
    css:{spec:'./TrajectoryTable.module.css',target:cssModule.path},components:icons,
    writer:{name:'writeClipboard',argument:'text',spec:primitives,target:linked+'clipboard.ts'}});
  const program=namedFunction(tree,'ProgramOutput'),bindings=new Map(program.body.statements.filter(ts.isVariableStatement)
    .flatMap(st=>[...st.declarationList.declarations]).map(d=>[raw(d.name),d.initializer]));
  const actions=bindings.get('actions'), output=bindings.get('output'), choice=program.body.statements.at(-1).expression;
  check(output&&raw(output)==='record.cell.outputDetail'&&actions&&ts.isConditionalExpression(actions)&&
    raw(actions.condition)==='output === undefined'&&raw(actions.whenTrue)==='undefined','output actions');
  const branch=ts.isParenthesizedExpression(actions.whenFalse)?actions.whenFalse.expression:actions.whenFalse;
  const section=ts.isConditionalExpression(choice)&&choice.whenFalse;
  check(section&&raw(choice.condition)==='onOpen === undefined'&&ts.isJsxElement(section)&&
    raw(section.openingElement.tagName)==='OverviewSection'&&section.openingElement.attributes.properties.some(a=>raw(a)==='actions={actions}'),
    'overview actions owner');
  const content=branch.children?.filter(n=>!ts.isJsxText(n)||n.text.trim());
  check(ts.isJsxElement(branch)&&raw(branch.openingElement.tagName)==='span'&&content?.length===1&&
    ts.isJsxSelfClosingElement(content[0])&&raw(content[0].tagName)==='InspectorCopyButton'&&
    content[0].attributes.properties.map(raw).join(' ')==="text={output} label={t('code.copyOutput')} t={t}",'output copy arguments');
  const outputMarkup=popupMarkup('ProgramOutputActions',{}, {nativeTags:new Set(['span'])});
  const actionView='<script>\nimport css from '+JSON.stringify(cssModule.path)+';\n'+
    'import InspectorCopyButton from "./InspectorCopyButton.svelte";\nlet {record,t} = $props();\nconst output = $derived('+raw(output)+');\n</script>\n'+
    '{#if '+raw(actions.condition)+'}{:else}'+outputMarkup.render(branch)+'{/if}\n';
  return new Map([[owner+'TokenRows.svelte',view],[owner+'UsageRows.svelte',rows],[owner+'RequestUsagePanel.svelte',panel],
    [owner+'InspectorCopyButton.svelte',button],[owner+'ProgramOutputActions.svelte',actionView]]);
}

export function trajectoryRequestNumbersFiles(source) {
  const tree=popupTree(trajectoryUsageViewSource,source), fn=namedFunction(tree,'TrajectoryView');
  const memo=fn.body.statements.filter(ts.isVariableStatement).flatMap(s=>[...s.declarationList.declarations])
    .find(d=>raw(d.name)==='requestNumbers')?.initializer;
  const react=tree.statements.find(s=>ts.isImportDeclaration(s)&&s.moduleSpecifier.text==='react');
  check(react?.importClause?.namedBindings?.elements?.some(b=>!b.propertyName&&b.name.text==='useMemo'),'memo owner');
  check(memo&&ts.isCallExpression(memo)&&raw(memo.expression)==='useMemo'&&memo.arguments.length===2,'request numbers calculation');
  const [calculate,deps]=memo.arguments;
  check(ts.isArrowFunction(calculate)&&!calculate.parameters.length&&ts.isBlock(calculate.body)&&ts.isArrayLiteralExpression(deps)&&
    deps.elements.map(raw).join(',')==='completeInspection.eventNodes,completeInspection.requests,t','request numbers inputs');
  const code = ['requestUsage','addUsage'].map(name=>raw(namedFunction(tree,name))).join('\n')+
    '\nfunction trajectoryRequestNumbers(completeInspection,t) '+raw(calculate.body);
  const owned = ts.createSourceFile('numbers.ts',code,ts.ScriptTarget.Latest,true);
  const js=browserDeclarations(owned,{declarations:['requestUsage','addUsage','trajectoryRequestNumbers'],exports:['requestUsage','trajectoryRequestNumbers']});
  return new Map([[owner+'request-numbers.js',js]]);
}
