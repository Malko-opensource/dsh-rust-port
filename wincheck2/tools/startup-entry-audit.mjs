import ts from 'typescript';
import {createHash} from 'node:crypto';

export const startupEntrySources=['vendor/loader/src/config/utils.ts','vendor/loader/src/config/group.ts','packages/boot/app-boot/src/index.ts','packages/boot/app-boot/src/profile.ts','apps/desktop-host/src/index.ts','vendor/include/src/patch.ts','vendor/include/src/index.ts','packages/boot/app-boot/src/compatibility-preflight.ts'];
export const startupEntryTarget='runtime/src/startup_entry_contract.rs';
const requireShape=x=>{if(!x)throw Error('Unsupported Loader startup entry rule');return x;};
const syntax=node=>{const scanner=ts.createScanner(ts.ScriptTarget.Latest,true,ts.LanguageVariant.Standard,node.getText());const out=[];while(scanner.scan()!==ts.SyntaxKind.EndOfFileToken)out.push(scanner.getTokenText());return out;};
const sig=node=>createHash('sha256').update(JSON.stringify(syntax(node))).digest('hex');
const predicates=new Map([
  ["value=>typeofvalue==='string'",'Text'],["value=>typeofvalue==='boolean'",'Bool'],
  ["value=>typeofvalue==='boolean'||isJsExpr(value)",'Disabled'],['Array.isArray','List'],
  ['value=>Array.isArray(value)||isPlainObject(value)','Inject'],['isPlainObject','Mapping'],
]);
export function startupEntryContract(sources){
  const [util,group,boot,profile,desktop,patch,include,preflight]=startupEntrySources.map(path=>{const f=ts.createSourceFile(path,sources.get(path).toString(),99,true);requireShape(!f.parseDiagnostics.length);return f;});
  const named=(file,name)=>requireShape(file.statements.find(n=>n.name?.text===name));
  const find=(node,reg)=>{const result=[];const visit=n=>{if(reg(n))result.push(n);ts.forEachChild(n,visit)};visit(node);return requireShape(result.length===1)&&result[0];};
  const tokenText=node=>syntax(node).join('');
  const mount=named(boot,'mountRootInclude');
  const root=find(mount,n=>ts.isVariableDeclaration(n)&&n.name.text==='rootInclude').initializer;
  requireShape(root&&ts.isObjectLiteralExpression(root)&&root.properties.length===3);
  const rootFields=new Map(root.properties.map(field=>{
    requireShape(ts.isPropertyAssignment(field)&&ts.isIdentifier(field.name));
    return [field.name.text,field.initializer];
  }));
  const includeId=rootFields.get('id'),includeModule=rootFields.get('name');
  requireShape(includeId&&includeModule&&ts.isStringLiteral(includeId)&&ts.isStringLiteral(includeModule)&&
    rootFields.get('config')?.getText()==='includeConfig');
  const rootCreate=tokenText(mount.body);
  const mountIndex=rootCreate.indexOf('ctx.loader.create(rootInclude)');
  requireShape(mountIndex>0&&rootCreate.indexOf('prepareProfilePatches(')>0&&
    rootCreate.indexOf('prepareProfilePatches(')<mountIndex&&rootCreate.indexOf('bootstrapIncludes.set(ctx,entry)')>mountIndex);
  const bootTry=requireShape(named(boot,'boot').body.statements.find(ts.isTryStatement));
  const flow=bootTry.tryBlock.statements.map(tokenText);
  const ordered=['awaitctx.plugin(Loader)','awaitprepare?.(ctx)',"stage='plugin tree failed to load'",
    'awaitmountRootInclude(ctx,absoluteConfigPath,patches,bareModuleBaseUrl,binName)',
    "awaitctx.get('loader')?.await()", "if(ctx.get('loader')===undefined)returnctx",'awaitauditStartupEntries(ctx,binName)'];
  const positions=ordered.map(step=>flow.indexOf(step));
  requireShape(positions.every((index,i)=>index>=0&&(i===0||index>positions[i-1])));
  const includeRead=find(include,n=>ts.isMethodDeclaration(n)&&n.name.getText()==='_read');
  const init=find(include,n=>ts.isMethodDeclaration(n)&&n.name.getText()==='[Service.init]');
  const initGuard=init.body.statements[0];
  requireShape(ts.isTryStatement(initGuard)&&tokenText(initGuard.tryBlock)==='{awaitthis._read()}'&&
    tokenText(named(include,'isENOENT').body)==="{return(errorasNodeJS.ErrnoException|undefined)?.code==='ENOENT'}");
  const [originalCause,onlyMissing,missingWithoutInitial]=initGuard.catchClause.block.statements;
  requireShape(tokenText(originalCause)==="constcause=errorinstanceofConfigFileError&&error.stage==='read'?error.cause:undefined"&&
    tokenText(onlyMissing)==='if(!isENOENT(cause))throwerror'&&
    ts.isIfStatement(missingWithoutInitial)&&tokenText(missingWithoutInitial.expression)==='!this.config.initial');
  const missingError=missingWithoutInitial.thenStatement.statements[0].expression;
  requireShape(ts.isNewExpression(missingError)&&missingError.expression.text==='Error');
  const missingMessage=missingError.arguments[0];
  requireShape(ts.isTemplateExpression(missingMessage)&&missingMessage.templateSpans.length===1&&
    tokenText(missingMessage.templateSpans[0].expression)==='this.filename'&&missingMessage.templateSpans[0].literal.text==='');
  const config=find(mount,n=>ts.isVariableDeclaration(n)&&n.name.getText()==='includeConfig').initializer;
  requireShape(tokenText(config)==="{path:pathToFileURL(absoluteConfigPath).href,...prepared.length>0?{patches:prepared}:{},}");
  const base=find(bootTry.tryBlock,n=>ts.isBinaryExpression(n)&&n.left.getText()==='ctx.baseUrl');
  requireShape(ts.isBinaryExpression(base.right)&&base.right.operatorToken.kind===ts.SyntaxKind.PlusToken&&
    tokenText(base.right.left)==='pathToFileURL(dirname(absoluteConfigPath)).href'&&ts.isStringLiteral(base.right.right));
  const catcher=bootTry.catchClause.block.statements.map(tokenText);
  requireShape(catcher[0].includes('if(causeinstanceofStartupError){try{cause.composition=captureStartupComposition(ctx)}catch(error)')&&
    catcher[1]==='awaitctx.fiber.dispose()'&&catcher[2].includes('cause.startup={configurationPath:absoluteConfigPath,messages:startupLogs}'));
  const topLevel=find(includeRead,n=>ts.isVariableDeclaration(n)&&n.name.getText()==='message'&&n.initializer&&ts.isStringLiteral(n.initializer)).initializer;
  const entry=find(includeRead,n=>ts.isPropertyAssignment(n)&&n.name.getText()==='message'&&
    ts.isStringLiteral(n.initializer)).initializer;
  const errorClass=named(include,'ConfigFileError');
  const configErrorName=find(errorClass,n=>ts.isPropertyDeclaration(n)&&n.name.getText()==='name').initializer;
  const failedState=find(boot,n=>ts.isVariableDeclaration(n)&&n.name.getText()==='FIBER_FAILED').initializer;
  requireShape(topLevel&&ts.isStringLiteral(topLevel)&&ts.isStringLiteral(entry)&&configErrorName&&
    ts.isStringLiteral(configErrorName)&&errorClass.getText().includes('failed to ${stage} config file ${path}')&&
    failedState&&ts.isAsExpression(failedState)&&ts.isNumericLiteral(failedState.expression)&&
    Number(failedState.expression.text)<=255);
  const prepare=named(preflight,'prepareProfilePatches');
  requireShape(tokenText(prepare.body.statements.at(-1))==='returnrows.length===0?[]:[{insert:rows}]');
  requireShape(tokenText(named(patch,'ensureIds').body)===
    '{for(constentryofentries){if(!entry.id)entry.id=randomId(used)if(entry.group&&Array.isArray(entry.config))ensureIds(entry.config,used)}}');
  requireShape(tokenText(named(patch,'ensureInsertIds').body)===
    '{for(constpatchofpatches??[]){if(patch.insert)ensureIds(patch.insert,used)}}');
  const ctor=find(find(include,n=>ts.isClassDeclaration(n)&&n.name?.text==='Include'),ts.isConstructorDeclaration);
  const ensureCall='ensureInsertIds(config.patches,id=>!!this.store[id])';
  requireShape(ctor.body.statements.some(n=>tokenText(n)===ensureCall));
  const update=find(ctor,n=>ts.isCallExpression(n)&&n.expression.getText()==='ctx.on'&&n.arguments[0]?.text==='internal/update');
  const updateStatements=update.arguments[1].body.statements.map(tokenText);
  requireShape(updateStatements.indexOf(ensureCall)>=0&&updateStatements.indexOf(ensureCall)<updateStatements.indexOf('this._scheduleApply()'));
  const random=named(patch,'randomId'), slice=find(random,n=>ts.isCallExpression(n)&&n.expression.name?.text==='slice');
  const end=Number(slice.arguments[1]?.text);
  requireShape(Number.isSafeInteger(end)&&end>2&&end<=16&&tokenText(random.body)===
    '{letid:stringdo{id=Math.random().toString(16).slice(2,'+end+')}while(used(id))returnid}');
  const fn=named(util,'validateOptions'),ids=find(boot,n=>ts.isVariableDeclaration(n)&&n.name.text==='requiredStartupEntryIds');
  const required=ids.initializer.arguments[0].elements.map(e=>{requireShape(ts.isStringLiteral(e));return e.text;});
  requireShape(ts.isNewExpression(ids.initializer)&&ids.initializer.expression.text==='Set'&&required.length===new Set(required).size);
  const reporter=named(profile,'reportSkippedBundles');
  const loop=reporter.body.statements[0],write=loop?.statement?.statements?.[0]?.expression;
  requireShape(reporter.body.statements.length===1&&ts.isForOfStatement(loop)&&loop.expression.getText()==='profile.skippedBundles'&&
    loop.initializer.declarations[0]?.name?.elements.map(e=>e.name.text).join(',')==='packageName,reason'&&
    loop.statement.statements.length===1&&write?.expression.getText()==='process.stderr.write'&&write.arguments.length===1);
  const line=write.arguments[0];
  requireShape(ts.isTemplateExpression(line)&&line.head.text===''&&line.templateSpans.map(s=>s.expression.getText()).join('|')==='binName|JSON.stringify(packageName)|reason');
  const report=find(desktop,n=>ts.isCallExpression(n)&&n.expression.getText()==='reportSkippedBundles');
  const load=find(desktop,n=>ts.isCallExpression(n)&&n.expression.getText()==='loadProfileDirectory');
  const run=find(desktop,n=>ts.isCallExpression(n)&&n.expression.getText()==='runProfile');
  requireShape(ts.isStringLiteral(report.arguments[0])&&load.end<report.getStart()&&report.end<run.getStart()&&
    ts.isStringLiteral(load.arguments[0])&&load.arguments[0].text===report.arguments[0].text&&
    ts.isVariableDeclaration(load.parent)&&ts.isExpressionStatement(report.parent)&&ts.isVariableDeclaration(run.parent)&&
    load.parent.parent.parent.parent===report.parent.parent&&run.parent.parent.parent.parent===report.parent.parent&&
    load.parent.name.text===report.arguments[1].text);
  const messages=[report.arguments[0].text,...line.templateSpans.map(s=>s.literal.text)];
  const statements=fn.body.statements,ops=[];
  function check(call,when){
    requireShape(ts.isCallExpression(call)&&call.expression.text==='check');
    const [k,e,v,r]=call.arguments;requireShape(ts.isStringLiteral(k)&&ts.isStringLiteral(e)&&(!r||r.kind===ts.SyntaxKind.TrueKeyword)&&call.arguments.length===(r?4:3));
    const pred=requireShape(predicates.get(syntax(v).join('')));
    ops.push('    Rule::Field { key: '+JSON.stringify(k.text)+', expected: '+JSON.stringify(e.text)+', predicate: Predicate::'+pred+', required: '+!!r+', group_only: '+when+' },');
  }
  for(const s of statements.slice(3,-2)){
    if(ts.isExpressionStatement(s)){check(s.expression,false);continue;}
    requireShape(ts.isIfStatement(s)&&!s.elseStatement);
    const cond=syntax(s.expression).join('');
    if(cond==='options.group===true'){requireShape(ts.isExpressionStatement(s.thenStatement));check(s.thenStatement.expression,true);}
    else if(cond==='Array.isArray(options.inject)')ops.push('    Rule::InjectElements,');
    else if(cond==='isPlainObject(options.isolate)')ops.push('    Rule::IsolateValues,');
    else throw Error('Unsupported Loader option rule '+cond);
  }
  const bodies=[named(util,'isJsExpr'),named(util,'isPlainObject'),named(util,'formatIssue'),named(util,'formatIssues'),named(util,'EntryValidationError'),
    ...statements.slice(0,3),...statements.slice(-2),...statements.filter(n=>ts.isIfStatement(n)&&ts.isBlock(n.thenStatement)&&!syntax(n.expression).includes('deep')),
    named(boot,'activeGroups'),named(boot,'rejectedOptions'),named(boot,'activationDiagnostic'),named(boot,'inactiveDiagnostic'),named(boot,'startupDiagnostic'),
    named(boot,'auditStartupEntries'),find(group,n=>ts.isMethodDeclaration(n)&&n.name.text==='create'),find(group,n=>ts.isMethodDeclaration(n)&&n.name.text==='update')];
  const hash=createHash('sha256').update(bodies.map(sig).join('\\n')).digest('hex');
  if(hash!=='78bdf41b3d4453830133654c5d3e7bb3251997464385d2d93121f88fde316b85')throw Error('Unmapped loader diagnostic or group admission semantics '+hash);
  return ['// Generated from Loader validation and app-boot startup policy.',
    'pub(crate) const INSERT_ID_DIGITS: usize = '+(end-2)+';',
    ...Object.entries({ROOT_ID:includeId.text,ROOT_MODULE:includeModule.text,ROOT_TOP_LEVEL:topLevel.text,
      ROOT_ENTRY_OBJECT:entry.text,ROOT_CONFIG_ERROR:configErrorName.text,ROOT_MISSING:missingMessage.head.text,ROOT_BASE_SUFFIX:base.right.right.text})
      .map(([name,value])=>'pub(super) const '+name+': &str = '+JSON.stringify(value)+';'),
    'pub(super) const ROOT_FAILED_STATE: u8 = '+failedState.expression.text+';',
    'pub(super) const RULES: &[Rule] = &[',...ops,'];','pub(super) const REQUIRED: &[&str] = &[',...required.map(id=>'    '+JSON.stringify(id)+','),'];',
    'pub(super) const SKIPPED: [&str; 4] = ['+messages.map(s=>JSON.stringify(s)).join(', ')+'];',''].join('\n');
}
