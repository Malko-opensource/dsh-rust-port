import ts from 'typescript';

export const settingsOwner='packages/settings/settings/src/index.ts';
export const settingsRedaction='packages/settings/settings/src/redact.ts';
export const projectionOwner='packages/client/modules/src/config-projection.ts';

function requireRule(value, label) {
  if(!value)throw Error('Unmapped settings form contract: '+label);
  return value;
}
function tree(sources,path) {
  const f=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  requireRule(!f.parseDiagnostics.length,path);
  return f;
}
function fn(file,name) {
  return requireRule(file.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name?.text===name),name);
}
function find(node,predicate) {
  if(predicate(node))return node;
  return ts.forEachChild(node,child=>find(child,predicate));
}
// Extract the semantics-bearing dispatch from both owners. Keep independent
// switches: publication compacts arrays, whereas the settings wire keeps indexes.
function dispatch(file,name,target) {
  const body=fn(file,name).body;
  const sw=requireRule(find(body,ts.isSwitchStatement),name+' switch');
  requireRule(sw.expression.getText()==='node.type','schema discriminator');
  const handlers={object:'Object',dict:'Dict',array:'Array',union:'Sequence',intersect:'Sequence',transform:'Inner'};
  let labels=[],fallback=false;
  const cases=[];
  for(const c of sw.caseBlock.clauses){
    if(ts.isDefaultClause(c)){
      requireRule(!labels.length && c.statements.length===1 && c.statements[0].expression?.getText()==='value','schema fallback');
      fallback=true;continue;
    }
    requireRule(ts.isStringLiteral(c.expression)&&Object.hasOwn(handlers,c.expression.text),'schema case');
    labels.push(c.expression.text);
    if(!c.statements.length)continue;
    const kind=handlers[labels[0]],code=c.statements.map(s=>s.getText()).join('\n');
    requireRule(labels.every(x=>handlers[x]===kind),'schema fall-through');
    const token={Object:"Object.entries(",Dict:"Object.entries(",Array:".map(",Sequence:".reduce",Inner:name+'('}[kind];
    requireRule(code.includes(token),'schema '+kind);
    if(kind==='Array')requireRule(code.includes('.filter(')===(name==='stripSecrets'),'array publication policy');
    cases.push('        '+labels.map(x=>JSON.stringify(x)).join(' | ')+' => Shape::'+kind+',');
    labels=[];
  }
  requireRule(fallback&&!labels.length&&cases.length===5,'schema cases');
  return 'fn '+target+'(kind: &str) -> Shape {\n    match kind {\n'+cases.join('\n')+'\n        _ => Shape::Leaf,\n    }\n}\n';
}

export function settingsFormContract(sources){
  const forms=tree(sources,settingsOwner),redact=tree(sources,settingsRedaction),publish=tree(sources,projectionOwner);
  const checks=[['walk',redact],['stripSecrets',publish]].map(([name,f])=>{
    const node=find(fn(f,name).body,n=>ts.isBinaryExpression(n)&&n.operatorToken.kind===ts.SyntaxKind.EqualsEqualsEqualsToken&&n.left.name?.text==='role');
    return requireRule(node&&ts.isStringLiteral(node.right)&&node.right.text,'secret role');
  });
  requireRule(checks[0]===checks[1],'consistent role');
  const op=fn(forms,'applyPathOp'), errors=[];
  function visit(n){
    if(ts.isNewExpression(n)&&n.expression.getText()==='TypeError')errors.push(n.arguments[0]);
    ts.forEachChild(n,visit);
  }
  visit(op);
  const [index,root]=errors;
  requireRule(errors.length===2&&ts.isTemplateExpression(index)&&index.templateSpans.length===1
    && index.templateSpans[0].expression.getText()==='head' && ts.isStringLiteral(root),'edit failures');
  requireRule(op.getText().includes('/^(0|[1-9][0-9]*)$/'),'canonical array index');
  const owner=requireRule(forms.statements.find(n=>ts.isClassDeclaration(n)&&n.name.text==='SettingsForms'),'forms owner');
  const write=requireRule(owner.members.find(n=>n.name?.text==='write'),'write');
  function failure(name,expression,tag) {
    const msg=requireRule(find(write,n=>ts.isTemplateExpression(n)&&n.head.text.startsWith(tag)
      && n.templateSpans.length===1 && n.templateSpans[0].expression.getText()===expression
      && (name!=='no_live_fields'||n.templateSpans[0].literal.text.includes('no volatile fields'))),name);
    return 'fn '+name+'(field: &str) -> String { format!('+JSON.stringify(msg.head.text+'{}'+msg.templateSpans[0].literal.text)+', field) }';
  }
  return ['// Generated from the settings and module publication contracts.',
      failure('no_live_fields','ns','Plugin entry'),
      failure('field_error',"path.join('.')",'Config field'),
      'const SECRET_ROLE: &str = '+JSON.stringify(checks[0])+';',
      'pub(super) const ROOT_ERROR: &str = '+JSON.stringify(root.text)+';',
      'pub(super) fn index_error(key: &str) -> String { format!('+JSON.stringify(index.head.text+'{}'+index.templateSpans[0].literal.text)+',key) }',
      dispatch(redact,'walk','form_shape'),dispatch(publish,'stripSecrets','module_shape')].join('\n');
}
