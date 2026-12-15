import ts from 'typescript';

const methods=new Set(['some','every','find','findLast','filter','map']);
const plain=name=>typeof name==='string'&&/^[A-Za-z_][A-Za-z0-9_]*$/.test(name);
const inherited=new Set([Array,Object,Number,String,Boolean].flatMap(t=>Object.getOwnPropertyNames(t.prototype)));
const units=text=>'&['+[...text].map(v=>v.charCodeAt(0)).join(', ')+']';

function receiverBinding(node,checker){
  const fields=[];
  while(ts.isPropertyAccessExpression(node)){
    if(node.questionDotToken||node.flags&ts.NodeFlags.OptionalChain||!plain(node.name.text)||inherited.has(node.name.text))return;
    fields.unshift(node.name.text);
    node=node.expression;
  }
  if(!ts.isIdentifier(node)||!plain(node.text))return;
  const d=checker.getSymbolAtLocation(node)?.valueDeclaration;
  if(!d||!ts.isParameter(d)&&!ts.isVariableDeclaration(d)&&!ts.isBindingElement(d)||
     !ts.isIdentifier(d.name)||d.name.text!==node.text||d.getSourceFile()!==node.getSourceFile()||d.pos>=node.pos)return;
  // A binding read inside its own initializer may still be uninitialized.
  for(let p=node.parent;p;p=p.parent){
    if(p===d||ts.isVariableDeclaration(p)&&p.name.pos<=d.pos&&d.end<=p.name.end)return;
  }
  return {root:node.text,declaration:d,fields};
}

function loop(method,callback){
  const call=callback+'(Some(item))?',reverse=method==='findLast'?'.rev()':'';
  if(method==='map'||method==='filter'){
    const add=method==='map'?'result.push('+call+');':'if '+call+' { result.push(item); }';
    return ['let mut result = Vec::new();','for item in iterator { '+add+' }','Ok(result)'];
  }
  const find=method.startsWith('find'),every=method==='every';
  return ['for item in iterator'+reverse+' { if '+(every?'!':'')+call+' { return Ok('+
    (find?'Some(item)':String(!every))+'); } }','Ok('+(find?'None':String(every))+')'];
}

function resultType(method){
  return {some:'bool',every:'bool',filter:"Vec<JsonRef<'a>>",map:'Vec<bool>',find:"Option<JsonRef<'a>>",findLast:"Option<JsonRef<'a>>"}[method];
}

function argumentCode({root,fields}){
  let current='p_'+root;
  for(const field of fields)current='crate::native_predicates::required_field('+current+', "'+field+'", '+units(field)+')?';
  return current;
}

export function lowerArrayConsumer(info,fn,predicate,checker) {
  const file=info.file,call=fn.parent,access=call.expression;
  if(call.arguments.length!==1||call.arguments[0]!==fn||call.questionDotToken||call.flags&ts.NodeFlags.OptionalChain||
    !ts.isPropertyAccessExpression(access)||access.questionDotToken||!methods.has(access.name.text))return;
  const receiver=receiverBinding(access.expression,checker);
  if(!receiver)return;
  const {root,fields,declaration}=receiver,method=access.name.text,start=call.getStart(file);
  const nameAt='linked_array_at_'+start;
  if(info.moduleNames.has(nameAt))return;
  let owner=call.parent;
  while(owner&&!ts.isFunctionLike(owner))owner=owner.parent;
  const top=info.nodes.find(n=>n.node===owner);
  const body=owner?.body;
  const direct=top&&plain(top.name)&&body&&owner.parameters.length===1&&owner.parameters[0]===declaration&&
    !declaration.initializer&&!declaration.dotDotDotToken&&!declaration.questionToken&&!declaration.modifiers&&
    !owner.asteriskToken&&!owner.modifiers?.some(m=>m.kind!==ts.SyntaxKind.ExportKeyword)&&
    (body===call||ts.isBlock(body)&&body.statements.length===1&&ts.isReturnStatement(body.statements[0])&&body.statements[0].expression===call);
  const name=direct?top.name:nameAt,exported=!!direct&&top.exported,callback='f_'+predicate.result.lowered.name;
  const input='p_'+root,lines=[],current=argumentCode(receiver);
  const qualified=[root,...fields,method].join('.');
  lines.push('let iterator = crate::linked_array_consumers::items('+current+', "'+method+'", "'+qualified+'")?;',...loop(method,callback));
  const rust=(exported?'pub ':'pub(crate) ')+'fn f_'+name+"<'a>("+input+": Option<JsonRef<'a>>) -> Result<"+resultType(method)+
    ', crate::linked_array_consumers::ArrayCallError> {\n'+lines.map(s=>'    '+s).join('\n')+'\n}';
  return {kind:direct?'declaration':'expression',start:direct?owner.getStart(file):start,end:direct?owner.end:call.end,
    owner:top?.name??owner?.name?.getText(file)??null,captures:direct?[]:[{name:root,type:'json|undefined',start:declaration.getStart(file)}],
    arrayCall:{method,start,end:call.end,receiver:[root,...fields],callback:predicate.result.lowered.name},
    result:{lowered:{name,exported,params:[{name:root,type:'json|undefined'}],type:'array-call:'+method,
      code:rust,patterns:[],domain:'original lexical receiver evaluated at this call; JSON.parse data or undefined, dense arrays with unmodified standard prototypes'},
      linked:[],patterns:new Map()}};
}

