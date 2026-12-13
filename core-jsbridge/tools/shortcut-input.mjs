import ts from 'typescript';
import {browserModule} from './browser-declarations.mjs';

function source(sources, path) {
  const tree = ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  if (tree.parseDiagnostics.length) throw Error('Invalid shortcut source: '+path);
  return tree;
}
const name = n => ts.isVariableStatement(n) ? n.declarationList.declarations[0].name.getText() : n.name?.text;
const compiled = (text,imports) => browserModule(ts.createSourceFile('projected.ts',text,ts.ScriptTarget.Latest,true),
  {target:'projected.js',imports});

// Reuse the original synchronous decision, including pressed/repeated key-release ownership.
// Window and menu checks belong to the native adapter; the trusted main DOM is its own frame.
export function shortcutInput(sources, {guestFixture = false} = {}) {
  const tree=source(sources,'apps/desktop/src/keyboard.ts');
  const install=tree.statements.find(n=>name(n)==='installDesktopShortcuts');
  const attach=install?.body.statements.find(n=>name(n)==='attachInput');
  const local=identifier=>attach?.body.statements.find(n=>name(n)===identifier);
  const handler=local('beforeInput')?.declarationList.declarations[0].initializer;
  if (!handler || !ts.isArrowFunction(handler) || !ts.isBlock(handler.body)) throw Error('Unsupported shortcut handler');
  const body=Array.from(handler.body.statements);
  const between=(first,last) => {
    const a=body.findIndex(n=>name(n)===first), b=body.findIndex(n=>name(n)===last);
    if(a<0 || b<=a) throw Error('Missing shortcut decision '+first);
    return body.slice(a,b).map(n=>n.getText(tree)).join('\n');
  };
  const emit=body.at(-1)?.expression;
  if (!emit || !ts.isCallExpression(emit) || emit.expression.getText(tree)!=='window.webContents.send' ||
    emit.arguments[0].getText(tree)!=='DESKTOP_IPC.shortcutsInput' || !ts.isObjectLiteralExpression(emit.arguments[1]))
    throw Error('Unexpected shortcut delivery');
  const obj=emit.arguments[1], fields=obj.properties.filter(p=>!['kind','frameName'].includes(p.name?.getText(tree)));
  const main=obj.properties.find(p=>p.name?.getText(tree)==='kind')?.initializer?.getText(tree);
  if (main!=="guestName === undefined ? main ? 'keyboard' : 'iframe' : 'webview'") throw Error('Unknown input owner');
  const anchors=['deadKey','held','consumed','inputFrame','inputRevision'].map(id=>{
    const declaration=local(id); if(!declaration)throw Error('Missing input lifetime '+id);
    return declaration.getText(tree);
  }).join('\n');
  const tail=between('main','embedding').replace(body.find(n=>name(n)==='main').getText(tree),'const main = '+(!guestFixture)+';');
  const code=`
    import {bindingKey} from './ported/packages/client/shortcuts/src/binding.js';
    export function createMainKeyRouter() {
      ${anchors}
      function reset() { deadKey=false; held.clear(); consumed.clear(); inputFrame=null; inputRevision=undefined; }
      function route(event,input,frame,revision,recording,keys,scopedDesktop) {
        if (event.defaultPrevented || revision === undefined || frame === null) { reset(); return; }
        ${between('modifiers','matchesMenuKey')}
        ${between('composing','main')}
        ${tail}
        return {kind:${guestFixture ? "'webview'" : "'keyboard'"},frameName:'',${fields.map(n=>n.getText(tree)).join(',')}};
      }
      return {route,reset${guestFixture ? `, seed(current, peers, own, previousDead) {
          reset(); inputRevision='rev'; inputFrame=1; deadKey=previousDead;
          for(const code of [current,...peers]) if(code) held.add(code);
          for(const [code,role] of own) consumed.set(code,role);
        }, inspect(){return {held,consumed,deadKey};}` : ''}};
    }`;
  return compiled(code,{'./ported/packages/client/shortcuts/src/binding.js':'./ported/packages/client/shortcuts/src/binding.js'});
}

