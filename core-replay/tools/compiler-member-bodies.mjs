import {createHash} from 'node:crypto';
import ts from 'typescript';
import {units} from './language.mjs';
import {rustString} from './contracts.mjs';
import {scalarCode} from './native-data-expressions.mjs';

const K = ts.SyntaxKind;
const unsupported = Symbol('unproved member implementation');
function requireProof(condition) { if (!condition) throw unsupported; }
const digest = value => createHash('sha256').update(value).digest('hex');
const gitBlob = bytes => createHash('sha1').update('blob ' + bytes.length + '\0').update(bytes).digest('hex');
const publicBinding = node => node.modifiers?.some(m => m.kind === K.ExportKeyword);
const rustKey = value => '&[' + units(value).join(', ') + ']';
const memberName = name => name && (ts.isIdentifier(name) || ts.isStringLiteral(name)) ? name.text : undefined;
const skipProperties = new Set(['__proto__', 'constructor', ...Object.getOwnPropertyNames(Object.prototype)]);

function unwrap(node) {
  while (node && (ts.isParenthesizedExpression(node) || ts.isSatisfiesExpression(node) ||
    (ts.isAsExpression(node) && ts.isTypeReferenceNode(node.type) && node.type.typeName.getText() === 'const'))) node = node.expression;
  return node;
}

function collectTypes(file) {
  const types = new Map();
  const put = (name, node) => types.set(name, types.has(name) ? null : node);
  for (const statement of file.statements) {
    if (statement.name && ts.isIdentifier(statement.name)) put(statement.name.text, statement);
    if (ts.isImportDeclaration(statement)) {
      const clause = statement.importClause;
      if (clause?.name) put(clause.name.text, null);
      const bindings = clause?.namedBindings;
      if (bindings?.name) put(bindings.name.text, null);
      for (const b of bindings?.elements ?? []) put(b.name.text, null);
    }
  }
  return types;
}

function describe(node, types, seen = new Set()) {
  if (!node || seen.has(node)) return {kind:'unknown'};
  const child = n => describe(n, types, new Set([...seen, node]));
  if (ts.isParenthesizedTypeNode(node) || (ts.isTypeOperatorNode(node) && node.operator === K.ReadonlyKeyword)) return child(node.type);
  if (ts.isTypeReferenceNode(node) && ts.isIdentifier(node.typeName)) {
    const name = node.typeName.text;
    if (name === 'NoInfer' && !types.has(name) && node.typeArguments?.length === 1) return child(node.typeArguments[0]);
    const original = types.get(name);
    if (original && !node.typeArguments && !original.typeParameters) {
      if (ts.isTypeAliasDeclaration(original)) return child(original.type);
      if (ts.isInterfaceDeclaration(original) && !original.heritageClauses) return child(original);
    }
    return {kind:'unknown'};
  }
  if (ts.isArrayTypeNode(node)) return {kind:'array', item:child(node.elementType)};
  if (ts.isTypeLiteralNode(node) || ts.isInterfaceDeclaration(node)) {
    const members = new Map();
    for (const prop of node.members) {
      const name = memberName(prop.name);
      if (!ts.isPropertySignature(prop) || name === undefined || members.has(name)) return {kind:'unknown'};
      // A read of one member does not require lowering unused imported field types.
      members.set(name, () => ({type:child(prop.type), optional:!!prop.questionToken}));
    }
    return {kind:'record', members};
  }
  if (ts.isUnionTypeNode(node)) return {kind:'union', choices:node.types.map(child)};
  if (ts.isLiteralTypeNode(node)) {
    const v = node.literal;
    if (v.kind === K.NullKeyword) return {kind:'null'};
    if (v.kind === K.TrueKeyword || v.kind === K.FalseKeyword) return {kind:'boolean', literal:v.kind === K.TrueKeyword};
    if (ts.isStringLiteral(v)) return {kind:'string', literal:v.text};
    if (ts.isNumericLiteral(v)) return {kind:'number', literal:Number(v.text)};
  }
  const primitive = new Map([[K.StringKeyword,'string'],[K.NumberKeyword,'number'],[K.BooleanKeyword,'boolean'],
    [K.UndefinedKeyword,'undefined'],[K.NeverKeyword,'never']]);
  return {kind:primitive.get(node.kind) ?? 'unknown'};
}

