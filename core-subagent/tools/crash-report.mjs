import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const crashReportPath = 'apps/desktop/src/crash-report.ts';
export const crashReportTarget = 'runtime/src/desktop_recovery/crash_contract.rs';

// Compile the report's ordered arrays, optional sections and header templates.
// Only the two replaced runtime components have different labels on Desktop.
export function crashReportContract(sources) {
  const source = ts.createSourceFile(crashReportPath, sources.get(crashReportPath).toString(), ts.ScriptTarget.Latest, true);
  function enumFor(tsName, rustName) {
    const declaration = source.statements.find(node => ts.isTypeAliasDeclaration(node) && node.name.text === tsName);
    if (!declaration || !ts.isUnionTypeNode(declaration.type)) throw Error('Expected crash report enum ' + tsName);
    const words = declaration.type.types.map(type => {
      if (!ts.isLiteralTypeNode(type) || !ts.isStringLiteral(type.literal) || !/^[a-z]+(?:-[a-z]+)*$/.test(type.literal.text))
        throw Error('Unknown crash report enum case');
      const text = type.literal.text;
      return {text, name:text.split('-').map(part => part[0].toUpperCase()+part.slice(1)).join('')};
    });
    return [
      '#[derive(Clone, Copy, Debug, serde::Deserialize)]',
      '#[serde(rename_all = "kebab-case")]',
      'pub enum ' + rustName + ' { ' + words.map(w=>w.name).join(', ') + ' }',
      'impl ' + rustName + ' {',
      "    pub fn name(self) -> &'static str {",
      '        match self { ' + words.map(w=>'Self::'+w.name+' => '+rustString(w.text)).join(', ') + ' }',
      '    }', '}',
    ];
  }
  const render = source.statements.find(node => node.name?.text === 'renderCrashReport');
  const variables = new Map(render.body.statements.filter(ts.isVariableStatement)
    .flatMap(s => s.declarationList.declarations.map(d => [d.name.text, d.initializer])));
  function joinArray(node, separator) {
    if (!ts.isCallExpression(node) || !ts.isPropertyAccessExpression(node.expression)
      || node.expression.name.text !== 'join' || !ts.isStringLiteral(node.arguments[0])
      || node.arguments[0].text !== separator) throw Error('Unsupported crash report join');
    return node.expression.expression;
  }
  function array(node) {
    if (!ts.isArrayLiteralExpression(node)) throw Error('Expected crash report section array');
    return node.elements;
  }
  const fields = new Map(Object.entries({
    'input.time.toISOString()':'iso', 'input.source':'input.source.name()', 'input.phase':'input.phase.name()',
    'input.app.name':'input.app.name', 'input.app.version':'input.app.version',
    'input.app.platform':'input.app.platform', 'input.app.arch':'input.app.arch',
    'input.app.electron':'input.app.shell', 'input.app.node':'input.app.runtime', 'input.app.locale':'input.app.locale',
    'String(process.pid)':'input.app.pid',
  }));
  function header(node) {
    if (!ts.isTemplateExpression(node)) throw Error('Unsupported crash header');
    const parts = node.templateSpans;
    let format = node.head.text;
    if (format === 'electron: ' && parts[0].expression.getText() === 'input.app.electron') format = 'shell: ';
    if (format === 'node: ' && parts[0].expression.getText() === 'input.app.node') format = 'runtime: ';
    const literal = s => s.replaceAll('{','{{').replaceAll('}','}}');
    format = literal(format) + parts.map(s => '{}' + literal(s.literal.text)).join('');
    const values = parts.map(s => {
      const value = fields.get(s.expression.getText());
      if (!value) throw Error('Unknown crash report field ' + s.expression.getText());
      return value;
    });
    return 'format!(' + [rustString(format), ...values].join(', ') + ')';
  }
  const tail = variables.get('consoleSection');
  if (!ts.isConditionalExpression(tail) || tail.condition.getText() !== 'input.rendererConsole.length === 0'
    || !ts.isStringLiteral(tail.whenTrue) || joinArray(tail.whenFalse,'\n').getText() !== 'input.rendererConsole')
    throw Error('Unsupported crash report console section');
  const bounded = source.statements.find(node => node.name?.text === 'boundedErrorSection');
  const inspected = bounded.body.statements.find(ts.isVariableStatement).declarationList.declarations[0].initializer;
  if (!ts.isCallExpression(inspected) || inspected.expression.getText() !== 'inspect'
    || !ts.isObjectLiteralExpression(inspected.arguments[1])) throw Error('Unknown crash error inspection');
  const depth = inspected.arguments[1].properties.find(node => node.name?.text === 'depth')?.initializer;
  if (!depth || !ts.isNumericLiteral(depth)) throw Error('Unsupported crash error inspection depth');
  const lines = ['// Generated from crash-report.ts. Native component names identify this build.',
    'use super::CrashReport;', 'pub(super) const INSPECT_DEPTH: usize = '+depth.text+';', ...enumFor('CrashReportSource','CrashSource'), ...enumFor('CrashReportPhase','CrashPhase'), 'pub(super) fn render(input: &CrashReport, iso: &str, error: &str) -> String {',
    '    let header = [' + array(variables.get('header')).map(header).join(',\n        ') + '].join("\\n");',
    '    let console = if input.renderer_console.is_empty() { ' + rustString(tail.whenTrue.text)
      + '.to_owned() } else { input.renderer_console.join("\\n") };', '    let mut lines: Vec<&str> = Vec::new();'];
  function push(node, indent) {
    if (ts.isStringLiteral(node)) {lines.push(indent + 'lines.push(' + rustString(node.text) + ');'); return;}
    if (ts.isSpreadElement(node) && ts.isParenthesizedExpression(node.expression)) {
      const expr = node.expression.expression;
      if (!ts.isConditionalExpression(expr)) throw Error('Unknown crash report spread');
      const host = expr.condition.getText() === 'input.hostDiagnostic === undefined';
      if (!host && expr.condition.getText() !== 'input.operationHistoryPlanned === true') throw Error('Unknown crash report branch');
      if (array(host ? expr.whenTrue : expr.whenFalse).length) throw Error('Unexpected crash report default');
      lines.push(indent + (host ? 'if let Some(host) = input.host_diagnostic {' : 'if input.operation_history_planned {'));
      for (const item of array(host ? expr.whenFalse : expr.whenTrue)) push(item, indent+'    ');
      lines.push(indent + '}');
      return;
    }
    const value = new Map([['consoleSection','&console'], ['boundedErrorSection(input.error)','error'],
      ['input.hostDiagnostic','host']]).get(node.getText()) ??
      (ts.isCallExpression(node) && joinArray(node,'\n').getText() === 'header' ? '&header' : undefined);
    if (!value) throw Error('Unknown crash report section ' + node.getText());
    lines.push(indent + 'lines.push(' + value + ');');
  }
  const returned = render.body.statements.find(ts.isReturnStatement);
  for (const node of array(joinArray(returned.expression,'\n'))) push(node,'    ');
  lines.push('    lines.join("\\n")', '}', '');
  return lines.join('\n');
}
