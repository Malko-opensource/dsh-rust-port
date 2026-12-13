import ts from 'typescript';
import {createHash} from 'node:crypto';
import {runInNewContext} from 'node:vm';

const prefix = 'apps/desktop/src/';
function evaluate(sources, file, dependencies = {}) {
  const input = sources.get(prefix + file + '.ts');
  if (!input) throw Error('Missing desktop source: ' + file);
  const compiled = ts.transpileModule(input.toString(), {compilerOptions:{
    target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.CommonJS
  }}).outputText;
  const exports = {};
  runInNewContext(compiled, {exports, require(name) {
    if (!Object.hasOwn(dependencies, name)) throw Error('Unreviewed desktop dependency: ' + name);
    return dependencies[name];
  }}, {timeout:1000});
  return exports;
}

// The truth table covers only this finite input domain. An added predicate
// needs a reviewed port even when it happens to match all sampled states.
function checkClass(sources,file,name,known) {
  const path=prefix+file+'.ts';
  const tree=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  const node=tree.statements.find(n=>ts.isClassDeclaration(n) && n.name?.text===name);
  if (!node) throw Error('Missing desktop class: '+name);
  const code=ts.createPrinter({removeComments:true}).printNode(ts.EmitHint.Unspecified,node,tree);
  const scanner=ts.createScanner(ts.ScriptTarget.Latest,true,ts.LanguageVariant.Standard,code);
  const tokens=[];
  for(let kind=scanner.scan();kind!==ts.SyntaxKind.EndOfFileToken;kind=scanner.scan()) {
    const copyKey=kind===ts.SyntaxKind.Identifier && tokens.at(-1)==='.' && tokens.at(-2)==='messages';
    tokens.push(copyKey?'copy':scanner.getTokenText());
  }
  if (createHash('sha256').update(JSON.stringify(tokens)).digest('hex')!==known)
    throw Error('Unreviewed desktop class shape: '+name);
}

