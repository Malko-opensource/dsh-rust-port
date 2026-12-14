import ts from 'typescript';
import {programFor} from './remote-errors.mjs';
import {linkedOwners} from './linked-scalar-owners.mjs';
import {wireModuleId} from './wire-catalog.mjs';
import {rustString} from './contracts.mjs';

export const harnessPath = 'packages/util/error/src/index.ts';
const prefix = '/pinned-port/';
const unsupported = Symbol('unsupported error constructor');
function requireShape(ok) { if (!ok) throw unsupported; }
const flagged = (node, flag) => node.modifiers?.some(m => m.kind === flag);
const exported = node => flagged(node, ts.SyntaxKind.ExportKeyword);
const simple = name => ts.isIdentifier(name) && /^[A-Za-z_][A-Za-z0-9_]*$/.test(name.text);
const lit = value => ({text:value});

function intrinsic(checker, program, expression, name) {
  const symbol = checker.getSymbolAtLocation(expression);
  return symbol?.name === name && symbol.declarations?.length && symbol.declarations.every(d=>program.isSourceFileDefaultLibrary(d.getSourceFile()));
}
function origin(checker, expression) {
  const symbol = checker.getSymbolAtLocation(expression);
  return symbol && (symbol.flags & ts.SymbolFlags.Alias ? checker.getAliasedSymbol(symbol) : symbol);
}
function stringValue(type) {
  if (type.flags & ts.TypeFlags.StringLike) return true;
  if (type.isUnion()) return type.types.every(stringValue);
  return type.isIntersection() && type.types.some(stringValue);
}
function parameters(ctor, checker, program) {
  requireShape(ctor && ctor.body && !ctor.typeParameters);
  return ctor.parameters.map(p => {
    requireShape(simple(p.name) && p.type && !p.initializer && !p.dotDotDotToken && !ts.getDecorators(p)?.length);
    if (ts.isTypeReferenceNode(p.type) && intrinsic(checker,program,p.type.typeName,'ErrorOptions')) {
      return {name:p.name.text, kind:'options',optional:!!p.questionToken};
    }
    requireShape(!p.questionToken);
    const type = checker.getTypeFromTypeNode(p.type);
    requireShape(stringValue(type));
    const values = type.isUnion() ? type.types : [type];
    const choices = values.every(t=>t.isStringLiteral()) ? values.map(t=>t.value) : undefined;
    return {name:p.name.text,kind:'string',choices};
  });
}

