import ts from 'typescript';
import { runInNewContext } from 'node:vm';
import { referenceBytes } from './reference-values.mjs';

export function evaluateDeclarations(adapted, modules, context) {
  for (const [path, names] of Object.entries(modules)) {
    const entry = adapted.find(row => row.path === path);
    const source = ts.createSourceFile(path, referenceBytes(entry).toString('utf8'), ts.ScriptTarget.Latest, true);
    const declarations = new Map();
    for (const node of source.statements) {
      const name = ts.isFunctionDeclaration(node) || ts.isClassDeclaration(node) ? node.name?.text :
        ts.isVariableStatement(node) ? node.declarationList.declarations[0]?.name.getText(source) : undefined;
      if (names.includes(name)) declarations.set(name, node.getText(source).replace(/^export\s+/, ''));
    }
    if (declarations.size !== names.length) throw Error('Missing reference declaration in ' + path);
    const js = ts.transpileModule([...declarations.values()].join('\n'), {compilerOptions: {target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None, moduleDetection: ts.ModuleDetectionKind.Legacy}}).outputText;
    runInNewContext(js, context);
  }
}
