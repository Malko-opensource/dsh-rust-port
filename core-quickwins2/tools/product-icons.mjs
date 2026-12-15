import ts from 'typescript';

export const iconPath = 'packages/client/ui-primitives/src/client/icons/index.tsx';
const iconDir = 'app/src/ported/packages/client/ui-primitives/src/client/icons/';

// The two source factories have explicit Svelte implementations. Require their
// reviewed revision; a changed factory can change every generated component.
export function productIcons(raw, blob) {
  if (blob !== 'fe99f0ba3942f558795da09174bdaa0ebff856fd') throw Error('review changed product icon factories');
  const file = ts.createSourceFile(iconPath, raw, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const output = new Map(), icons = [];
  const barrel = [
    "export type { IconProps } from './props.ts';",
    "export { ICON_MEDIUM_STROKE, ICON_REGULAR_STROKE, ICON_SYMBOLS, type IconSymbolId } from './artwork.ts';"
  ];
  for (const s of file.statements) {
    if (!ts.isVariableStatement(s) || !s.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword)) continue;
    for (const d of s.declarationList.declarations) {
      const id = d.name.text, init = d.initializer;
      if (id === 'SHIELD_OUTLINE_PATH' && ts.isStringLiteral(init)) {
        barrel.push('export const ' + id + ' = ' + JSON.stringify(init.text) + ';');
        continue;
      }
      if (!/^Icon\w+$/.test(id) || !ts.isCallExpression(init) ||
          !['productIcon','appsAddIcon'].includes(init.expression.text) || !init.arguments.every(ts.isStringLiteral)) {
        throw Error('unrecognized product icon ' + id);
      }
      const compact = init.expression.text === 'appsAddIcon';
      const glyph = compact ? 'apps-add-outline' : init.arguments[0].text;
      const weight = init.arguments.at(-1).text;
      const script = [
        '<script>', "  import { ICON_ARTWORK, iconSymbolId } from '../artwork.ts';",
        '  let { size, className' + (compact ? ', compact = false' : '') + ' } = $props();',
        '  const glyph = ' + (compact ? "$derived(compact ? 'apps-add-compact-outline' : 'apps-add-outline');" : JSON.stringify(glyph) + ';'),
        '  const artwork = $derived(ICON_ARTWORK[glyph]);',
        '  const height = $derived(size === undefined ? artwork.size : size);',
        '  const aspect = $derived(artwork.aspect ?? [1, 1]);',
        '  const id = $derived(iconSymbolId(glyph, ' + JSON.stringify(weight) + '));', '</script>',
        '<svg width={(height * aspect[0]) / aspect[1]} {height} class={className} data-icon={id} aria-hidden="true">',
        '  <use href={"#" + id}></use>', '</svg>', ''
      ].join('\n');
      const target = iconDir + 'components/' + id + '.svelte';
      output.set(target, script); icons.push({name: id,target,compact});
      barrel.push('export { default as ' + id + " } from './components/" + id + ".svelte';");
    }
  }
  const index = iconDir + 'index.ts';
  output.set(index, barrel.join('\n') + '\n');
  return { output, icons, index };
}