// Reuse the feature's exact default bindings, labels, availability and action.
// Remaining commands require the session controller, archive and reading services.
export function workspaceAddShortcut(sources) {
  const tree=source(sources,'packages/client/ui-workspace/src/client/shortcuts.ts');
  const installer=tree.statements.find(n=>name(n)==='installWorkspaceShortcuts');
  const statements=installer?.body.statements??[];
  const definitions=['t','addReason','register'].map(id=>statements.find(n=>name(n)===id));
  const command=statements.filter(n=>ts.isExpressionStatement(n) && ts.isCallExpression(n.expression) &&
    n.expression.expression.getText(tree)==='register' && n.expression.arguments[0]?.text==='workspace.add');
  if (definitions.some(n=>!n) || command.length!==1) throw Error('Missing workspace.add registration');
  return compiled('export function registerWorkspaceAdd(ctx, controls){\n'+
    [...definitions,...command].map(n=>n.getText(tree)).join('\n')+'\n}',{});
}

export function shortcutLocale(sources) {
  const tree=source(sources,'packages/client/locale/src/client/index.ts');
  const fields=['FALLBACK_LOCALE','COMMON_NS','SETTINGS_NS','BUILT_IN_LOCALE_METADATA','BUILT_IN_LOCALES',
    'localeKey','normalizeLanguage','syncDocumentLanguage','LocaleRuntime','resolveInitialLocale','detectBrowserLocale'];
  const items=tree.statements.filter(n=>fields.includes(name(n)));
  if (items.length!==fields.length) throw Error('Missing locale runtime declaration');
  const apply=tree.statements.find(n=>name(n)==='apply');
  const languages=apply?.body.statements.find(ts.isForOfStatement);
  const dictionaries=['COMMON_NS','SETTINGS_NS'].map(ns=>{
    const statement=apply?.body.statements.find(n=>ts.isExpressionStatement(n) && ts.isCallExpression(n.expression) &&
      n.expression.expression.getText(tree)==='ctx.effect' && ts.isArrowFunction(n.expression.arguments[0]) &&
      ts.isCallExpression(n.expression.arguments[0].body) && n.expression.arguments[0].body.expression.getText(tree)==='locale.register' &&
      n.expression.arguments[0].body.arguments[0]?.getText(tree)===ns);
    if(!statement) throw Error('Missing built-in locale contribution '+ns);
    return statement.getText(tree);
  });
  const imports={ './locale-contract.js':'./locale-contract.js',
    './settings-views/LanguageRow/register.js':'./settings-views/LanguageRow/register.js' };
  const dictionariesImports=['../locales/index.ts','../locales/settings.ts'].map(path=>{
    const decl=tree.statements.find(n=>ts.isImportDeclaration(n) && n.moduleSpecifier.text===path);
    if(!decl || !ts.isNamedImports(decl.importClause?.namedBindings)) throw Error('Missing desktop dictionary import '+path);
    const target='./ported/packages/client/locale/src/locales/'+path.split('/').at(-1);
    imports[path]=target;
    return decl.getText(tree);
  });
  if (!languages?.getText(tree).includes('locale.addLanguage(')) throw Error('Missing built-in languages');
  return compiled(`
    import {LOCALE_IDS,LOCALE_ID_PATTERN,LOCALE_PREFERENCE_FIELD} from './locale-contract.js';
    import {registerLanguageRow} from './settings-views/LanguageRow/register.js';
    ${dictionariesImports.join('\n')}
    ${items.map(n=>n.getText(tree)).join('\n')}
    export function installProductLocale(ctx,bootstrap,host){
      const locale = new LocaleRuntime(ctx,host,bootstrap);
      ${languages.getText(tree)}
      ${dictionaries.join('\n')}
      ctx.provide('locale',locale);
      registerLanguageRow(ctx,locale,SETTINGS_NS);
      const update=()=>syncDocumentLanguage(locale.getSnapshot());
      ctx.effect(()=>locale.subscribe(update),'locale: document language'); update();
      return locale;
    }`,imports);
}



export function nativeShortcutTarget(sources, binding) {
  const path='packages/client/shortcuts/src/client/native.ts';
  const output=browserModule(source(sources,path),binding);
  const focus='let target = window.document.activeElement;';
  const selector="webview[data-sidebar-browser-frame]";
  if (output.split(focus).length!==2 || output.split(selector).length!==3) throw Error('Unsupported native shortcut target');
  return "import {focusedNativeBrowser} from '../../../../../../native-browser-focus.js';\n"+
    output.replace(focus,"let target = input.kind === 'webview' ? focusedNativeBrowser(window,input.frameName) : window.document.activeElement;")
      .replaceAll(selector,'[data-sidebar-browser-frame="webview"]');
}