export function linkArrayCallers(modules,graph,eligible,sources,{allowed,checkerFor,moduleId}){
  const generated=new Map();
  for(const [path,module] of modules)for(const fn of module.functions){
    if(fn.kind!=='declaration'||!fn.exported||!fn.arrayCall||graph.known.has(path+'\0'+fn.name))continue;
    const i=graph.info(path);
    if(i.writes.has('*')||i.writes.has(fn.name)||i.exports.get(fn.name)?.local!==fn.name)continue;
    const owner={path,name:fn.name,kind:'array-consumer',method:fn.arrayCall.method,
      rust:'crate::linked_functions::'+moduleId(path)+'::f_'+fn.name};
    graph.remember(path,fn.name,owner);
    generated.set(path,owner);
  }
  if(!generated.size)return;
  for(const path of eligible.keys()){
    if(!sources.has(path)||!allowed(path))continue;
    const info=graph.info(path),bindings=[];
    for(const b of info.imports){
      if(!b.namespace&&b.dest&&info.locals.get(b.local)===b){
        const item=graph.resolve(b.dest,b.name);
        if(item?.kind==='array-consumer')bindings.push([b.node,item,graph.evidence(b.dest,b.name,b.spec)]);
      }
    }
    for(const node of info.nodes){
      const owner=graph.known.get(path+'\0'+node.name);
      if(owner?.kind==='array-consumer')bindings.push([info.locals.get(node.name).decl.name,owner,[]]);
    }
    if(!bindings.length||info.writes.has('*'))continue;
    const checker=checkerFor(path,info.file);
    const symbols=new Map(bindings.map(([node,...detail])=>[checker.getSymbolAtLocation(node),detail]));
    const module=modules.get(path)??{whole:false,dependencies:[],functions:[],code:'#![allow(non_snake_case, dead_code)]\n'};
    const extra=[];
    function visit(node){
      if(ts.isTypeNode(node))return;
      if(ts.isCallExpression(node)&&ts.isIdentifier(node.expression)&&!node.questionDotToken&&node.arguments.length===1){
        const detail=symbols.get(checker.getSymbolAtLocation(node.expression));
        const start=node.getStart(info.file),name='linked_array_caller_at_'+start;
        if(detail&&!info.moduleNames.has(name)&&!module.functions.some(f=>f.start<node.end&&start<(f.end??f.start+1))){
          const slot=receiverBinding(node.arguments[0],checker);
          if(slot){
            const [owner,buildSpecifiers]=detail,method=owner.method,access=argumentCode(slot),type=resultType(method).replaceAll('JsonRef','crate::wire_json::JsonRef');
            extra.push("pub(crate) fn f_"+name+"<'a>(p_"+slot.root+": Option<crate::wire_json::JsonRef<'a>>) -> Result<"+type+
              ', crate::linked_array_consumers::ArrayCallError> {\n    '+owner.rust+'('+access+')\n}');
            module.functions.push({name,exported:false,params:[{name:slot.root,type:'json|undefined'}],type:'array-call:'+method,
              start,end:node.end,kind:'expression',owner:node.expression.text,captures:[{name:slot.root,type:'json|undefined',start:slot.declaration.getStart(info.file)}],
              arrayConsumer:{argument:[slot.root,...slot.fields],path:owner.path,name:owner.name},
              domain:'call of the original stable function after module initialization, with JSON.parse data or undefined and unmodified standard prototypes',
              dependencies:[{path:owner.path,name:owner.name,kind:'function',rust:owner.rust,...(buildSpecifiers.length&&{buildSpecifiers})}]});
            if(!module.dependencies.includes(owner.path))module.dependencies.push(owner.path);
          }
        }
      }
      ts.forEachChild(node,visit);
    }
    visit(info.file);
    if(extra.length){module.code+='\n'+extra.join('\n\n')+'\n';modules.set(path,module);}
  }
}