function alternatives(type) { return type.kind === 'union' ? type.choices.flatMap(alternatives) : [type]; }
function available(type) {return alternatives(type).every(t => !['unknown','never'].includes(t.kind));}
function abi(type) {
  requireProof(available(type));
  const kinds = new Set(alternatives(type).map(t => t.kind));
  if (kinds.size > 1) {
    const hasNull = kinds.delete('null'), hasUndefined = kinds.delete('undefined');
    if (kinds.size !== 1) return 'Slot';
    let base = ({number:'f64',boolean:'bool',string:'Vec<u16>',array:'Value',record:'Value'})[[...kinds][0]];
    if (hasNull) base = 'Nullable<'+base+'>';
    if (hasUndefined) base = 'Optional<'+base+'>';
    return base;
  }
  return ({number:'f64',boolean:'bool',string:'Vec<u16>',array:'Value',record:'Value',null:'Null',undefined:'Undefined'})[[...kinds][0]];
}

// This form never observes source getters, prototypes, exotic arrays, or the
// registration of the outer object. It is callable on the declared plain-data
// domain after the owner has selected this particular function.
function compile(fn, signature, types) {
  requireProof(!fn.type && !fn.asteriskToken && !fn.modifiers?.some(m => m.kind === K.AsyncKeyword));
  requireProof(!signature.typeParameters && !fn.typeParameters && !signature.type?.assertsModifier &&
    fn.parameters.length === signature.parameters.length);
  const output = describe(signature.type, types), result = abi(output), params = new Map();
  const args = fn.parameters.map((param, index) => {
    const proof = signature.parameters[index];
    requireProof(ts.isIdentifier(param.name) && param.name.text !== 'this' && !param.dotDotDotToken && !param.initializer &&
      ts.isIdentifier(proof.name) && param.name.text === proof.name.text && !proof.dotDotDotToken && proof.type && !params.has(param.name.text));
    const t = describe(proof.type, types);
    const type = proof.questionToken ? {kind:'union',choices:[t,{kind:'undefined'}]} : t;
    const rust = abi(type), name = 'arg' + index;
    params.set(param.name.text, {type, rust, name});
    return {name:param.name.text, type:proof.type.getText(), optional:!!proof.questionToken, rust};
  });
  const block = fn.body;
  requireProof(block);
  const body = ts.isBlock(block) ? (block.statements.length === 1 && ts.isReturnStatement(block.statements[0]) && block.statements[0].expression) : block;
  requireProof(body);
  function expression(node) {
    const n = unwrap(node);
    if (ts.isIdentifier(n)) {
      const p = params.get(n.text);
      requireProof(p);
      const code = {Slot:p.name+'.clone()',Value:'Some('+p.name+'.clone())',f64:'Some(Value::Number('+p.name+'))',
        bool:'Some(Value::Bool('+p.name+'))','Vec<u16>':'Some(Value::Text('+p.name+'.to_vec()))',Null:'Some(Value::Null)',Undefined:'None'}[p.rust] ?? p.name+'.as_slot()';
      return {code,type:p.type};
    }
    if (ts.isPropertyAccessExpression(n) && !n.questionDotToken) {
      const base = expression(n.expression), key = n.name.text;
      requireProof(base.type.kind === 'record' && !skipProperties.has(key));
      const field = base.type.members.get(key)?.();
      requireProof(field && available(field.type));
      const type = field.optional ? {kind:'union',choices:[field.type,{kind:'undefined'}]} : field.type;
      return {type,code:'read_field('+base.code+', '+rustKey(key)+')?'};
    }
    if (ts.isBinaryExpression(n) && n.operatorToken.kind === K.QuestionQuestionToken) {
      const left = expression(n.left), right = expression(n.right);
      const choices = alternatives(left.type).filter(t => !['null','undefined'].includes(t.kind)).concat(right.type);
      return {type:{kind:'union',choices}, code:'match '+left.code+' { None | Some(Value::Null) => '+right.code+', value => value }'};
    }
    if (ts.isArrayLiteralExpression(n)) {
      const items = n.elements.map(expression);
      return {type:{kind:'array', items},code:'Some(Value::Array(std::rc::Rc::new(std::cell::RefCell::new(vec!['+
        items.map(i=>'('+i.code+').ok_or(OutsideDomain)?').join(', ')+']))))'};
    }
    if (ts.isObjectLiteralExpression(n)) {
      const fields = new Map();
      for (const p of n.properties) {
        const key = memberName(p.name);
        requireProof((ts.isPropertyAssignment(p) || ts.isShorthandPropertyAssignment(p)) && !p.objectAssignmentInitializer &&
          key !== undefined && key !== '__proto__' && !fields.has(key));
        fields.set(key, expression(p.initializer ?? p.name));
      }
      return {type:{kind:'record',fields},code:'Some(fresh_object(['+[...fields].map(([key,v])=>'\n        ('+rustKey(key)+', ('+v.code+').ok_or(OutsideDomain)?)').join(',')+'\n    ]))'};
    }
    let value;
    if (ts.isStringLiteralLike(n)) value = n.text;
    else if (ts.isNumericLiteral(n)) value = Number(n.text);
    else if (ts.isPrefixUnaryExpression(n) && n.operator === K.MinusToken && ts.isNumericLiteral(n.operand)) value = -Number(n.operand.text);
    else if (n.kind === K.TrueKeyword || n.kind === K.FalseKeyword) value = n.kind === K.TrueKeyword;
    else if (n.kind === K.NullKeyword) value = null;
    else throw unsupported;
    return {type:{kind:value === null ? 'null' : typeof value,literal:value},code:'Some(literal(&'+scalarCode(value)+'))'};
  }
  function fits(actual, target) {
    return alternatives(actual).every(a => alternatives(target).some(t => {
      if (a.kind !== t.kind || 'literal' in t && !Object.is(a.literal,t.literal)) return false;
      if (t.kind === 'array' && a.items) return a.items.every(i => fits(i.type,t.item) && !alternatives(i.type).some(x=>x.kind==='undefined'));
      if (t.kind === 'record' && a.fields) return [...a.fields].every(([key,i]) => {
        const field=t.members.get(key)?.();
        return field && fits(i.type,field.type) && !alternatives(i.type).some(x=>x.kind==='undefined');
      }) && [...t.members].every(([key,fn]) => a.fields.has(key) || fn().optional);
      // Existing object/array references retain their identity. The actual
      // project compiler proved assignability for this no-assertion expression.
      return true;
    }));
  }
  const e = expression(body);
  requireProof(fits(e.type,output));
  const decode = {Slot:'Ok(value)',Value:'value.ok_or(OutsideDomain)',f64:'match value { Some(Value::Number(n)) => Ok(n), _ => Err(OutsideDomain) }',
    bool:'match value { Some(Value::Bool(b)) => Ok(b), _ => Err(OutsideDomain) }','Vec<u16>':'match value { Some(Value::Text(s)) => Ok(s), _ => Err(OutsideDomain) }',
    Null:'match value { Some(Value::Null) => Ok(Null), _ => Err(OutsideDomain) }',Undefined:'match value { None => Ok(Undefined), _ => Err(OutsideDomain) }'};
  const parameterList = args.map((a,i) => 'arg'+i+': '+({'Vec<u16>':'&[u16]',Slot:'&Slot',Value:'&Value'}[a.rust] ?? (/^(Optional|Nullable)</.test(a.rust) ? '&'+a.rust : a.rust))).join(', ');
  return {args,result,resultType:signature.type.getText(),render:name=>'pub fn '+name+'('+parameterList+') -> Result<'+result+', OutsideDomain> {\n    let value: Slot = '+e.code+';\n    '+(decode[result] ?? 'MemberValue::from_slot(value)')+'\n}'};
}

