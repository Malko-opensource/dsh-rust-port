import ts from 'typescript';
import {posix} from 'node:path';
import {clientDeclaration, typeOnlyClientModule} from './client-values.mjs';
import {linkClientSource} from './client-modules.mjs';

const browser = 'packages/client/ui-sidebar-browser/src/client/';
const renderer = 'packages/client/ui-slots/src/client/renderer.ts';
const slotIndex = 'packages/client/ui-slots/src/client/index.ts';
const dockIndex = 'packages/client/ui-dockkit/src/client/index.ts';
const storeName = '@deepseek-ai/dsh-client-store';
const slotsName = '@deepseek-ai/dsh-client-ui-slots/client';
const dockName = '@deepseek-ai/dsh-client-ui-dockkit/client';
const storeSource='packages/client/store/src/index.ts';
const dockSource='packages/client/ui-dockkit/src/client/contract/types.ts';
const observable = 'app/src/ported/packages/client/ui-slots/src/client/host-observable.d.ts';

const endpoints = new Map();
for (const leaf of ['browser/BrowserController','browser/store','browser/IframeImpl','view/IframePresentation','pages']) {
  endpoints.set(browser+leaf+'.ts','app/src/ported/'+browser+leaf+'.d.ts');
}
const frame = browser+'browser/BrowserFrame.ts';
const page = browser+'browser/BrowserPage.ts';
endpoints.set(frame,'app/src/client-modules/'+frame.replace(/\.ts$/,'.d.ts'));
endpoints.set(page,'app/src/ported/'+page);
const kept = new Set(['browser/url','browser/BrowserPersistence','view/BrowserPresentation'].map(p=>browser+p+'.ts'));

const parse = (path,input) => ts.createSourceFile(path,input.toString(),ts.ScriptTarget.Latest,true);
function relative(importer,target) {
  const spec = posix.relative(posix.dirname(importer),target.replace(/\.d\.ts$/,'.js'));
  return spec.startsWith('.') ? spec : './'+spec;
}

function moduleExports(tree,specifier,name) {
  return tree.statements.some(node=>ts.isExportDeclaration(node) && node.moduleSpecifier?.text===specifier &&
    (!node.exportClause || ts.isNamedExports(node.exportClause) && node.exportClause.elements.some(e=>!e.propertyName && e.name.text===name)));
}

function slotObservable(sources,store) {
  const tree = parse(renderer,sources.get(renderer));
  const owner = tree.statements.find(n=>ts.isTypeAliasDeclaration(n) && n.name.text==='HostObservable' &&
    n.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword));
  const imported = tree.statements.some(n=>ts.isImportDeclaration(n) && n.moduleSpecifier.text===storeName &&
    n.importClause?.isTypeOnly && n.importClause.namedBindings && ts.isNamedImports(n.importClause.namedBindings) &&
    n.importClause.namedBindings.elements.some(e=>!e.propertyName && e.name.text==='ObservableSnapshot'));
  if (!imported || !owner || !moduleExports(parse(slotIndex,sources.get(slotIndex)),'./renderer.ts','HostObservable'))
    throw Error('Missing source of the host observable type');
  return 'import type { ObservableSnapshot } from '+JSON.stringify(relative(observable,store))+';\n'+owner.getText(tree).trim()+'\n';
}

export function browserPageTypes(sources,output) {
  const endpoint=(path,previous)=>output.has('app/src/ported/'+path)?'app/src/ported/'+path:previous+path.replace(/\.ts$/,'.d.ts');
  const store=endpoint(storeSource,'app/src/client-types/');
  const dock=endpoint(dockSource,'app/src/client-modules/');
  const projected = slotObservable(sources,store);
  const dockEntry = parse(dockIndex,sources.get(dockIndex));
  if (!moduleExports(dockEntry,'./contract/types.ts','TabId') || !output.has(store) || !output.has(dock))
    throw Error('Browser types require the source store and tab identity');
  output.set(observable,projected);
  const rows=[];
  for (const [path,target] of endpoints) {
    const raw=sources.get(path).toString(), erased=path===page;
    if (erased && !typeOnlyClientModule(path,raw)) throw Error('Browser page now has executable code');
    const decl=erased ? raw : clientDeclaration(path,raw);
    if (!decl) throw Error('Cannot emit browser page type '+path);
    const typeLinks=Object.create(null), tree=parse(target,decl);
    function visit(n) {
      if (ts.isImportTypeNode(n) || ts.isModuleDeclaration(n) || ts.isExportDeclaration(n) && n.moduleSpecifier)
        throw Error('Unreviewed browser page type dependency in '+path);
      if (ts.isImportDeclaration(n)) {
        const spec=n.moduleSpecifier.text, names=n.importClause?.namedBindings;
        if (!names || !ts.isNamedImports(names) || n.importClause.name) throw Error('Unexpected browser page import');
        const typeNames=names.elements.map(v=>v.propertyName?.text ?? v.name.text);
        let dest;
        if (spec===storeName && typeNames.every(t=>['BoundActions','EngineStoreHandle'].includes(t))) dest=store;
        if (spec===dockName && typeNames.every(t=>t==='TabId')) dest=dock;
        if (spec===slotsName && typeNames.every(t=>t==='HostObservable')) dest=observable;
        if (spec.startsWith('.')) {
          const dep=posix.join(posix.dirname(path),spec);
          dest=endpoints.get(dep) ?? (kept.has(dep) ? 'app/src/ported/'+dep : undefined);
          if (dest && !endpoints.has(dep) && !output.has(dest)) throw Error('Missing '+dest);
        }
        if (!dest) throw Error('Unreviewed browser page type '+spec+' in '+path);
        typeLinks[spec]=relative(target,dest);
      }
      ts.forEachChild(n,visit);
    }
    visit(tree);
    output.set(target,linkClientSource(path,decl,typeLinks));
    rows.push({path,target,typeLinks,erased});
  }
  return {rows,frame,page,observable,renderer,inputs:[...endpoints.keys(),renderer,slotIndex,dockIndex],
    requires:[store,dock,...[...kept].map(path=>'app/src/ported/'+path)]};
}
