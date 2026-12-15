import ts from 'typescript';
import { Command } from 'commander';
import { Schema } from 'yaml';
import { readFileSync } from 'node:fs';

function checkDependency(name, lock, packages) {
  const target = packages['node_modules/' + name];
  const installed = JSON.parse(readFileSync(new URL('../node_modules/' + name + '/package.json', import.meta.url),'utf8'));
  if (installed.version !== target?.version || !target?.integrity || !lock.includes('\n  ' + name + '@' + target.version + ':\n    resolution: {integrity: ' + target.integrity + '}')) {
    throw Error('expected pinned upstream ' + name + ' package');
  }
}
function literal(tree, name) {
  for (const stmt of tree.statements.filter(ts.isVariableStatement)) {
    const d = stmt.declarationList.declarations.find(x => x.name.getText(tree) === name);
    if (d?.initializer && ts.isStringLiteralLike(d.initializer)) return d.initializer.text;
  }
  throw Error('expected string declaration ' + name);
}

// Compile the optional-string guard and the literal patch returned by the launcher's opt-out.
function telemetryPatch(tree) {
  const fn = tree.statements.find(s => ts.isFunctionDeclaration(s) && s.name?.text === 'resolveTelemetryPatch');
  const [flag, row] = fn?.parameters.map(p => p.name.getText(tree)) ?? [];
  const [guard, result] = fn?.body?.statements ?? [];
  if (fn?.body?.statements.length !== 2 || !ts.isIfStatement(guard) ||
      !ts.isReturnStatement(guard.thenStatement) || guard.thenStatement.expression?.getText(tree) !== 'undefined' ||
      guard.elseStatement || !ts.isReturnStatement(result) || !ts.isObjectLiteralExpression(result.expression))
    throw Error('unsupported telemetry patch body');
  function predicate(node) {
    if (ts.isParenthesizedExpression(node)) return predicate(node.expression);
    if (ts.isPrefixUnaryExpression(node) && node.operator === ts.SyntaxKind.ExclamationToken && node.operand.getText(tree) === row)
      return '!has_row';
    if (ts.isBinaryExpression(node)) {
      if (node.operatorToken.kind === ts.SyntaxKind.BarBarToken)
        return predicate(node.left) + ' || ' + predicate(node.right);
      const left = ts.isParenthesizedExpression(node.left) ? node.left.expression : node.left;
      if (node.operatorToken.kind === ts.SyntaxKind.EqualsEqualsEqualsToken && ts.isStringLiteral(node.right) &&
          node.right.text === '' && ts.isBinaryExpression(left) && left.operatorToken.kind === ts.SyntaxKind.QuestionQuestionToken &&
          left.left.getText(tree) === flag && ts.isStringLiteral(left.right) && left.right.text === '')
        return 'disabled.is_none_or(std::ffi::OsStr::is_empty)';
    }
    throw Error('unsupported telemetry patch condition');
  }
  const fields = result.expression.properties.map(p => {
    if (!ts.isPropertyAssignment(p) || !ts.isIdentifier(p.name)) throw Error('unsupported telemetry patch field');
    const v = p.initializer;
    const value = v.getText(tree) === 'TELEMETRY_ROW_ID' ? 'Value::from(TELEMETRY_ROW_ID)' :
      v.kind === ts.SyntaxKind.TrueKeyword || v.kind === ts.SyntaxKind.FalseKeyword ? 'Value::Bool('+v.getText(tree)+')' : undefined;
    if (!value) throw Error('unsupported telemetry patch value');
    return '        ('+JSON.stringify(p.name.text)+'.into(), '+value+'),';
  });
  return [
    'pub(super) fn telemetry_patch(disabled: Option<&std::ffi::OsStr>, has_row: bool) -> Option<serde_json::Map<String, serde_json::Value>> {',
    '    use serde_json::{Map, Value};',
    '    if '+predicate(guard.expression)+' { return None; }',
    '    Some(Map::from_iter([',...fields,'    ]))','}',
  ].join('\n');
}

