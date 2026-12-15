import ts from 'typescript';
import { renderReturn } from './browser-views.mjs';
import { clientValueSource } from './client-values.mjs';

const prefix = 'packages/client/ui-sidebar-right/src/client/';
const dir = prefix + 'tabs/guide/';

export function guideCards(sources) {
  function source(path) {
    const bytes = sources.get(path);
    if (!bytes) throw Error('Missing guide input: '+path);
    const tree = ts.createSourceFile(path,bytes.toString(),ts.ScriptTarget.Latest,true);
    if (tree.parseDiagnostics.length) throw Error('Invalid guide source: '+path);
    return tree;
  }
  function named(tree, name) {
    const matches = [];
    function visit(node) {
      if ((ts.isVariableDeclaration(node) || ts.isFunctionDeclaration(node)) && node.name?.text === name) matches.push(node);
      else ts.forEachChild(node,visit);
    }
    visit(tree);
    if (matches.length !== 1) throw Error('Missing or ambiguous guide declaration: '+name);
    return matches[0];
  }
  const title = source(dir+'GuideTitle.tsx'), body = source(dir+'GuideBody.tsx');
  const allowed = new Set(['CompassGlyph','CubeGlyph','GuideTitle']);
  for (const stmt of title.statements) {
    if (ts.isImportDeclaration(stmt) && (stmt.importClause?.isTypeOnly || stmt.moduleSpecifier.text === './GuideBody.module.css')) continue;
    if (!ts.isFunctionDeclaration(stmt) || !allowed.delete(stmt.name?.text) || !stmt.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)) throw Error('Unsupported guide title module member');
  }
  if (allowed.size) throw Error('Incomplete guide glyph exports');
  const css = "import css from './ported/"+dir+"GuideBody.module.css';";
  const output = {};
  const component = (lines, markup) => '<script>\n  '+lines.join('\n  ')+'\n</script>\n'+markup+'\n';
  for (const name of ['CompassGlyph','CubeGlyph']) {
    const fn = named(title,name), pattern = fn.parameters[0]?.name;
    if (!pattern || !ts.isObjectBindingPattern(pattern) || pattern.elements.length!==2 ||
        pattern.elements[0].name.text!=='size' || !pattern.elements[0].initializer || !ts.isNumericLiteral(pattern.elements[0].initializer) ||
        pattern.elements[1].getText(title)!=='className' || fn.body?.statements.length!==1) throw Error('Unsupported guide glyph bindings');
    output[name+'.svelte'] = component(['let '+pattern.getText(title)+' = $props();'],renderReturn(title,name));
  }
  const titleFn = named(title,'GuideTitle');
  const useInfo = titleFn.body.statements[0].declarationList?.declarations[0];
  if (!useInfo || useInfo.name.getText(title).replace(/\s/g,'')!=='{tab}' ||
      useInfo.initializer?.getText(title)!=='useTabInfo()' || titleFn.body.statements.length!==2) throw Error('Unsupported guide title state');
  output['GuideTitle.svelte'] = component([css,"import CompassGlyph from './CompassGlyph.svelte';",
    'let {useTabInfo} = $props();','const {tab} = $derived(useTabInfo());'],renderReturn(title,'GuideTitle',['CompassGlyph']));
  output['GuideFrame.svelte'] = component([css,"import CompassGlyph from './CompassGlyph.svelte';",'let {children} = $props();'],
    renderReturn(body,'ShippedGuide',['CompassGlyph'],['children']));
  const box = named(body,'EntryBox'), derived = ['Icon','description'].map(name => {
    const variable = named(box,name);
    return 'const '+name+' = $derived('+variable.initializer.getText(body)+');';
  });
  output['GuideEntryBox.svelte'] = component([css,"import CubeGlyph from './CubeGlyph.svelte';",
    "import ShortcutKeys from './primitives/ShortcutKeys.svelte';",'let {entry,described,onPick,shortcut} = $props();',...derived],
    renderReturn(body,'EntryBox',['Icon','ShortcutKeys']));
  const guide = named(body,'GuideBody'), open = named(guide,'open');
  const visible = named(guide,'visibleEntries'), described = named(guide,'described'), threshold = named(body,'MAX_DESCRIBED_ENTRIES');
  output['guide-cards.js'] = clientValueSource([
    "import {FIXED_GUIDE_KIND,guideEntryId} from './client-modules/"+dir+"guide-pins.js';",
    'const MAX_DESCRIBED_ENTRIES='+threshold.initializer.getText(body)+';',
    'export function visibleGuideEntries(entries,unpinned){return '+visible.initializer.getText(body)+';}',
    'export function describeGuideEntries(visibleEntries){return '+described.initializer.getText(body)+';}',
    'export function openGuideEntry(tab,kind) '+open.initializer.body.getText(body)
  ].join('\n'));
  return output;
}