function readClass(node, checker, program) {
  requireShape(node.name && simple(node.name) && !node.typeParameters && !ts.getDecorators(node)?.length);
  const clauses = node.heritageClauses?.filter(c=>c.token===ts.SyntaxKind.ExtendsKeyword);
  requireShape(clauses?.length===1 && clauses[0].types.length===1);
  const base = clauses[0].types[0].expression;
  requireShape(simple(base));
  const symbol = origin(checker,base);
  const builtin=intrinsic(checker,program,base,'Error');
  const parent=symbol?.declarations?.length===1 && symbol.declarations[0];
  requireShape(builtin || parent && ts.isClassDeclaration(parent) && parent.name &&
    exported(parent) && !flagged(parent,ts.SyntaxKind.DefaultKeyword) &&
    (parent.getSourceFile()!==node.getSourceFile() || parent.end<=node.pos));
  const baseOwner=builtin?undefined:parent.getSourceFile().fileName.slice(prefix.length);
  const constructors = node.members.filter(ts.isConstructorDeclaration);
  requireShape(constructors.length===1);
  for (const member of node.members) {
    requireShape(!ts.getDecorators(member)?.length && (ts.isConstructorDeclaration(member) ||
      ts.isPropertyDeclaration(member) && !flagged(member,ts.SyntaxKind.StaticKeyword) && simple(member.name)));
  }
  const args = parameters(constructors[0], checker, program);
  requireShape(args.filter(a=>a.kind==='options').length<=1);

  // Read emitted class fields so parameter properties and ES2022 own-property order
  // follow the pinned TS compiler, including an explicit field with value undefined.
  const js = ts.transpileModule(node.getText(),{compilerOptions:{
    target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext,useDefineForClassFields:true,
  }}).outputText;
  const tree = ts.createSourceFile('ctor.js',js,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  const clazz = tree.statements.find(ts.isClassDeclaration);
  requireShape(clazz && !tree.parseDiagnostics.length);
  const ctor = clazz.members.find(ts.isConstructorDeclaration);
  const statements = ctor.body.statements;
  const first = statements[0];
  requireShape(first && ts.isExpressionStatement(first) && ts.isCallExpression(first.expression) &&
    first.expression.expression.kind===ts.SyntaxKind.SuperKeyword);

  function value(n) {
    if (!n) return {undefined:true};
    if (ts.isStringLiteralLike(n)) return lit(n.text);
    if (ts.isIdentifier(n)) {
      const index = args.findIndex(a=>a.name===n.text);
      requireShape(index>=0);
      return {arg:index};
    }
    if (ts.isTemplateExpression(n)) {
      const parts = [lit(n.head.text)];
      for (const span of n.templateSpans) parts.push(value(span.expression),lit(span.literal.text));
      return {parts};
    }
    requireShape(ts.isPropertyAccessExpression(n) && n.name.text==='name' &&
      ts.isMetaProperty(n.expression) && n.expression.keywordToken===ts.SyntaxKind.NewKeyword &&
      n.expression.name.text==='target');
    return {target:true};
  }
  const own=[];
  for (const field of clazz.members.filter(ts.isPropertyDeclaration)) own.push([field.name.text,value(field.initializer)]);
  for (const s of statements.slice(1)) {
    requireShape(ts.isExpressionStatement(s) && ts.isBinaryExpression(s.expression));
    const e = s.expression;
    requireShape(e.operatorToken.kind===ts.SyntaxKind.EqualsToken && ts.isPropertyAccessExpression(e.left) &&
      e.left.expression.kind===ts.SyntaxKind.ThisKeyword && simple(e.left.name));
    own.push([e.left.name.text,value(e.right)]);
  }
  requireShape(own.every(([key])=>!['__proto__','cause','message','stack','constructor','toString'].includes(key)));
  return {name:node.name.text,args,base:builtin?'Error':parent.name.text,baseOwner,parentNode:builtin?undefined:parent,superArgs:first.expression.arguments.map(value),own};
}

function implicitError(node,checker,program,seen=new Set()) {
  requireShape(node.name && simple(node.name) && !node.typeParameters && !ts.getDecorators(node)?.length && !flagged(node,ts.SyntaxKind.DeclareKeyword) && !seen.has(node));
  const clauses=node.heritageClauses;
  requireShape(clauses?.length===1 && clauses[0].token===ts.SyntaxKind.ExtendsKeyword && clauses[0].types.length===1);
  const ref=clauses[0].types[0], base=ref.expression;
  requireShape(simple(base) && !ref.typeArguments);
  let parents=[], fields=new Map();
  if (!intrinsic(checker,program,base,'Error')) {
    const declarations=origin(checker,base)?.declarations;
    requireShape(declarations?.length===1 && declarations[0].getSourceFile()===node.getSourceFile() && ts.isClassDeclaration(declarations[0]) && declarations[0].end<=node.pos);
    const parent=implicitError(declarations[0],checker,program,new Set([...seen,node]));
    parents=[...parent.parents,parent.name];
    fields=new Map(parent.fields);
  }
  for(const field of node.members) {
    requireShape(ts.isPropertyDeclaration(field) && simple(field.name) && !ts.getDecorators(field)?.length &&
      !field.modifiers?.some(m=>![ts.SyntaxKind.OverrideKeyword,ts.SyntaxKind.ReadonlyKeyword,ts.SyntaxKind.PublicKeyword].includes(m.kind)) &&
      !['__proto__','stack','message','toString','cause','constructor'].includes(field.name.text));
    requireShape(field.initializer && ts.isStringLiteralLike(field.initializer));
    fields.set(field.name.text,lit(field.initializer.text));
  }
  return {name:node.name.text,base:'Error',parents,implicit:true,fields:[...fields],args:[
    {name:'message',kind:'string',optional:true},{name:'options',kind:'options',optional:true}]};
}

function materialize(model, baseModel) {
  const fields=new Map();
  let message, cause;
  function apply(current, args) {
    function bind(v) {
      if (v.target) return lit(model.name);
      if ('arg' in v) return args[v.arg];
      if (v.parts) return {parts:v.parts.map(bind)};
      return v;
    }
    const parentArgs=current.superArgs.map(bind);
    if (current.parentNode) {
      const parent=baseModel(current.parentNode);
      requireShape(parentArgs.length<=parent.args.length &&
        parent.args.slice(parentArgs.length).every(a=>a.optional));
      apply(parent,parentArgs);
    } else {
      requireShape(parentArgs.length>=1 && parentArgs.length<=2);
      [message,cause]=parentArgs;
    }
    for(const [key,v] of current.own) fields.set(key,bind(v));
  }
  apply(model,model.args.map((_,arg)=>({arg})));
  function valid(v) {
    return v && (typeof v.text==='string' || (v.parts && v.parts.every(valid)) ||
      ('arg' in v && model.args[v.arg]?.kind==='string'));
  }
  requireShape(valid(message) && (!cause || model.args[cause.arg]?.kind==='options'));
  requireShape([...fields.values()].every(v=>v?.undefined || valid(v)));
  requireShape(!fields.has('name') || valid(fields.get('name')));
  return {...model,message,cause:cause?.arg,fields:[...fields]};
}

const makeText = v => {
  if ('text' in v && v.text.isWellFormed()) return 'WireText::from('+rustString(v.text)+')';
  if ('text' in v) return 'WireText(vec!['+Array.from({length:v.text.length},(_,i)=>v.text.charCodeAt(i)).join(', ')+'])';
  if ('arg' in v) return 'p'+v.arg+'.clone()';
  return 'join_text(['+v.parts.filter(p=>p.text!=='').map(makeText).join(', ')+'])';
};
function rustModule(path, classes, types, tuples) {
  const lines=['#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_imports)]','use super::{ClassInstance, ClassTag, NativeCause, NativeError, NativeErrorConstructor, WireText, join_text};'];
  for (const type of types) lines.push('pub use crate::contracts::'+type.module+'::T_'+type.name+' as '+type.name+';');
  for (const [name,values] of tuples) lines.push('// Initial code values for the comparison catalog. The public array is allocated in its module realm.','pub const '+name+': &[&str] = &['+values.map(rustString).join(', ')+'];',
    'pub(crate) fn init_'+name+'() -> crate::data_values::Value { super::constructor_identity::string_array('+name+') }');
  for(const c of classes) {
    const vis=c.private?'pub(super)':'pub';
    const parent=c.parents?.length ? 'C_'+c.parents.at(-1)
      : c.baseOwner ? 'super::'+wireModuleId(c.baseOwner)+'::C_'+c.base
      : 'super::ERROR_CONSTRUCTOR';
    let count=0;
    const argumentsRust=c.args.map(a=>a.kind==='options'?'cause':'&args['+(count++)+']');
    const call=c.implicit?'args.first(), cause':argumentsRust.join(', ');
    const arity=c.implicit?'args.len() <= 1':'args.len() == '+count;
    const cause=c.args.some(a=>a.kind==='options')?'cause':'_cause';
    lines.push(vis+' static C_'+c.name+': NativeErrorConstructor = NativeErrorConstructor::declared(',
      '    '+rustString(path)+', '+rustString(c.name)+', &'+parent+',',
      '    |args, '+cause+'| ('+arity+').then(|| '+c.name+'('+call+')),',');',
      vis+' enum Tag_'+c.name+' {}',
      'impl ClassTag for Tag_'+c.name+' { fn constructor() -> &\'static NativeErrorConstructor { &C_'+c.name+' } }',
      vis+" type T_"+c.name+"<'a> = ClassInstance<'a, Tag_"+c.name+'>;');
    if (c.implicit) {
      lines.push(vis+' fn '+c.name+'(message: Option<&WireText>, cause: Option<NativeCause>) -> NativeError {',
        '    NativeError::inherited(&C_'+c.name+', message, cause, [');
      for(const [key,value] of c.fields) lines.push('        ('+rustString(key)+', Some('+makeText(value)+')),');
      lines.push('    ])','}');
      continue;
    }
    const params=c.args.map((a,i)=>'p'+i+': '+(a.kind==='string'?'&WireText':'Option<NativeCause>')).join(', ');
    lines.push(vis+' fn '+c.name+'('+params+') -> NativeError {','    NativeError::registered(',
      '        &C_'+c.name+', '+String(c.harnessIdentity || path===harnessPath && c.name==='HarnessError')+',',
      '        '+makeText(c.message)+', '+(c.cause==null?'None':'p'+c.cause)+',','        [');
    for (const [key,v] of c.fields) lines.push('            ('+rustString(key)+', '+(v.undefined?'None':'Some('+makeText(v)+')')+'),');
    lines.push('        ],','    )','}');
  }
  return lines.join('\n')+'\n';
}

function stringTuple(statement) {
  if (!ts.isVariableStatement(statement) || statement.declarationList.flags & ts.NodeFlags.Let ||
      !(statement.declarationList.flags & ts.NodeFlags.Const) || statement.declarationList.declarations.length!==1) return;
  const d=statement.declarationList.declarations[0];
  if (!simple(d.name) || !/^[A-Z][A-Z0-9_]*$/.test(d.name.text) || d.type || !d.initializer ||
      !ts.isAsExpression(d.initializer) || d.initializer.type.getText()!=='const') return;
  const array=d.initializer.expression;
  if (!ts.isArrayLiteralExpression(array) || !array.elements.every(e=>ts.isStringLiteralLike(e)&&e.text.isWellFormed())) return;
  return [d.name.text,array.elements.map(e=>e.text)];
}

export function errorCatalog(paths,sources,packages,contracts=[],routes=[],resolution={}) {
  const contractByPath=new Map(contracts.map(c=>[c.path,c]));
  // Only files declaring a derived class need type resolution. This also includes aliases of Error imports.
  const roots=[...new Set([...paths.filter(path=>/class\s+\w+\s+extends\s+/.test(sources.get(path).toString())),...routes.map(r=>r.path)])];
  const program=programFor(sources,packages,roots), checker=program.getTypeChecker();
  const source=path=>program.getSourceFile(prefix+path);
  const harnessNode=source(harnessPath)?.statements.find(n=>ts.isClassDeclaration(n)&&n.name?.text==='HarnessError');
  if (!harnessNode) throw Error('Missing pinned HarnessError class');
  let harness;
  try { harness=readClass(harnessNode,checker,program); }
  catch(e) { if(e!==unsupported) throw e; throw Error('Review the pinned HarnessError constructor before regenerating subclass errors'); }
  const values=linkedOwners(sources,{}, {packages,...resolution});
  for(const path of roots) for(const node of source(path).statements) {
    if(ts.isClassDeclaration(node)&&node.name&&exported(node)&&!flagged(node,ts.SyntaxKind.DefaultKeyword))
      values.remember(path,node.name.text,{path,name:node.name.text});
  }
  function checkBase(node,model) {
    if(!model.parentNode)return;
    const path=node.getSourceFile().fileName.slice(prefix.length);
    const local=node.heritageClauses.find(c=>c.token===ts.SyntaxKind.ExtendsKeyword).types[0].expression.text;
    const info=values.info(path),binding=info.locals.get(local);
    requireShape(binding && !info.writes.has(local) && !info.writes.has('*'));
    if(path===model.baseOwner && ts.isClassDeclaration(binding.decl??{})) {
      requireShape(binding.decl.name?.text===model.base && binding.decl.end<=node.pos);
      return;
    }
    requireShape(binding.dest && binding.name && !binding.typeOnly);
    const owner=values.resolve(binding.dest,binding.name);
    requireShape(owner && owner!==values.unknown && owner.path===model.baseOwner && owner.name===model.base);
    const entries=values.evidence(binding.dest,binding.name,binding.spec);
    model.baseBinding={specifier:binding.spec,target:binding.dest,name:binding.name,
      packageEntries:entries.map(spec=>values.buildEvidence.get(spec))};
  }
  const allowed=new Set(roots),models=new Map([[harnessNode,harness]]),active=new Set();
  function baseModel(node) {
    if(models.has(node))return models.get(node);
    requireShape(!active.has(node) && allowed.has(node.getSourceFile().fileName.slice(prefix.length)));
    active.add(node);
    try {
      let model;
      if(node.members.some(ts.isConstructorDeclaration)) model=readClass(node,checker,program);
      else {
        // Inherited, explicit signature: the JS default derived constructor
        // forwards all arguments. The original parent sets the actual new.target.
        const base=node.heritageClauses?.[0]?.types[0]?.expression;
        requireShape(base && ts.isIdentifier(base));
        const parent=origin(checker,base)?.declarations?.[0];
        requireShape(parent && ts.isClassDeclaration(parent) && exported(parent) && parent.name &&
          !flagged(parent,ts.SyntaxKind.DefaultKeyword) && !node.typeParameters && !ts.getDecorators(node)?.length &&
          (parent.getSourceFile()!==node.getSourceFile() || parent.end<=node.pos));
        const inherited=baseModel(parent);
        const fields=[];
        for(const f of node.members) {
          requireShape(ts.isPropertyDeclaration(f) && simple(f.name) && !ts.getDecorators(f)?.length &&
            !f.modifiers?.some(m=>![ts.SyntaxKind.OverrideKeyword,ts.SyntaxKind.ReadonlyKeyword,ts.SyntaxKind.PublicKeyword].includes(m.kind)) &&
            !['__proto__','cause','message','stack','constructor','toString'].includes(f.name.text) &&
            f.initializer && ts.isStringLiteralLike(f.initializer));
          fields.push([f.name.text,lit(f.initializer.text)]);
        }
        model={name:node.name.text,args:inherited.args,base:parent.name.text,
          baseOwner:parent.getSourceFile().fileName.slice(prefix.length),parentNode:parent,
          superArgs:inherited.args.map((_,arg)=>({arg})),own:fields};
      }
      checkBase(node,model);
      if(model.parentNode)model.harnessIdentity=model.parentNode===harnessNode || !!baseModel(model.parentNode).harnessIdentity;
      materialize(model,baseModel);
      models.set(node,model);
      return model;
    } finally {active.delete(node);}
  }
  const result=[];
  for(const path of roots) {
    const tree=source(path), classes=[];
    for(const node of tree.statements) {
      if (!ts.isClassDeclaration(node)||!exported(node)||flagged(node,ts.SyntaxKind.DefaultKeyword)||
          flagged(node,ts.SyntaxKind.DeclareKeyword)) continue;
      try {
        if(!node.members.some(ts.isConstructorDeclaration)) {
          try {classes.push(implicitError(node,checker,program));continue;}
          catch(e){if(e!==unsupported)throw e;}
        }
        classes.push(materialize(baseModel(node),baseModel));
      } catch (e) { if(e!==unsupported) throw e; }
    }
    if(!classes.length) continue;
    const names=new Set(classes.map(c=>c.name));
    const contract=contractByPath.get(path);
    const types=(contract?.types??[]).map(name=>({name,module:contract.module}));
    const tuples=new Map();
    // Account for every statement. A neighboring helper, registration or
    // unsupported public type keeps its source file pending.
    for (const n of tree.statements) {
      const item=stringTuple(n);
      if(item && exported(n)) tuples.set(...item);
    }
    const whole=tree.statements.every(n=>{
      if (ts.isTypeAliasDeclaration(n)) return types.some(t=>t.name===n.name.text);
      if (ts.isVariableStatement(n)) return exported(n) && tuples.has(stringTuple(n)?.[0]);
      if(ts.isImportDeclaration(n)) return !n.attributes && !n.importClause?.phaseModifier && (n.importClause?.isTypeOnly ||
        (!n.importClause?.name && n.importClause?.namedBindings && ts.isNamedImports(n.importClause.namedBindings) &&
          n.importClause.namedBindings.elements.length>0 && n.importClause.namedBindings.elements.every(s=>s.isTypeOnly)) ||
        (values.target(path,n.moduleSpecifier.text)===harnessPath && !n.importClause?.name &&
          n.importClause?.namedBindings && ts.isNamedImports(n.importClause.namedBindings) &&
          n.importClause.namedBindings.elements.every(s=>s.isTypeOnly || (s.propertyName??s.name).text==='HarnessError')));
      return ts.isClassDeclaration(n) && names.has(n.name?.text);
    });
    const module=wireModuleId(path);
    const hidden = new Set(classes.flatMap(c=>c.parents??[]).filter(name=>!names.has(name)));
    const privateParents=tree.statements.filter(n=>ts.isClassDeclaration(n)&&hidden.has(n.name?.text))
      .map(n=>({...implicitError(n,checker,program),private:true}));
    result.push({path,module,whole,tuples:[...tuples.keys()],code:rustModule(path,[...privateParents,...classes],types,tuples),classes:classes.map(c=>({name:c.name,base:c.base,...c.baseOwner&&{baseOwner:c.baseOwner},...c.baseBinding&&{baseBinding:c.baseBinding},args:c.args,...c.implicit && {implicit:true,parents:c.parents}}))});
  }
  // A constructor binding can be recovered across an effectful barrel, but
  // an early whole-module claim requires a completely represented base owner.
  if(!result.find(row=>row.path===harnessPath)?.whole) {
    for(const row of result)if(row.whole && source(row.path).statements.some(n=>
      ts.isImportDeclaration(n) && !n.importClause?.isTypeOnly))row.whole=false;
  }
  const sites=routes.map(route=>compileThrowSite(source(route.path),route,checker,result));
  return {modules:result,sites};
}

function compileThrowSite(tree,route,checker,modules) {
  const owner=tree.statements.find(n=>ts.isClassDeclaration(n) && n.name?.text===route.owner);
  const method=owner?.members.find(n=>ts.isMethodDeclaration(n) && n.name.getText(tree)===route.method);
  if (!method?.body) throw Error('Missing source method '+route.owner+'.'+route.method);
  const sites=[];
  function visit(node) {
    if (node!==method.body && (ts.isClassDeclaration(node)||ts.isFunctionLike(node))) return;
    if (ts.isThrowStatement(node) && ts.isNewExpression(node.expression)) {
      const call=node.expression,symbol=origin(checker,call.expression);
      const source=symbol?.declarations?.find(ts.isClassDeclaration)?.getSourceFile().fileName;
      if(source===prefix+route.classOwner && symbol?.name===route.error &&
         (!route.code || call.arguments?.[1]?.text===route.code)) sites.push(call);
    }
    ts.forEachChild(node,visit);
  }
  visit(method.body);
  if(sites.length!==1) throw Error('Expected one '+route.name+' throw in '+route.path+', found '+sites.length);
  const module=modules.find(m=>m.path===route.classOwner);
  const ctor=module?.classes.find(c=>c.name===route.error);
  if (!ctor) throw Error('Missing Rust error constructor '+route.error);
  const params=new Map();
  function arg(name,type) {
    if(!/^[a-zA-Z_][a-zA-Z0-9_]*$/.test(name) || (params.has(name)&&params.get(name)!==type)) throw Error('Invalid throw-site binding');
    params.set(name,type);
    return 'p_'+name;
  }
  function message(value) {
    if (ts.isStringLiteralLike(value) && value.text.isWellFormed()) return makeText(lit(value.text));
    if(ts.isIdentifier(value) && stringValue(checker.getTypeAtLocation(value))) return arg(value.text,'&WireText')+'.clone()';
    if (ts.isTemplateExpression(value)) {
      const parts=[makeText(lit(value.head.text))];
      for(const span of value.templateSpans) parts.push(message(span.expression),makeText(lit(span.literal.text)));
      return 'join_text(['+parts.join(', ')+'])';
    }
    throw Error('Unsupported error message '+value.getText(tree));
  }
  const args=sites[0].arguments??[];
  if(args.length>ctor.args.length) throw Error('Extra arguments '+route.name);
  const values=ctor.args.map((param,i)=>{
    const value=args[i];
    if(!value && param.optional) return 'None';
    if(param.kind==='string') {
      if (!value) throw Error('Missing error message '+route.name);
      const borrow='&('+message(value)+')';
      return ctor.implicit ? 'Some('+borrow+')' : borrow;
    }
    if(!value || !ts.isObjectLiteralExpression(value) || value.properties.length!==1) throw Error('Unsupported ErrorOptions');
    const prop=value.properties[0];
    if(!ts.isPropertyAssignment(prop) || prop.name.getText(tree)!=='cause' || !ts.isIdentifier(prop.initializer)) throw Error('Unsupported error cause');
    return 'Some('+arg(prop.initializer.text,'NativeCause')+')';
  });
  const signature=[...params].map(([key,type])=>'p_'+key+': '+type).join(', ');
  return 'pub fn '+route.name+'('+signature+') -> NativeError { super::'+module.module+'::'+route.error+'('+values.join(', ')+') }';
}

export function errorDispatch(modules) {
  const lines=['use super::{NativeError, NativeCause, NativeErrorConstructor, WireText};',
    "pub fn constructor(path:&str, class:&str) -> Option<&'static NativeErrorConstructor> {",
    '    match (path,class) {', '        ("","Error") => Some(&super::ERROR_CONSTRUCTOR),'];
  for (const m of modules) for (const c of m.classes)
    lines.push('        ('+rustString(m.path)+','+rustString(c.name)+') => Some(&super::'+m.module+'::C_'+c.name+'),');
  lines.push('        _ => None,','    }','}',
    'pub fn construct(path:&str, class:&str, args:&[WireText], cause:Option<NativeCause>) -> Option<NativeError> {',
    '    constructor(path,class)?.construct(args,cause)','}',"pub const CODE_LISTS:&[(&str,&str,&[&str])] = &[");
  for(const m of modules) for(const name of m.tuples) lines.push('    ('+rustString(m.path)+','+rustString(name)+',super::'+m.module+'::'+name+'),');
  lines.push("]; ");
  return lines.join('\n')+'\n';
}
