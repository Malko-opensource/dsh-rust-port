import ts from 'typescript';
const prefix='apps/desktop/src/';
export const primaryPath=prefix+'main.ts';
export const instancePath=prefix+'single-instance.ts';
export const platformPath=prefix+'preload-platform.ts';
function parse(path,sources){
  const file=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  if(file.parseDiagnostics.length)throw Error('Invalid window source '+path);
  return file;
}
function fn(file,name){
  const found=file.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text===name);
  if(!found?.body)throw Error('Missing window function '+name);
  return found;
}
function tokens(source){
  const scanner=ts.createScanner(ts.ScriptTarget.Latest,true,ts.LanguageVariant.Standard,source);
  const items=[];
  for(let k=scanner.scan();k!==ts.SyntaxKind.EndOfFileToken;k=scanner.scan())items.push([k,scanner.getTokenText()]);
  return JSON.stringify(items);
}
function requireShape(n,file,expected){
  if(!n||tokens(n.getText(file))!==tokens(expected))throw Error('Unreviewed window operation '+(n?.getText(file).slice(0,100)??'missing'));
}
function matches(root,predicate){
  const all=[];
  function visit(n){if(predicate(n))all.push(n);ts.forEachChild(n,visit);}
  visit(root);return all;
}
function single(a,message){if(a.length!==1)throw Error('Expected one '+message);return a[0];}
function checkWindowsBackdrop(main, make, options) {
  const colors = matches(options, node => ts.isPropertyAssignment(node)
    && node.name.getText(main) === 'backgroundColor'
    && node.initializer.getText(main) === 'chromeFallbackFill()');
  const init = single(colors, 'Windows workspace fallback');
  const choice = init.parent.parent;
  if (!ts.isConditionalExpression(choice) || choice.whenTrue !== init.parent
      || !options.properties.some(p => ts.isSpreadAssignment(p)
        && ts.isParenthesizedExpression(p.expression) && p.expression.expression === choice)) {
    throw Error('Unknown window fallback ownership');
  }
  requireShape(choice.condition, main, "process.platform === 'win32' && primary");
  requireShape(choice.whenFalse, main, '{}');
  const updated = single(matches(make, n => ts.isVariableDeclaration(n)
    && n.name.getText(main) === 'updateBackground'), 'Windows theme listener');
  const owner = updated.parent.parent.parent.parent;
  if (!make.body.statements.includes(owner)) throw Error('Unknown window theme lifecycle');
  requireShape(owner, main, `if (process.platform === 'win32' && primary) {
    const updateBackground = (): void => {
      if (!window.isDestroyed()) window.setBackgroundColor(chromeFallbackFill())
    }
    nativeTheme.on('updated', updateBackground)
    window.once('closed', () => { nativeTheme.removeListener('updated', updateBackground) })
  }`);
}
function javascript(source){
  const compiled=ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,
    moduleDetection:ts.ModuleDetectionKind.Auto,removeComments:true},reportDiagnostics:true});
  if(compiled.diagnostics.length)throw Error('Invalid generated document adapter: '+compiled.diagnostics.map(d=>ts.flattenDiagnosticMessageText(d.messageText,' ')).join(', '));
  return compiled.outputText.trim();
}
function restartFocus(main) {
  const body = fn(main, 'main').body;
  function declaration(name) {
    const declarations = body.statements.filter(ts.isVariableStatement)
      .flatMap(statement => [...statement.declarationList.declarations]);
    return single(declarations.filter(node => node.name.getText(main) === name), name);
  }
  const launch = declaration('raiseAfterUpdate');
  const guard = launch.initializer;
  if (!ts.isBinaryExpression(guard) || guard.operatorToken.kind !== ts.SyntaxKind.AmpersandAmpersandToken
    || !ts.isBinaryExpression(guard.left) || !ts.isCallExpression(guard.right)
    || guard.right.arguments.length !== 1 || !ts.isStringLiteral(guard.right.arguments[0])) {
    throw Error('Unknown installer restart guard');
  }
  requireShape(guard.left, main, "process.platform === 'win32'");
  requireShape(guard.right.expression, main, 'process.argv.includes');
  const switchName = guard.right.arguments[0].text;
  if (!/^--[a-z0-9-]+$/.test(switchName)) throw Error('Unknown installer restart switch');
  if (!(launch.parent.flags & ts.NodeFlags.Let) ||
      matches(main, node => ts.isIdentifier(node) && node.text === 'raiseAfterUpdate').length !== 4) {
    throw Error('Unknown installer restart flag lifetime');
  }
  function statements(name) {
    const init = declaration(name).initializer;
    if (!ts.isArrowFunction(init) || !ts.isBlock(init.body)) throw Error('Unknown window entry '+name);
    return init.body.statements;
  }
  const enter = statements('enterWorkspace');
  const prefix = [
    'if (quitting) return',
    'const window = mainWindow ?? createMainWindow()',
    'await navigateMain(applicationUrl)',
    'if (isQuitting() || recovery.active || window.isDestroyed()) return',
    "if (process.platform === 'win32') window.setBackgroundColor(chromeFallbackFill())",
    'if (activate) window.show() else window.showInactive()',
    'const wasInWorkspace = enteredWorkspace', 'enteredWorkspace = true',
    'if (!wasInWorkspace) refreshApplicationMenu()',
    'if (welcomeWindow !== undefined) { welcomeWindow.close() window.webContents.send(DESKTOP_IPC.enterWorkspace) }',
    'welcomeWindow = undefined',
    'if (raiseAfterUpdate) { raiseAfterUpdate = false window.moveTop() window.focus() }',
  ];
  prefix.forEach((expected, i) => requireShape(enter[i], main, expected));
  const initial = statements('openInitialWindow');
  requireShape(initial.at(-1), main, `if (!enteredWorkspace && needsWelcome({loggedIn: state.loggedIn, hasApiKey: state.hasApiKey})) {
    raiseAfterUpdate = false
    await showWelcome()
  } else { await enterWorkspace() }`);
  // This process owns the launch flag even if the initial webview is later replaced.
  return `
#[cfg(windows)]
pub(crate) mod restart_focus {
    use std::ffi::OsStr;
    use std::sync::atomic::{AtomicBool, Ordering};

    pub(crate) struct Launch(AtomicBool);

    impl Launch {
        pub(crate) fn new(platform: &str, args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Self {
            let pending = platform == "win32"
                && args.into_iter().any(|arg| arg.as_ref() == OsStr::new(${JSON.stringify(switchName)}));
            Self(AtomicBool::new(pending))
        }

        pub(crate) fn choose_welcome(&self) {
            self.0.store(false, Ordering::Release);
        }

        pub(crate) fn after_show(&self, move_top: impl FnOnce(), focus: impl FnOnce()) {
            if self.0.swap(false, Ordering::AcqRel) {
                move_top();
                focus();
            }
        }
    }

    impl Default for Launch {
        fn default() -> Self {
            Self::new("win32", std::env::args_os())
        }
    }
}
`;
}
export function desktopWindowContract(sources){
  const main=parse(primaryPath,sources),platform=parse(platformPath,sources),instance=parse(instancePath,sources);
  const claim=fn(instance,'claimDesktopSingleInstance');
  requireShape(claim.body,instance,"{if(!application.requestSingleInstanceLock()){application.quit() return false}application.on('second-instance',focusOwner)return true}");
  const guard=single(main.statements.filter(s=>ts.isVariableStatement(s)&&s.declarationList.declarations.some(d=>d.name.getText(main)==='ownsDesktopInstance')),'single-instance guard');
  requireShape(guard.declarationList.declarations[0].initializer,main,'claimDesktopSingleInstance(app,()=>{focusPrimaryWindow()})');
  const startup=single(main.statements.filter(s=>ts.isIfStatement(s)&&s.expression.getText(main)==='ownsDesktopInstance'),'owned startup');
  if(guard.end>startup.getStart(main)||!matches(startup,n=>ts.isCallExpression(n)&&n.expression.getText(main)==='app.whenReady().then'&&n.arguments[0]?.getText(main)==='main').length)throw Error('Profile startup is no longer guarded by process ownership');
  const make=fn(main,'createWindow');
  const create=single(matches(make,n=>ts.isNewExpression(n)&&n.expression.getText(main)==='BrowserWindow'),'main window constructor');
  const options=create.arguments?.[0];if(!options||!ts.isObjectLiteralExpression(options))throw Error('Invalid primary window options');
  checkWindowsBackdrop(main, make, options);
  if(matches(options,n=>ts.isPropertyAssignment(n)&&n.name.getText(main)==='useContentSize').length)throw Error('Review Electron inner-size geometry');
  const sizes={};for(const key of ['width','height','minWidth','minHeight']){
    const member=single(options.properties.filter(p=>ts.isPropertyAssignment(p)&&p.name.getText(main)===key),key);
    if(!ts.isNumericLiteral(member.initializer)||!Number.isSafeInteger(+member.initializer.text)||+member.initializer.text<1)throw Error('Invalid primary geometry '+key);
    sizes[key]=+member.initializer.text;
  }
  if(sizes.minWidth>sizes.width||sizes.minHeight>sizes.height)throw Error('Invalid primary geometry');
  const frame=fn(platform,'markDocumentPlatform'),sync=fn(platform,'syncWindowFullscreen');
  // The DOM logic remains in the WebView. Bind only the two Electron inputs
  // (process.platform and a native fullscreen notification) to host values.
  const funcs=platform.statements.filter(ts.isFunctionDeclaration);
  if(funcs.length!==2||!funcs.includes(frame)||!funcs.includes(sync))throw Error('Unreviewed platform preload export');
  const markSource=frame.getText(platform).replace(/^export\s+/,'');
  if(matches(frame,n=>ts.isPropertyAccessExpression(n)&&n.getText(platform)==='process.platform').length!==1)throw Error('Unknown platform marker');
  const mark=javascript('(function(hostPlatform){if(window.top!==window)return;'+markSource.replace('process.platform','hostPlatform')+';markDocumentPlatform();})');
  const [condition,subscribe,...rest]=sync.body.statements;
  requireShape(condition,platform,"if(process.platform!=='darwin'&&process.platform!=='win32')return");
  const subscription=subscribe?.expression;
  if(rest.length||!ts.isCallExpression(subscription)||subscription.expression.getText(platform)!=='ipcRenderer.on'||
    subscription.arguments[0]?.getText(platform)!=='DESKTOP_IPC.windowFullscreen'||!ts.isArrowFunction(subscription.arguments[1]))throw Error('Unknown fullscreen preload subscription');
  const handler=javascript('(function(fullscreen){if(window.top!==window)return;('+subscription.arguments[1].getText(platform)+')(undefined,fullscreen);})');
  const send=single(matches(make,n=>ts.isVariableDeclaration(n)&&n.name.getText(main)==='sendFullscreen'),'fullscreen publisher');
  requireShape(send.initializer,main,'():void=>{if(!window.isDestroyed())window.webContents.send(DESKTOP_IPC.windowFullscreen,window.isFullScreen())}');
  const events=matches(make,n=>ts.isCallExpression(n)&&n.arguments[1]?.getText(main)==='sendFullscreen').map(n=>n.arguments[0].text);
  if(events.join(',')!=='enter-full-screen,leave-full-screen,did-finish-load')throw Error('Unknown native fullscreen transitions');
  const activation=single(matches(main,n=>ts.isBinaryExpression(n)&&n.left.getText(main)==='focusPrimaryWindow'&&ts.isArrowFunction(n.right)),'owner activation').right;
  const tail=activation.body.statements.slice(-3);
  requireShape(tail[0],main,'if(window.isMinimized())window.restore()');
  requireShape(tail[1],main,'window.show()');requireShape(tail[2],main,'window.focus()');
  const rust=[
    'pub(crate) const SIZE:(f64,f64)=('+sizes.width+'.0,'+sizes.height+'.0);',
    'pub(crate) const MIN_SIZE:(f64,f64)=('+sizes.minWidth+'.0,'+sizes.minHeight+'.0);',
  ].join('\n')+'\n'+restartFocus(main);
  const expression=s=>s.replace(/^"use strict";\s*/,'').replace(/;$/,'')+'\n';
  return {rust,sizes,platform:expression(mark),fullscreen:expression(handler)};
}
