import ts from 'typescript';
export const backendDiagnosticSources=[
  'apps/desktop/src/startup-error.ts','apps/desktop-host/src/fatal-diagnostic.ts','packages/boot/app-boot/src/startup-diagnostics.ts',
  'packages/boot/app-boot/src/index.ts','apps/desktop/src/host-process.ts','apps/desktop/src/crash-report.ts','apps/desktop-host/src/index.ts',
];
export const backendDiagnosticTarget='runtime/src/desktop_backend/error/contract.rs';
export function backendDiagnosticContract(sources) {
  const [desktop,fatal,composition,boot,host,report,entry]=backendDiagnosticSources.map(p=>sources.get(p).toString());
  const need=(ok,key)=>{if(!ok)throw Error('Unsupported backend diagnostic '+key);};
  const match=(s,r)=>{const m=r.exec(s);need(m,r.source);return m[1];};
  const n=(k,v)=>'pub(super) const '+k+': usize = '+v+';';
  const txt=(k,v)=>'pub(super) const '+k+': &str = '+JSON.stringify(v)+';';
  const literal=(s,r)=>ts.createSourceFile('d.ts','const t = '+match(s,r),ts.ScriptTarget.Latest).statements[0].declarationList.declarations[0].initializer.text;
  const multiply=(s,r)=>{const nums=match(s,r).split('*').map(v=>Number(v.trim()));need(nums.every(Number.isSafeInteger),'numeric budget');return nums.reduce((a,b)=>a*b,1);};
  need(desktop.includes("[error.message, ...error.errors.map(item => desktopErrorState(item).message)].join('\\n')") &&
    desktop.includes('error instanceof Error ? error.message : String(error)'), 'error projection');
  need(fatal.includes('seen.has(value)') && fatal.includes('visit(value.cause)') && fatal.includes('value.errors.forEach(visit)') &&
    fatal.includes('sources.indexOf(source)') && fatal.includes('...plugin, sourceIndex:') &&
    fatal.includes('MAX_FATAL_DIAGNOSTIC_CHARS - notice.length') && fatal.includes("replace(/[\\uD800-\\uDBFF]$/u, '')"), 'host traversal');
  need(boot.includes('entries: { enumerable: false }') && boot.includes('composition: { enumerable: false }') && boot.includes('startup: { enumerable: false }') &&
    host.includes('this.#diagnostic = diagnostic') && entry.includes("message = error instanceof Error ? error.message : String(error)"),'private metadata');
  need(composition.includes("Number(a.state.state === 'active') - Number(b.state.state === 'active')") &&
    composition.includes('Object.getOwnPropertySymbols(store)') && composition.includes('fiber.ctx.get(name) === undefined') &&
    composition.includes("key === scope ? 'same-scope' : 'other-scope'"),'observations');
  const states=[...composition.matchAll(/(\d+): '([a-z]+)'/g)];need(states.length===6&&states.every((m,i)=>+m[1]===i),'state labels');
  const [origdepth,origarray]=[...fatal.matchAll(/const original = inspect\(error, \{ depth: (\d+), maxArrayLength: (\d+)/g)][0]?.slice(1)??[];
  const [entrydepth,entrystr]=[...fatal.matchAll(/const entries = inspect\(value.entries, \{ depth: (\d+), maxArrayLength: null, maxStringLength: (\d+)/g)][0]?.slice(1)??[];
  const limits=report.match(/inspect\(error, \{ depth: (\d+), maxStringLength: ([\d *]+), maxArrayLength: (\d+), breakLength: (\d+)/);
  need(origdepth && entrydepth && limits,'inspect options');
  const texts=[...fatal.matchAll(/'(--- [^']+ ---|Provider lists [^']+|Source identifies [^']+|Startup composition diagnostic unavailable\.)'/g)].map(m=>m[1]);
  need(texts.length===8,'section labels');
  const notice=(s,kind)=>{const x=s.match(new RegExp('… \\(('+kind+'[^$]+)\\$\\{[^}]+\\}( characters\\))'));need(x,kind);return x[1];};
  const omissions=match(fatal,/`(Omitted plugin rows:[^`]+)`/).split(/\$\{omitted(?:Plugins|Services)\}/);
  need(omissions.length===3,'omission counters');
  return ['// Generated from pinned desktop and Host diagnostics, StartupError and live composition capture.',
    ...['FATAL','ORIGINAL','STARTUP_ENTRY'].map(k=>n(k+'_CHARS',multiply(fatal,new RegExp('MAX_'+(k==='FATAL'?'FATAL_DIAGNOSTIC':k==='ORIGINAL'?'ORIGINAL_ERROR':k)+'_CHARS = ([\\d *]+)')))),
    n('ORIGINAL_DEPTH',origdepth),n('ORIGINAL_ARRAY',origarray),n('ENTRY_DEPTH',entrydepth),n('ENTRY_STRING',entrystr),
    n('REPORT_DEPTH',limits[1]),n('REPORT_STRING',limits[2].split('*').reduce((v,k)=>v*Number(k),1)),n('REPORT_ARRAY',limits[3]),n('REPORT_BREAK',limits[4]),
    n('PLUGIN_CAP',match(composition,/rows.slice\(0, (\d+)\)/)),n('SERVICE_CAP',match(composition,/services.length === (\d+)/)),
    'pub(super) const STATES: &[&str] = &['+states.map(m=>JSON.stringify(m[2])).join(', ')+'];',
    ...['ENTRIES','COMPOSITION','PROVIDERS','SOURCES','MISSING','INDEX','PLUGINS','UNAVAILABLE'].map((k,i)=>txt(k,texts[i])),
    txt('CONFIGURATION_PREFIX',match(fatal,/sections.push\(`([^`$]+)\$\{value.startup.configurationPath/)),
    txt('ACTIVATION_FAILURES',literal(boot,/new AggregateError\(failures, ('[^']+')\)/)),
    txt('CUT_ORIGINAL',notice(fatal,'original error')),txt('CUT_ENTRIES',notice(fatal,'startup entries')),txt('CUT_FATAL',notice(fatal,'Host diagnostic')),
    'pub(super) const OMISSIONS: [&str; 3] = ['+omissions.map(v=>JSON.stringify(v)).join(', ')+'];',''].join('\n');
}