// Model Electron's menu, not its callbacks: the original chooses the action
// for every click. New menu shapes must be translated explicitly.
export async function desktopTrayContract(sources,packaging) {
  let tray, action, markerExists = false, response = 0, writes = 0, focus = 0, hides = 0, prompt;
  const words = new Proxy({}, {get:(_, key) => String(key)});
  const locale = () => ({messages:words});
  class Tray {
    constructor(icon) { this.icon=icon; tray=this; }
    on(event, callback) { if(event!=='click') throw Error(event); this.click=callback; }
    setToolTip(text) { this.tip=text; }
    setContextMenu(menu) { this.menu=menu; }
    destroy() { this.destroyed=true; }
  }
  const {DesktopTray} = evaluate(sources, 'tray', {electron:{Tray,
    nativeImage:{createFromPath:path=>path}, Menu:{buildFromTemplate:items=>items}}});
  const instance = new DesktopTray({iconPath:'icon',locale,open:()=>{action='open'},quit:()=>{action='quit'}});
  tray.click();
  if (action!=='open' || tray.icon!=='icon' || tray.menu.length!==3 || tray.menu[1].type!=='separator') throw Error('Unsupported tray layout');
  for (const [index,expected] of [[0,'open'],[2,'quit']]) {
    action=undefined; tray.menu[index].click();
    if (action!==expected) throw Error('Unsupported tray menu action');
  }
  instance.dispose();
  if (!tray.destroyed) throw Error('Tray disposal missing');
  const {DesktopBackgroundNotice} = evaluate(sources,'background-notice',{
    'node:fs':{existsSync:()=>markerExists,mkdirSync:()=>{},writeFileSync:()=>{writes++}},
    'node:path':{dirname:()=>'userData'}});
  const make = () => new DesktopBackgroundNotice({markerPath:'marker', locale,
    focus:()=>{focus++},show:async options=>{prompt=options;return {response}}});
  const decisions=[];
  for(let bits=0;bits<16;bits++) {
    const notice=make();
    notice.disposed=!!(bits&1); notice.pending=!!(bits&2); notice.acknowledged=!!(bits&4); markerExists=!!(bits&8);
    focus=0;hides=0;prompt=undefined;response=-1;
    notice.close(()=>{hides++});
    if((focus+hides+Number(!!prompt))>1) throw Error('Unexpected concurrent close actions');
    decisions.push(focus?'Focus':hides?'Hide':prompt?'Ask':'Ignore');
    await Promise.resolve();
  }
  markerExists=false; focus=0; hides=0; writes=0;
  const pending=make();
  pending.close(()=>{hides++}); pending.close(()=>{hides++});
  await new Promise(resolve=>setImmediate(resolve));
  if (!prompt || prompt.buttons.length!==1 || focus!==1 || hides || writes || pending.pending) throw Error('Unsupported close cancellation');
  const cancel=prompt.cancelId, accept=prompt.defaultId;
  if (!Number.isInteger(cancel) || cancel===accept || accept!==0) throw Error('Unsupported close response');
  response=accept;
  const disposed=make(); disposed.close(()=>{hides++}); disposed.dispose();
  await new Promise(resolve=>setImmediate(resolve));
  if (writes || hides) throw Error('Late confirmation applied');
  pending.close(()=>{hides++}); await new Promise(resolve=>setImmediate(resolve));
  if (writes!==1 || hides!==1 || !pending.acknowledged) throw Error('Unsupported acknowledgement');
  checkClass(sources,'background-notice','DesktopBackgroundNotice','63e1e2123700973a60eb7670205a15069ea196bc95132b093ae939e236efc753');
  checkClass(sources,'tray','DesktopTray','7e4ddd6feb88679e96b32b9007da75a1581f2fc57f770b70845ca74f26e8a7c7');
  const main=sources.get(prefix+'main.ts').toString();
  const marker=/markerPath:\s*join\(app\.getPath\('userData'\), '([^'/\\\\]+)'\)/.exec(main)?.[1];
  const product=/^\s*productName: '([\w .-]+)',$/m.exec(packaging)?.[1];
  if (!product || product==='.' || product==='..' || /[ .]$/.test(product)) throw Error('Unreviewed roaming directory name');
  const cache=sources.get(prefix+'locale-cache.ts').toString();
  const locations=[...cache.matchAll(/join\((?:userData|directory), '([^']+)'(?:, '([^']+)')?\)/g)];
  if (!marker || locations.length!==3 || locations[0][1]!==locations[1][1] || locations[0][2]!==locations[2][1]) throw Error('Unreviewed desktop persistence location');
  const locales=evaluate(sources,'locale');
  const rows=[];
  const keys={title:tray.tip,open:tray.menu[0].label,quit:tray.menu[2].label,
    message:prompt.message,confirm:prompt.buttons[0],close:'updateClose'};
  for (const [name, dictionary] of Object.entries(locales).filter(([,value])=>typeof value==='object' && value!==null)) {
    const id=locales.resolveDesktopLocale(name).id;
    if (locales.resolveDesktopStartupLocale(name,[]).id!==id || locales.resolveDesktopLocale(name.toUpperCase()+'-CA').id!==id)
      throw Error('Unreviewed desktop language selection');
    if (Object.values(keys).some(key=>typeof dictionary[key]!=='string')) throw Error('Missing desktop translation');
    rows.push('    Copy { id: '+JSON.stringify(id)+', '+Object.entries(keys).map(([field,key])=>field+': ported_runtime::desktop_locale::'+name.toUpperCase()+'.'+key).join(', ')+' },');
  }
  if(!rows.length || locales.resolveDesktopLocale('und').id!=='en') throw Error('Missing desktop locale fallback');
  return [
    '// Generated from the pinned desktop menu, close notice and dictionaries.',
    '#[derive(Clone, Copy)]','pub enum Close { Ignore, Focus, Hide, Ask }',
    'pub const CLOSE: [Close;16] = ['+decisions.map(d=>'Close::'+d).join(', ')+'];',
    'pub const LEGACY_PRODUCT: &str = '+JSON.stringify(product)+';',
    'pub const MARKER: &str = '+JSON.stringify(marker)+';',
    'pub const ACCEPT: i32 = '+accept+';','pub const CANCEL: i32 = '+cancel+';',
    '#[derive(Clone, Copy, serde::Serialize)]',
    "pub struct Copy { "+['id',...Object.keys(keys)].map(key=>'pub '+key+": &'static str").join(', ')+' }',
    'pub const LANGUAGES: &[Copy] = &[', ...rows,'];',''
  ].join('\n');
}
