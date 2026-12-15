import ts from 'typescript';
import {linkClientSource} from './client-modules.mjs';

const status = 'packages/client/web/src/loader-status.ts';
const fiber = 'vendor/cordis/src/fiber.ts';

// Preserve the enum type carried by the browser's state mirror without shipping the
// native package entry point. Both declarations come from the same pinned revision.
export function bootStateTypes(sources, output) {
  const tree = ts.createSourceFile(fiber, output.get('upstream/adapters/'+fiber).toString(), ts.ScriptTarget.Latest, true);
  const declaration = tree.statements.find(node => ts.isEnumDeclaration(node) && node.name.text === 'FiberState');
  if (!declaration?.modifiers?.some(mod => mod.kind === ts.SyntaxKind.ConstKeyword) ||
      !declaration.modifiers.some(mod => mod.kind === ts.SyntaxKind.ExportKeyword) ||
      !declaration.members.every(member => ts.isIdentifier(member.name) && member.initializer === undefined))
    throw Error('Unsupported Cordis fiber state enum');
  const raw = sources.get(status).toString();
  const mirror = ts.createSourceFile(status,raw,ts.ScriptTarget.Latest,true);
  const imports = mirror.statements.filter(ts.isImportDeclaration);
  const bindings = imports[0]?.importClause?.namedBindings;
  if (imports.length !== 1 || !imports[0].importClause?.isTypeOnly ||
      imports[0].moduleSpecifier.text !== '@deepseek-ai/cordis' || !bindings || !ts.isNamedImports(bindings) ||
      bindings.elements.length !== 1 || bindings.elements[0].getText(mirror) !== 'FiberState')
    throw Error('Unsupported browser state mirror dependency');
  output.set('app/src/ported/vendor/cordis/src/fiber-state.d.ts',
    'export declare const enum FiberState {\n' + declaration.members.map(member=>'  '+member.name.text+',').join('\n') + '\n}\n');
  output.set('app/src/ported/'+status,linkClientSource(status,raw,{'@deepseek-ai/cordis':'../../../../vendor/cordis/src/fiber-state.js'}));
}
