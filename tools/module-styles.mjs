// Global CSS imports compile to the owning package's metadata in source order.
// A relative URL needs the upstream asset resolver and is outside this rule.
import ts from 'typescript';
import { posix } from 'node:path';
import { transform } from 'lightningcss';
import { styleDependencies } from './style-modules.mjs';

export function moduleStyles(tree, owner, packageRoot, styleFiles) {
  const styles = new Map();
  for (const stmt of tree.statements) {
    if (!ts.isImportDeclaration(stmt) || stmt.importClause?.isTypeOnly) continue;
    const spec = stmt.moduleSpecifier.text;
    if (!spec.endsWith('.css')) continue;
    if (stmt.importClause || !spec.startsWith('.') || spec.endsWith('.module.css')) throw Error('Expected side-effect global CSS: ' + spec);
    const path = posix.join(posix.dirname(tree.fileName),spec);
    const source = styleFiles.get(path);
    const deps = source && styleDependencies(path,source.toString(),styleFiles);
    if (!path.startsWith(packageRoot + '/') || !deps || deps.length || /image-set\s*\(/i.test(source.toString())) throw Error('Unresolved module style resource: ' + path);
    const css = transform({filename:path,code:source,minify:true}).code.toString();
    styles.set(posix.relative(packageRoot,path),css);
  }
  if (!styles.size) throw Error('Missing global module styles: ' + tree.fileName);
  const literal = JSON.stringify;
  const rows = [...styles].map(([key,css]) => '  ' + literal(key) + ': { text: () => ' + literal(css) + ' }');
  return 'const stylesheets = {\n' + rows.join(',\n') + '\n};\n' +
    'export const themeStyles = { id: ' + literal(owner) + ', ownerId: ' + literal(owner) +
    ', edges: [], isolation: {script:false,style:false}, meta: () => ({stylesheets}) };\n';
}
