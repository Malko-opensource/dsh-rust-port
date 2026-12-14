import ts from 'typescript';

export const presentationPath='apps/desktop/src/update-presentation.ts';
const ipcPath='apps/desktop/src/ipc.ts';
const coordinatorPath='apps/desktop/src/update-coordinator.ts';
const mainPath='apps/desktop/src/main.ts';

const variant=s=>s.split('-').map(part=>part[0].toUpperCase()+part.slice(1)).join('');
function requireRule(ok,where){if(!ok)throw Error('Unmapped desktop update '+where);}
function parse(path,source) {
  const tree=ts.createSourceFile(path,source.toString(),ts.ScriptTarget.Latest,true);
  requireRule(!tree.parseDiagnostics.length,path);
  return tree;
}
function normalized(node) {
  const children=[];
  ts.forEachChild(node,child=>{children.push(normalized(child));});
  return node.kind + '(' + (children.length ? children.join(',') : JSON.stringify(node.text??node.getText())) + ')';
}
function statement(text) { return normalized(parse('shape.ts',text).statements[0]); }
function hasStatement(tree,text) {
  const shape=statement(text);
  let found=false;
  function visit(node){if(ts.isStatement(node)&&normalized(node)===shape)found=true;else ts.forEachChild(node,visit);}
  visit(tree);
  requireRule(found,text.slice(0,70));
}
function literals(type) {
  requireRule(ts.isUnionTypeNode(type)&&type.types.every(n=>ts.isLiteralTypeNode(n)&&ts.isStringLiteral(n.literal)),'string domain');
  return type.types.map(n=>n.literal.text);
}
function rustEnum(name,values) {
  requireRule(values.every(v=>/^[a-z]+(-[a-z]+)*$/.test(v))&&new Set(values).size===values.length,name);
  return '#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]\n#[serde(rename_all = "kebab-case")]\npub enum '+name+' {\n'
    +values.map(v=>'    '+variant(v)+',').join('\n')+'\n}\n';
}
function arms(values,from,to,prefix='') {
  return values.map(v=>'            '+from+'::'+variant(v)+' => '+to+'::'+variant(prefix+v)+',').join('\n');
}
export function desktopUpdatePresentation(sources) {
  const ipc=parse(ipcPath,sources.get(ipcPath)),source=parse(presentationPath,sources.get(presentationPath));
  const coordinator=parse(coordinatorPath,sources.get(coordinatorPath)),main=parse(mainPath,sources.get(mainPath));
  const state=ipc.statements.find(n=>ts.isInterfaceDeclaration(n)&&n.name.text==='DesktopUpdateState');
  const member=name=>state.members.find(n=>n.name.text===name).type;
  const alias=name=>ipc.statements.find(n=>ts.isTypeAliasDeclaration(n)&&n.name.text===name).type;
  const domains={Phase:literals(member('phase')),Operation:literals(member('failedOperation')),
    Preparation:literals(alias(member('preparationFailure').typeName.text)),DownloadFailure:literals(member('downloadFailure')),
    FailureKind:literals(alias('DesktopUpdateFailureKind'))};
  const functions=new Map(source.statements.filter(ts.isFunctionDeclaration).map(n=>[n.name.text,[...n.body.statements]]));
  const [select,table,last,...more]=functions.get('desktopUpdateErrorSummary');
  requireRule(!more.length&&normalized(select)===statement('const kind = desktopUpdateFailureKind(state)')
    &&normalized(last)===statement('return summaries[kind]'),'localized summary');
  const fields=table.declarationList.declarations[0];
  requireRule(fields.name.text==='summaries'&&ts.isObjectLiteralExpression(fields.initializer),'summary table');
  const messages=new Map(fields.initializer.properties.map(p=>{
    requireRule(ts.isPropertyAssignment(p)&&ts.isPropertyAccessExpression(p.initializer)&&p.initializer.expression.getText()==='messages','locale accessor');
    return [p.name.text,p.initializer.name.text];
  }));
  requireRule(messages.size===domains.FailureKind.length&&domains.FailureKind.every(key=>messages.has(key)),'incomplete locale map');
  const network=source.statements.flatMap(n=>ts.isVariableStatement(n)?[...n.declarationList.declarations]:[]).find(d=>d.name.text==='NETWORK_FAILURE')?.initializer;
  const match=/^\/\\b\(\?:([A-Z_]+(?:\|[A-Z_]+)*)\)\\b\/u$/.exec(network?.getText());
  requireRule(match,'network pattern');
  const guards=new Map([
    ["if (state.failedOperation === 'configuration') return 'configuration'",'    if state.failed_operation == Some(Operation::Configuration) { return FailureKind::Configuration; }'],
    ["if (state.failedOperation === 'install' && state.preparationFailure !== undefined) return state.preparationFailure",
      '    if let (Some(Operation::Install), Some(cause)) = (state.failed_operation, state.preparation_failure) {\n        return match cause {\n'+arms(domains.Preparation,'Preparation','FailureKind')+'\n        };\n    }'],
  ].map(([key,val])=>[statement(key),val]));
  const tick=String.fromCharCode(96),hole='$'+'{';
  guards.set(statement("if (state.failedOperation === 'download' && state.downloadFailure !== undefined) return "+tick+'download-'+hole+'state.downloadFailure}'+tick),
    '    if let (Some(Operation::Download), Some(cause)) = (state.failed_operation, state.download_failure) {\n        return match cause {\n'+arms(domains.DownloadFailure,'DownloadFailure','FailureKind','download-')+'\n        };\n    }');
  const steps=functions.get('desktopUpdateFailureKind').map(normalized);
  const tail=steps.pop(),fallback=steps.pop();
  requireRule(steps.length===guards.size&&new Set(steps).size===guards.size&&steps.every(s=>guards.has(s))
    &&fallback===statement("const operation = state.failedOperation ?? 'install'")
    &&tail===statement("return NETWORK_FAILURE.test(state.message ?? '') ? "+tick+hole+'operation}-network'+tick+' : operation'),'failure classifier');
  const project=functions.get('presentDesktopUpdate');
  requireRule(project.length===1&&normalized(project[0])===statement("return {phase:state.phase,...(state.version===undefined?{}:{version:state.version}),...(state.percent===undefined?{}:{percent:Math.floor(state.percent)}),...(state.phase==='error'?{failure:desktopUpdateFailureKind(state)}:{})}"),'presentation fields');
  const owner=coordinator.statements.find(n=>ts.isClassDeclaration(n)&&n.name?.text==='DesktopUpdateCoordinator');
  const initial=owner?.members.find(n=>n.name?.text==='current')?.initializer;
  requireRule(initial&&ts.isObjectLiteralExpression(initial)&&initial.properties.length===1&&initial.properties[0].name.text==='phase'
    &&ts.isStringLiteral(initial.properties[0].initializer),'initial state');
  const suspension=owner.members.find(n=>n.name?.text==='suspendConfiguration');
  hasStatement(suspension,"this.setState({phase:'error',failedOperation:'configuration',message:detail})");
  hasStatement(main,"if(initialChannel.kind==='error') updates.suspendConfiguration(initialChannel.error.path)");
  hasStatement(main,"const updatePresentation = (state: DesktopUpdateState) => ({...presentDesktopUpdate(state),...(channelState?.error===undefined?{}:{configurationError:channelState.error})})");
  hasStatement(main,"ipcMain.handle(DESKTOP_IPC.updatesStatus,(event)=>{assertProductSender(event);return updatePresentation(updates.state)})");
  const operations=domains.Operation.filter(v=>v!=='configuration');
  return '// Generated from the desktop updater, IPC types and presentation functions.\n'
    +'use crate::desktop_locale::DesktopMessages;\nuse std::sync::LazyLock;\n'
    +Object.entries(domains).map(([name,values])=>rustEnum(name,values)).join('\n')
    +'#[derive(Debug, serde::Deserialize)]\n#[serde(rename_all="camelCase")]\npub struct UpdateState {\n    pub phase: Phase,\n    pub version: Option<String>,\n    pub percent: Option<f64>,\n    pub message: Option<String>,\n    pub failed_operation: Option<Operation>,\n    pub preparation_failure: Option<Preparation>,\n    pub download_failure: Option<DownloadFailure>,\n}\n'
    +'impl UpdateState {\n    pub fn startup(configuration_problem: bool) -> Self {\n        Self { phase: if configuration_problem { Phase::Error } else { Phase::'+variant(initial.properties[0].initializer.text)+' }, failed_operation: configuration_problem.then_some(Operation::Configuration), version: None, percent: None, message: None, preparation_failure: None, download_failure: None }\n    }\n}\n'
    +'static NETWORK: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"(?-u:\\b)(?:'+match[1]+')(?-u:\\b)").expect("source network codes"));\n'
    +'pub fn failure_kind(state: &UpdateState) -> FailureKind {\n'+steps.map(key=>guards.get(key)).join('\n')+'\n'
    +'    let network = NETWORK.is_match(state.message.as_deref().unwrap_or_default());\n    match (state.failed_operation.unwrap_or(Operation::Install), network) {\n'
    +operations.flatMap(op=>[false,true].map(network=>'        (Operation::'+variant(op)+', '+network+') => FailureKind::'+variant(op+(network?'-network':''))+',')).join('\n')
    +'\n        (Operation::Configuration, _) => FailureKind::Configuration,\n    }\n}\n'
    +'pub fn error_summary(state: &UpdateState, messages: &DesktopMessages) -> &\'static str {\n    match failure_kind(state) {\n'
    +[...messages].map(([kind,msg])=>'        FailureKind::'+variant(kind)+' => messages.'+msg+',').join('\n')+'\n    }\n}\n'
    +'pub fn presentation(state: &UpdateState, configuration_error: Option<&str>) -> serde_json::Value {\n    let mut value = serde_json::json!({"phase":state.phase});\n    if let Some(version) = &state.version { value["version"] = version.as_str().into(); }\n    if let Some(percent) = state.percent { value["percent"] = percent.floor().into(); }\n    if state.phase == Phase::Error { value["failure"] = serde_json::json!(failure_kind(state)); }\n    if let Some(error) = configuration_error { value["configurationError"] = error.into(); }\n    value\n}\n';
}