const support = `pub use crate::data_values::Value;
pub type Slot = Option<Value>;
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct OutsideDomain;
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Null;
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct Undefined;
#[derive(Clone, Debug)] pub enum Nullable<T> { Null, Value(T) }
#[derive(Clone, Debug)] pub enum Optional<T> { Undefined, Value(T) }
use crate::data_values::{Declaration as D, Object, instantiate_literal as literal};
trait MemberValue: Sized {
    fn as_slot(&self) -> Slot;
    fn from_slot(value: Slot) -> Result<Self, OutsideDomain>;
}
macro_rules! scalar {
    ($t:ty, $v:ident) => {
        impl MemberValue for $t {
            fn as_slot(&self) -> Slot { Some(Value::$v(self.clone())) }
            fn from_slot(value: Slot) -> Result<Self, OutsideDomain> {
                match value { Some(Value::$v(v)) => Ok(v), _ => Err(OutsideDomain) }
            }
        }
    };
}
scalar!(f64, Number);
scalar!(bool, Bool);
scalar!(Vec<u16>, Text);
impl MemberValue for Value {
    fn as_slot(&self) -> Slot { Some(self.clone()) }
    fn from_slot(value: Slot) -> Result<Self, OutsideDomain> { value.ok_or(OutsideDomain) }
}
impl<T: MemberValue> MemberValue for Nullable<T> {
    fn as_slot(&self) -> Slot { match self { Self::Null => Some(Value::Null), Self::Value(v) => v.as_slot() } }
    fn from_slot(value: Slot) -> Result<Self, OutsideDomain> {
        match value { Some(Value::Null) => Ok(Self::Null), other => T::from_slot(other).map(Self::Value) }
    }
}
impl<T: MemberValue> MemberValue for Optional<T> {
    fn as_slot(&self) -> Slot { match self { Self::Undefined => None, Self::Value(v) => v.as_slot() } }
    fn from_slot(value: Slot) -> Result<Self, OutsideDomain> {
        match value { None => Ok(Self::Undefined), other => T::from_slot(other).map(Self::Value) }
    }
}
fn read_field(value: Slot, key: &[u16]) -> Result<Slot, OutsideDomain> {
    match value {
        Some(Value::Object(object)) => Ok(object.borrow().get(key).cloned()),
        _ => Err(OutsideDomain)
    }
}
fn fresh_object<const N: usize>(fields: [(&[u16], Value); N]) -> Value {
    let mut object = Object::default();
    for (key, value) in fields { object.set(key.to_vec(), value); }
    Value::Object(std::rc::Rc::new(std::cell::RefCell::new(object)))
}`;

