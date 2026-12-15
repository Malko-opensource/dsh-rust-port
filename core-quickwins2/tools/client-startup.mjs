import ts from 'typescript';
import {posix} from 'node:path';

const loader = 'vendor/loader/src/';
const web = 'packages/client/web/src/';
const loaderPaths = ['index','config/entry','config/group','config/tree','config/isolate','config/diff','config/utils']
  .map(path => loader + path + '.ts');
export const clientStartupSources = [...loaderPaths, 'apps/web/vite.config.ts', web+'boot.ts', web+'boot-client.ts', web+'seed.ts'];

function transcribe(path, text, substitutions = {}) {
  const source = ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true);
  if(source.parseDiagnostics.length) throw Error('Invalid browser startup source '+path);
  const linked = ts.transpileModule(text,{fileName:path,compilerOptions:{
    target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,rewriteRelativeImportExtensions:true,
  }}).outputText;
  return linked.replace(/(from |^import )(["'])([^"']+)\2/gm, (all, prefix, quote, name) =>
    Object.hasOwn(substitutions,name) ? prefix+JSON.stringify(substitutions[name]) : all);
}
function replaceOnce(text, before, after) {
  if (text.split(before).length !== 2) throw Error('Unsupported browser startup source near '+before.slice(0,100));
  return text.replace(before, () => after);
}
function replaceMember(path, raw, className, name, rewrite) {
  const doc=ts.createSourceFile(path,raw,ts.ScriptTarget.Latest,true);
  const cls=doc.statements.find(node=>ts.isClassDeclaration(node)&&node.name.text===className);
  const method=cls.members.find(node=>node.name?.getText(doc)===name);
  if(!method) throw Error('Missing startup member '+name);
  return replaceOnce(raw,method.getText(doc),rewrite(method.getText(doc)));
}

export function clientStartupFiles(sources) {
  const output=new Map();
  const get=path=>sources.get(path).toString();
  const vite=get('apps/web/vite.config.ts');
  for (const text of ["'process.platform': '\"browser\"'", "'process.env.CORDIS_SHARED': 'undefined'",
    "'process.versions.node': '\"0.0.0\"'"])
    if(!vite.includes(text)) throw Error('Unreviewed browser Loader environment '+text);
  for (const path of loaderPaths) {
    let raw=get(path);
    if(path===loader+'index.ts') {
      raw=replaceOnce(raw,"import { ModuleLoader } from './internal.ts'",'');
      raw=replaceOnce(raw,"export * from './internal.ts'",'');
      raw=replaceOnce(raw,'process.env.CORDIS_SHARED\n    ? JSON.parse(process.env.CORDIS_SHARED)\n    : { startTime: Date.now() }','{ startTime: Date.now() }');
      raw=replaceOnce(raw,'ModuleLoader.fromInternal()','undefined');
    }
    if(path===loader+'config/tree.ts') {
      // A browser Loader is assigned loader.internal before any entry is created.
      // Keep the original import and its async stack, without the Node filesystem resolver.
      raw=replaceOnce(raw,"import url from 'node:url'",'');
      raw=replaceOnce(raw,"import { createResolve } from '../resolve.ts'",'');
      raw=raw.replace(/\/\/ A Windows drive-letter path[^\n]*\nconst driveLetter[^\n]*\n/,'');
      const helpers=raw.slice(raw.indexOf('// Node names the modules'),raw.indexOf('/**',raw.indexOf('function toPath(')));
      if(!helpers.includes('function parseNotFound(')||!helpers.includes('function toPath('))throw Error('Unknown Node resolver diagnostics');
      raw=replaceOnce(raw,helpers,'');
      raw=replaceMember(path,raw,'EntryTree','import',method=>{
        const start=method.indexOf('    // On Windows'), call=method.indexOf('      if (this.ctx.loader.internal) {');
        if(start<0||call<0||!method.includes('return await this.ctx.loader.internal.import(name, parent, {})'))throw Error('Unknown browser import');
        return method.slice(0,start)+'    return composeError(async (info) => {\n      info.offset += 3\n      const parent = this.ctx.baseUrl\n'+
          '      return await this.ctx.loader.internal.import(name, parent, {})\n    }, getOuterStack)\n  }';
      });
    }
    if(path===loader+'config/utils.ts') {
      // The pinned loader eagerly constructs an evaluator. Synced browser values require
      // no evaluation. Only construct it on an explicit expression, subject to the page CSP.
      raw=replaceOnce(raw,"export const evaluate = new Function(", "let evaluator\nexport const evaluate = (ctx, expr) => (evaluator ??= new Function(");
      raw=replaceOnce(raw,'as ((ctx: object, expr: string) => any)','as ((ctx: object, expr: string) => any))(ctx, expr)');
    }
    const target='app/src/ported/'+path.replace(/\.ts$/,'.js');
    const deps=Object.fromEntries(['cordis','cosmokit'].map(name=>[
      '@deepseek-ai/'+name,posix.relative(posix.dirname(target),'app/src/ported/vendor/'+name+'/src/index.js'),
    ]));
    output.set(target,transcribe(path,raw,deps));
  }
  const client=web+'boot-client.ts';
  output.set('app/src/boot-audit.js',transcribe(client,get(client),{
    '@deepseek-ai/cordis-plugin-loader':'./ported/vendor/loader/src/index.js',
    './loader-status.js':'./ported/packages/client/web/src/loader-status.ts',
  }));
  const seed=web+'seed.ts';
  const seedTree=ts.createSourceFile(seed,get(seed),ts.ScriptTarget.Latest,true);
  const seedFunction=name=>seedTree.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name.text===name).getText(seedTree);
  const seedBody=seedFunction('getStaticModules');
  for(const expr of ["platform('@deepseek-ai/cordis', Cordis)", "platform('zod', Zod)", "compiledModule('@deepseek-ai/dsh-client-store', ClientStore)"])
    if(!seedBody.includes(expr))throw Error('Unknown linked platform module '+expr);
  output.set('app/src/static-platform.js',transcribe(seed,[
    "import * as Cordis from './ported/vendor/cordis/src/index.js'",
    "import * as Zod from 'zod'",
    "import * as ClientStore from './ported/packages/client/store/src/client/index.ts'",
    "import {STATIC_MODULE_MANIFEST_EXPORT} from './ported/packages/client/web/src/platform.ts'",
    seedFunction('platform'), seedFunction('compiledModule'),
    "export function getStaticModules() { return [platform('@deepseek-ai/cordis', Cordis), platform('zod', Zod),",
    "  STATIC_MODULE_MANIFEST_EXPORT in ClientStore ? compiledModule('@deepseek-ai/dsh-client-store', ClientStore) : platform('@deepseek-ai/dsh-client-store', ClientStore)] }",
  ].join('\n'),{
    './ported/packages/client/store/src/client/index.js':'./ported/packages/client/store/src/client/index.ts',
    './ported/packages/client/web/src/platform.js':'./ported/packages/client/web/src/platform.ts',
  }));
  const entry=web+'boot.ts';
  let raw=get(entry);
  const app=ts.createSourceFile(entry,raw,ts.ScriptTarget.Latest,true).statements.find(s=>ts.isClassDeclaration(s)&&s.name.text==='AppWebEntry');
  raw=app.getText();
  raw=replaceOnce(raw,'async run(onFailure?: (reason: unknown) => void): Promise<void> {', 'run(onFailure) { return this.running ??= this.disposed ? Promise.resolve() : this.start(onFailure) }\n  private async start(onFailure?: (reason: unknown) => void): Promise<void> {');
  raw=replaceOnce(raw,'await (globalThis as { __DSH_BOOT_READY__?: { promise: Promise<void> } }).__DSH_BOOT_READY__?.promise', 'await Promise.race([globalThis.__DSH_BOOT_READY__?.promise, new Promise(resolve => { this.stopWaiting = resolve })])');
  raw=replaceOnce(raw,'this.page = new BootPage(container)','this.page = seams?.page ?? new BootPage(container)');
  const start=raw.indexOf('      const win ='), end=raw.indexOf('      this.modules = modules');
  if(start<0||end<0||!raw.slice(start,end).includes('const modules = moduleLoader.create('))throw Error('Unsupported browser module initialization');
  const opening=raw.slice(start,end).slice(raw.slice(start,end).indexOf('      const moduleLoader'));
  output.set('app/src/injected-modules.js',transcribe(entry,"import {getStaticModules} from './static-platform.js'\nexport function openModules(win,seams) {\n" +
    opening.replace('(globalThis as {','(win as {').replace('...this.seams,','...seams,') + 'return modules\n}'));
  raw=raw.slice(0,start)+'      if (this.disposed) return\n      this.pendingModules = Promise.resolve().then(() => this.seams?.createModules ? this.seams.createModules() : openModules(globalThis, this.seams))\n      const modules = await this.pendingModules\n      if (this.disposed) return\n'+raw.slice(end);
  raw=replaceOnce(raw,'      await prefetching','      await this.seams?.prepareContext?.(ctx, modules)\n      await prefetching\n      if (this.disposed) return');
  raw=replaceOnce(raw,'      this.stopDragRecall = installWindowDragRecall','      if (this.disposed) return\n      this.stopDragRecall = installWindowDragRecall');
  raw=replaceOnce(raw,'    } catch (reason) {\n      console.error(reason)','    } catch (reason) {\n      if (this.disposed) return\n      console.error(reason)');
  raw=replaceOnce(raw,'async dispose(): Promise<void> {','dispose() { this.disposed = true; this.stopWaiting?.(); return this.disposal ??= this.finishDispose() }\n  private async finishDispose(): Promise<void> {');
  raw=replaceOnce(raw,'await this.modules?.dispose()','const modules = await this.pendingModules?.catch(() => undefined); if (this.seams?.disposeModules) await this.seams.disposeModules(modules); else await modules?.dispose()');

  output.set('app/src/client-startup.js',transcribe(entry,[
    "import './ported/packages/client/web/src/base.css'",
    "import {openModules} from './injected-modules.js'",
    "import {Context} from './ported/vendor/cordis/src/index.js'",
    "import {BootPage} from './ported/packages/client/web/src/boot-page.ts'",
    "import {bootClient} from './boot-audit.js'",
    "import {mountClient} from './client-modules/packages/client/web/src/mount.js'",
    "import {installWindowDragRecall} from './ported/packages/client/web/src/window-drag/recall.ts'",
    raw,
  ].join('\n'),{
    './ported/packages/client/web/src/boot-page.js':'./ported/packages/client/web/src/boot-page.ts',
    './ported/packages/client/web/src/window-drag/recall.js':'./ported/packages/client/web/src/window-drag/recall.ts',
  }));
  return output;
}