export function dumpContracts(sources, packages, lock) {
  for (const pkg of ['commander', 'yaml']) checkDependency(pkg, lock, packages);
  const parse = path => ts.createSourceFile(path, sources.get(path).toString(), ts.ScriptTarget.Latest, true);
  const args = parse('apps/cli/src/args.ts');
  const parseArgs = args.statements.find(n => ts.isFunctionDeclaration(n) && n.name?.text === 'parseDshArgs');
  const root = new Command();
  let plugin, rootHelp, pluginHelp;
  const vars = { program:root, version:'0', HELP_EXAMPLES:literal(args, 'HELP_EXAMPLES') };
  const methods = new Set(['name','version','usage','description','addHelpText','exitOverride','helpOption','helpCommand','allowUnknownOption','passThroughOptions','enablePositionalOptions','argument','option','requiredOption','command']);
  function chain(node) {
    if (ts.isIdentifier(node) && Object.hasOwn(vars,node.text)) return vars[node.text];
    if (!ts.isCallExpression(node) || !ts.isPropertyAccessExpression(node.expression)) throw Error('unsupported Commander expression ' + node.getText(args));
    const receiver = chain(node.expression.expression);
    const method = node.expression.name.text;
    if (method === 'action') return receiver; // Rust owns execution and side effects.
    if (!methods.has(method)) throw Error('unsupported Commander method ' + method);
    const values = node.arguments.flatMap((n,i) => {
      if (ts.isStringLiteralLike(n)) return [n.text];
      if (n.kind === ts.SyntaxKind.FalseKeyword) return [false];
      if (ts.isIdentifier(n) && typeof vars[n.text] === 'string') return [vars[n.text]];
      if (i === 2 && ['option','requiredOption'].includes(method) && ['collect','selectProfile'].includes(n.getText(args))) return [];
      throw Error('unsupported Commander argument ' + n.getText(args));
    });
    return receiver[method](...values);
  }
  function help(command) {
    let saved = '';
    command.configureOutput({writeOut:text => { saved += text; }, getOutHelpWidth:()=>80});
    command.outputHelp();
    return saved;
  }
  for (const stmt of parseArgs.body.statements) {
    if (ts.isExpressionStatement(stmt) && stmt.expression.getText(args).startsWith('program')) {
      chain(stmt.expression);
      rootHelp = help(root);
    } else if (ts.isIfStatement(stmt) && stmt.expression.getText(args) === "first === 'plugin'") {
      const [declaration,configure] = stmt.thenStatement.statements;
      plugin = vars.plugin = chain(declaration.declarationList.declarations[0].initializer);
      chain(configure.expression);
      pluginHelp = help(plugin);
    }
  }
  if (!rootHelp || !pluginHelp) throw Error('missing root or plugin help declaration');
  const boot = parse('apps/cli/src/profile-boot.ts'), profile = parse('packages/boot/app-boot/src/profile.ts');
  const context = parse('packages/boot/app-boot/src/profile-context.ts');
  const value = (name,text) => 'pub(super) const ' + name + ': &str = ' + JSON.stringify(text) + ';';
  const opts = root.options.filter(o=>o.long !== '--version');
  const schema = new Schema({schema:'core'});
  const tags = schema.tags.filter(t=>t.default && t.test);
  const license = readFileSync(new URL('../node_modules/yaml/LICENSE',import.meta.url),'utf8');
  return ['// Generated from the pinned launcher and YAML core schema.',
    ...license.trimEnd().split('\n').map(s=>s ? '// '+s : '//'),
    value('TELEMETRY_ROW_ID',literal(context,'TELEMETRY_ROW_ID')),telemetryPatch(context),
    value('ROOT_HELP',rootHelp), value('PLUGIN_HELP',pluginHelp),
    ...['PROFILE_ROOT_CONFIG','PROFILE_ROOT_FILENAME'].map(k=>value(k,literal(boot,k))),
    ...['PROFILE_PATCH_FILENAME','LINK_PROJECTION_DIR'].map(k=>value(k,literal(profile,k))),
    'pub(super) const ROOT_OPTIONS: &[(&str, &str, bool)] = &[',
    ...opts.map(o=>'    ('+JSON.stringify(o.long)+', '+JSON.stringify(o.flags)+', '+!!o.required+'),'),
    '];',
    'pub(super) static YAML_TYPED: std::sync::LazyLock<regex::RegexSet> = std::sync::LazyLock::new(|| regex::RegexSet::new([',
    ...tags.map(t=>'    r#"'+t.test.source.replaceAll('\\d','[0-9]')+'"#,'),
    ']).expect("YAML core scalar grammar"));',
    "pub(super) fn yaml_scalar_tag(text: &str) -> Option<&'static str> {",
    '    const TAGS: &[&str] = &['+tags.map(t=>JSON.stringify(t.tag.slice("tag:yaml.org,2002:".length))).join(', ')+'];',
    '    YAML_TYPED.matches(text).into_iter().next().map(|index| TAGS[index])',
    '}',
    ''].join('\n');
}