// declarationRows come exclusively from originalProjectDeclarations. The
// caller reuses that producer's project/config/lock checks on verification.
export function compilerMemberBodies(sources, declarationRows, eligible, projects) {
  const configs = new Map(projects.map(p=>[p.path,p.gitBlob]));
  const modules = [], files = new Map(), covered = new Set();
  let matched = 0;
  for (const row of declarationRows) {
    if (!eligible.has(row.path) || !sources.has(row.path)) continue;
    const raw = Buffer.from(sources.get(row.path));
    if (covered.has(row.path) || row.sourceBlob !== gitBlob(raw) || !/^[\da-f]{40}$/.test(row.configBlob) || !row.project || configs.get(row.project) !== row.configBlob)
      throw Error('Invalid project member source evidence for '+row.path);
    covered.add(row.path);
    const original = ts.createSourceFile(row.path,raw.toString('utf8'),ts.ScriptTarget.Latest,true);
    const declaration = ts.createSourceFile('project.d.ts',row.declaration,ts.ScriptTarget.Latest,true);
    if (original.parseDiagnostics.length || declaration.parseDiagnostics.length) continue;
    const types = collectTypes(declaration), declarations = new Map(), entries = [], rust = [];
    for (const s of declaration.statements.filter(publicBinding).filter(ts.isVariableStatement)) {
      for (const d of s.declarationList.declarations) if (ts.isIdentifier(d.name))
        declarations.set(d.name.text,declarations.has(d.name.text) ? null : d);
    }
    function visit(o,t,path) {
      o=unwrap(o);
      if (!o || !ts.isObjectLiteralExpression(o) || !t || !ts.isTypeLiteralNode(t)) return;
      const keys = o.properties.map(p=>memberName(p.name));
      // Spreads or computed keys could replace the selected function.
      if (keys.includes(undefined) || new Set(keys).size !== keys.length) return;
      for (const p of o.properties) {
        if (!ts.isMethodDeclaration(p) && !ts.isPropertyAssignment(p)) continue;
        const key = memberName(p.name), names = [...path,key];
        if (key === '__proto__') continue;
        const ds = t.members.filter(m=>memberName(m.name) === key);
        if (ds.length !== 1) continue;
        const declared = ds[0], n = unwrap(p.initializer ?? p);
        if (ts.isObjectLiteralExpression(n)) {visit(n,declared.type,names);continue;}
        if (!ts.isMethodDeclaration(n) && !ts.isArrowFunction(n) && !ts.isFunctionExpression(n)) continue;
        const sig = ts.isMethodSignature(declared) ? declared : declared.type;
        if (!sig || !(ts.isMethodSignature(sig) || ts.isFunctionTypeNode(sig)) || n.type) continue;
        matched++;
        try {
          const b = compile(n,sig,types), id = 'member_'+digest(JSON.stringify(names)).slice(0,16);
          if (entries.some(e=>e.rustName===id)) throw Error('Duplicate project member identity');
          entries.push({path:names,rustName:id,parameters:b.args,result:b.result,resultType:b.resultType,
            sourceRange:[n.getStart(original),n.end],signatureRange:[sig.getStart(declaration),sig.end]});
          const readable = names.map((part,i)=>/^[A-Za-z_$][\w$]*$/.test(part) ? (i ? '.' : '')+part : '['+JSON.stringify(part)+']').join('');
          rust.push('#[doc = '+rustString('Original TypeScript member '+readable)+']\n'+b.render(id));
        } catch (error) {if (error !== unsupported) throw error;}
      }
    }
    for (const s of original.statements.filter(publicBinding).filter(ts.isVariableStatement)) {
      if (!(s.declarationList.flags & ts.NodeFlags.Const)) continue;
      for (const d of s.declarationList.declarations) {
        if (ts.isIdentifier(d.name) && !d.type && declarations.has(d.name.text)) visit(d.initializer,declarations.get(d.name.text)?.type,[d.name.text]);
      }
    }
    if (!entries.length) continue;
    const module = 'members_'+digest(row.path).slice(0,16), target = 'runtime/src/compiler_members/'+module+'.rs';
    if (files.has(target)) throw Error('Duplicate project member module identity');
    files.set(target,'#![allow(unused_variables)]\nuse super::*;\n'+rust.join('\n\n')+'\n');
    modules.push({path:row.path,gitBlob:row.sourceBlob,project:row.project,configBlob:row.configBlob,declarationHash:digest(row.declaration),
      target,module,whole:false,domain:'the selected original function on declared plain data, after owner initialization',functions:entries});
  }
  modules.sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);
  files.set('runtime/src/compiler_members/mod.rs',support+'\n'+modules.map(r=>'pub mod '+r.module+';').join('\n')+'\n');
  return {modules,files,coverage:{matched,bodies:modules.reduce((n,r)=>n+r.functions.length,0),sources:modules.length}};
}

export function verifyCompilerMemberBodies(rows, projectRows, successfulProjects, readOriginal, readTarget) {
  const declarations = projectRows instanceof Map ? projectRows : new Map(projectRows.map(r=>[r.path,r]));
  const originals = new Map(rows.map(r=>[r.path,readOriginal(r)]));
  if (originals.size !== rows.length) throw Error('Duplicate compiler member source');
  const project = rows.map(r=>{
    const source = declarations.get(r.path);
    if (!source || source.path !== r.path) throw Error('Missing emitted project declaration for '+r.path);
    return source;
  });
  const rebuilt = compilerMemberBodies(originals,project,originals,successfulProjects);
  const expected = new Map(rebuilt.modules.map(r=>[r.path,r]));
  for (const row of rows) {
    const proof = expected.get(row.path);
    if (!proof) throw Error('Compiler member source no longer emits '+row.path);
    for (const key of Object.keys(proof)) if (JSON.stringify(row[key]) !== JSON.stringify(proof[key]))
      throw Error('Compiler member proof mismatch for '+row.path+' ('+key+')');
  }
  for (const [path,rust] of rebuilt.files) if (!Buffer.from(readTarget(path)).equals(Buffer.from(rust)))
    throw Error('Compiler member Rust mismatch for '+path);
  return {bodies:rebuilt.coverage.bodies,sources:rebuilt.coverage.sources};
}
