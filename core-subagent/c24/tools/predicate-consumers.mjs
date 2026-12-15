import {createHash} from 'node:crypto';
import ts from 'typescript';
import {binding, preloadChecker, untyped} from './electron-forwarding-shape.mjs';
import {linkedOwners} from './linked-scalar-owners.mjs';
import {predicateCandidates, tryPredicateBody} from './native-predicates.mjs';
import {wireModuleId} from './wire-catalog.mjs';

const S = ts.SyntaxKind;
const id = (path,name) => path+'\0'+name;
const full = 127;
const scope = 'body after original module initialization; JSON.parse values or omitted/undefined, unmodified intrinsics';
const arrayMode = new Set(['every','some','filter','find']);

function inertLocal(node) {
  if (ts.isFunctionDeclaration(node) || ts.isTypeAliasDeclaration(node) || ts.isInterfaceDeclaration(node) ||
      ts.isEmptyStatement(node)) return true;
  if (ts.isImportDeclaration(node) || ts.isExportDeclaration(node)) return !node.attributes;
  if (!ts.isVariableStatement(node) || (node.declarationList.flags & ts.NodeFlags.BlockScoped) !== ts.NodeFlags.Const)
    return false;
  return node.declarationList.declarations.every(decl => {
    const x = untyped(decl.initializer);
    return ts.isIdentifier(decl.name) && x && (ts.isArrowFunction(x) || ts.isFunctionExpression(x) ||
      ts.isStringLiteralLike(x) || ts.isNumericLiteral(x) || [S.TrueKeyword,S.FalseKeyword,S.NullKeyword].includes(x.kind));
  });
}
function inertImports(graph) {
  const ready = new Set();
  // Linking can throw before any statement executes. Require every retained
  // named import/re-export to denote a real runtime export even if unused by
  // this predicate. Type-only or ambiguous bindings cannot prove that.
  function provides(p,name,seen=new Set()) {
    const key=id(p,name);
    if (!p || seen.has(key)) return false;
    const i=graph.info(p), e=i.exports.get(name), next=new Set(seen).add(key);
    if (e===graph.unknown) return false;
    if (e?.local) {
      const local=i.locals.get(e.local);
      if (!local || local===graph.unknown || local.typeOnly) return false;
      if (local.namespace) return Boolean(local.dest);
      if (local.dest) return provides(local.dest,local.name,next);
      return Boolean(local.decl);
    }
    if (e?.dest) return provides(e.dest,e.name,next);
    return !e && name!=='default' && i.stars.length===1 && provides(i.stars[0],name,next);
  }
  function ignoredEffects(path, chain=new Set()) {
    if (!path || chain.has(path)) return false;
    if (ready.has(path)) return true;
    const info = graph.info(path);
    if (info.file.parseDiagnostics.length || !ts.isExternalModule(info.file) ||
        !info.file.statements.every(inertLocal) || info.writes.has('*')) return false;
    const next = new Set(chain).add(path);
    if (!info.deps.every(dep => ignoredEffects(dep,next)) ||
        !info.imports.every(imp=>imp.namespace || provides(imp.dest,imp.name)) ||
        ![...info.exports.keys()].every(name=>provides(path,name))) return false;
    ready.add(path);
    return true;
  }
  return ignoredEffects;
}

function seedFlow() {
  let yes = 0, no = 0;
  return {
    observe(expr) {
      if (expr.code !== 'false') yes |= expr.yes.get('v') ?? full;
      if (expr.code !== 'true') no |= expr.no.get('v') ?? full;
    },
    result:() => ({yes,no}),
  };
}
function sourceBindings(sources,predicateModules,options) {
  const graph = linkedOwners(sources,{},options);
  const paths = new Set([...options.eligible.keys(),...predicateModules.map(r=>r.path)]);
  const files = new Map();
  for (const p of paths) if (sources.has(p) && /\.[cm]?tsx?$/.test(p) && !/\.d\.[cm]?ts$/.test(p)) {
    const f = graph.info(p).file;
    if (!f.parseDiagnostics.length && ts.isExternalModule(f)) files.set(p,f);
  }
  const checker = preloadChecker(files), locals = new Map(), registry = new Map();
  const candidates = new Map([...files].map(([p,f])=>[p,predicateCandidates(f)]));
  function register(p, candidate, record) {
    const i = graph.info(p);
    if (i.writes.has('*') || i.writes.has(candidate.name)) return false;
    locals.set(binding(candidate.owner,checker),record);
    registry.set(id(p,candidate.name),record);
    return true;
  }
  for (const row of predicateModules) {
    const bytes = sources.get(row.path), file = files.get(row.path);
    if (!bytes || !file) throw Error('Missing predicate owner '+row.path);
    const raw = Buffer.from(bytes);
    const digest = createHash('sha1').update('blob '+raw.length+'\0').update(raw).digest('hex');
    if (digest !== row.gitBlob || row.module !== wireModuleId(row.path)) throw Error('Stale predicate owner '+row.path);
    for (const entry of row.functions) {
      const candidate = candidates.get(row.path).find(c=>c.name===entry.name && c.fn.getStart(file)===entry.start);
      const flow = seedFlow();
      const lowered = candidate && tryPredicateBody(file,candidate,checker,{flow:flow.observe});
      if (!lowered || lowered.symbol!==entry.symbol) throw Error('Invalid predicate symbol '+row.path+'#'+entry.name);
      register(row.path,candidate,{path:row.path,name:entry.name,start:entry.start,kind:'predicate',
        rust:'crate::native_predicates::'+row.module+'::'+entry.symbol, ...flow.result()});
    }
  }
  const inert = inertImports(graph);
  function exported(p, name, seen=new Set()) {
    if (!p || !sources.has(p) || seen.has(id(p,name))) return;
    const i = graph.info(p), next = new Set(seen).add(id(p,name));
    const e = i.exports.get(name);
    if (i.writes.has('*') || e===graph.unknown) return;
    if (e?.local) {
      if (i.writes.has(e.local)) return;
      const local = i.locals.get(e.local);
      if (!local || local === graph.unknown) return;
      if (registry.has(id(p,e.local))) return registry.get(id(p,e.local));
      if (local.dest && local.name && !local.typeOnly) return exported(local.dest,local.name,next);
      return;
    }
    if (e?.dest) return exported(e.dest,e.name,next);
    // Unknown and ambiguous export-star surfaces cannot establish identity.
    if (!e && name!=='default' && i.stars.length === 1) return exported(i.stars[0],name,next);
  }
  function resolve(p, node) {
    const n = untyped(node), isMember = ts.isPropertyAccessExpression(n) && !n.questionDotToken;
    const local = isMember ? n.expression : n;
    if (!ts.isIdentifier(local)) return;
    const declaration = binding(local,checker);
    if (!declaration) return;
    if (!isMember && locals.has(declaration)) return {entry:locals.get(declaration),mayCall:true};
    const imp = graph.info(p).imports.find(r=>r.node===declaration.name && !r.typeOnly);
    if (!imp?.dest || isMember !== imp.namespace) return;
    const entry = exported(imp.dest,isMember ? n.name.text : imp.name);
    if (entry) return {entry,mayCall:inert(imp.dest)};
  }
  return {checker,files,graph,candidates,register,resolve};
}

function inventory(owner,eligible) {
  const functions = new Set(), files = new Set();
  let direct = 0, callbacks = 0, heldImportEffects = 0;
  for (const [path,file] of owner.files) {
    if (!eligible.has(path)) continue;
    function visit(n,fn) {
      if (ts.isFunctionLike(n)) fn=n;
      if (ts.isCallExpression(n)) {
        function count(node,cb) {
          const r = owner.resolve(path,node);
          if (!r) return;
          if (cb) callbacks++; else direct++;
          if (!r.mayCall) heldImportEffects++;
          if (fn) functions.add(fn);
          files.add(path);
        }
        count(n.expression,false);
        for (const arg of n.arguments) count(arg,true);
      }
      ts.forEachChild(n,c=>visit(c,fn));
    }
    visit(file);
  }
  return {direct,callbacks,functionOwners:functions.size,sourceFiles:files.size,heldImportEffects};
}

function compileOwner(file,candidate,checker,resolve) {
  function attempt(project) {
    const references=new Map(), operations=new Set(), flow=seedFlow();
    function target(node, feature) {
      const match=resolve(node);
      if (!match?.mayCall) return;
      const r=match.entry;
      const k=id(r.path,r.name), ref=references.get(k) ?? {...r,sites:new Map()};
      const n=untyped(node);
      ref.sites.set(n.getStart(file),{start:n.getStart(file),binding:ts.isIdentifier(n)?n.text:n.expression.text,
        ...(ts.isPropertyAccessExpression(n)?{member:n.name.text}:{})});
      references.set(k,ref);
      operations.add(feature);
      return r;
    }
    function iteration(ctx,n,facts,mode) {
      if (!ts.isCallExpression(n) || n.questionDotToken || n.arguments.length!==1 ||
          !ts.isPropertyAccessExpression(n.expression) || n.expression.questionDotToken ||
          n.expression.name.text!==mode || !arrayMode.has(mode)) return;
      const cb=target(n.arguments[0],'Array.'+mode);
      if (!cb) return;
      const base=ctx.value(n.expression.expression,facts);
      ctx.requireShape(facts.get(base.key)===ctx.flag.array);
      return 'array_'+mode+'('+base.code+', '+cb.rust+')?';
    }
    function truth(ctx,n,facts) {
      const v=ctx.value(n,facts);
      return {code:'truthy('+v.code+')',yes:ctx.narrow(facts,v.key,ctx.all & ~(ctx.flag.null|ctx.flag.undefined)),no:facts};
    }
    function condition(ctx,node,facts) {
      const n=untyped(node);
      if (ts.isIdentifier(n)||ts.isPropertyAccessExpression(n)||ts.isElementAccessExpression(n)) {
        if (!ctx.literal(n)) return truth(ctx,n,facts);
      }
      return ctx.bool(n,facts);
    }
    function boolean(ctx,n,facts) {
      if (ts.isPrefixUnaryExpression(n) && n.operator===S.ExclamationToken) {
        const e=untyped(n.operand);
        if ((ts.isIdentifier(e)||ts.isPropertyAccessExpression(e)||ts.isElementAccessExpression(e)) && !ctx.literal(e)) {
          const b=truth(ctx,e,facts);
          return {code:'!('+b.code+')',yes:b.no,no:b.yes};
        }
      }
      if (ts.isCallExpression(n) && !n.questionDotToken && n.arguments.length===1) {
        const fn=target(n.expression,'predicate call');
        if (fn) {
          const v=ctx.value(n.arguments[0],facts);
          return {code:fn.rust+'('+v.code+')?',yes:ctx.narrow(facts,v.key,fn.yes),no:ctx.narrow(facts,v.key,fn.no)};
        }
        const code=iteration(ctx,n,facts,'every') ?? iteration(ctx,n,facts,'some');
        if (code) return {code,yes:facts,no:facts};
      }
      // A guarded array/string length is a JS number. Equality with a native
      // numeric literal uses strict numeric equality, including -0.
      if (ts.isBinaryExpression(n) && [S.EqualsEqualsEqualsToken,S.ExclamationEqualsEqualsToken].includes(n.operatorToken.kind)) {
        const l=untyped(n.left), r=untyped(n.right);
        const length=x=>ts.isPropertyAccessExpression(x)&&!x.questionDotToken&&x.name.text==='length';
        if ((length(l) && ctx.literal(r)?.kind==='number') || (length(r) && ctx.literal(l)?.kind==='number')) {
          const a=ctx.numeric(l,facts), b=ctx.numeric(r,facts);
          return {code:'(('+a+') '+(n.operatorToken.kind===S.EqualsEqualsEqualsToken?'==':'!=')+' ('+b+'))',yes:facts,no:facts};
        }
      }
    }
    function projection(ctx,node,facts) {
      if (!node) return 'Projection::Undefined';
      const n=untyped(node), l=ctx.literal(n);
      if (l) {
        if (l.kind==='null') return 'Projection::Null';
        if (l.kind==='undefined') return 'Projection::Undefined';
        if (l.kind==='boolean') return 'Projection::Bool('+l.raw+')';
        if (l.kind==='number') {
          const negZero=l.raw===0 && ts.isPrefixUnaryExpression(n) && n.operator===S.MinusToken;
          return 'Projection::Number('+(negZero?'-0.0':String(l.raw)+'f64')+')';
        }
        return 'Projection::Text('+ctx.units(l.raw)+')';
      }
      if (ts.isConditionalExpression(n)) {
        const cond=condition(ctx,n.condition,facts);
        return 'if '+cond.code+' { '+projection(ctx,n.whenTrue,cond.yes)+' } else { '+projection(ctx,n.whenFalse,cond.no)+' }';
      }
      if (ts.isObjectLiteralExpression(n)) {
        const seen=new Set(), members=[];
        for (const p of n.properties) {
          ctx.requireShape(ts.isPropertyAssignment(p)||ts.isShorthandPropertyAssignment(p));
          ctx.requireShape((ts.isIdentifier(p.name)||ts.isStringLiteralLike(p.name)) &&
            ctx.fieldKey(p.name.text) && !seen.has(p.name.text) && !p.objectAssignmentInitializer);
          seen.add(p.name.text);
          // A shorthand's name symbol denotes the property, not its value.
          const field=ts.isShorthandPropertyAssignment(p)
            ? 'Projection::borrow('+ctx.shorthand(p).code+')' : projection(ctx,p.initializer,facts);
          members.push('("'+p.name.text+'", '+field+')');
        }
        operations.add('object projection');
        return 'Projection::Object(vec!['+members.join(', ')+'])';
      }
      if (ts.isArrayLiteralExpression(n)) {
        const items=n.elements.map(e=>projection(ctx,e,facts));
        return 'Projection::Array(vec!['+items.join(', ')+'])';
      }
      const filter=iteration(ctx,n,facts,'filter');
      if (filter) return 'Projection::Array('+filter+')';
      const find=iteration(ctx,n,facts,'find');
      if (find) return 'Projection::borrow('+find+')';
      if (ts.isCallExpression(n) && !n.questionDotToken && ts.isPropertyAccessExpression(n.expression) && !n.expression.questionDotToken &&
          ctx.builtin(n.expression.expression,'Reflect',ctx.checker) && n.expression.name.text==='get' && n.arguments.length===2) {
        const obj=ctx.value(n.arguments[0],facts), key=untyped(n.arguments[1]);
        ctx.requireShape(ts.isStringLiteralLike(key) && !((facts.get(obj.key) ?? ctx.all) & ~(ctx.flag.array|ctx.flag.object)));
        return 'Projection::borrow('+ctx.readField(obj,key.text,false,facts).code+')';
      }
      // Bool-valued leaf calls may appear in arbitrary result objects.
      const pred=boolean(ctx,n,facts);
      if (pred) return 'Projection::Bool('+pred.code+')';
      return 'Projection::borrow('+ctx.value(n,facts).code+')';
    }
    const hooks={boolean,condition,flow:flow.observe};
    if (project) { hooks.result=projection; hooks.resultType="Projection<'_>"; }
    const lowered=tryPredicateBody(file,candidate,checker,hooks);
    if (!lowered || !references.size) return;
    const {code,...metadata}=lowered;
    const dependencies=[...references.values()].map(({path,name,start,rust,kind,sites})=>({path,name,start,rust,kind,sites:[...sites.values()]}));
    return {code,row:{...metadata,domain:scope,result:project?'projection':'predicate',dependencies,operations:[...operations].sort()},
      ...flow.result()};
  }
  return attempt(false) ?? attempt(true);
}

const support=`use crate::wire_json::JsonRef;
use crate::native_predicates::{PredicateError, kind_in, field, required_field, text_is, every};

/// A projection keeps absent/undefined distinct from null and leaves unchanged
/// source objects as borrowed arena nodes. New object fields use source order.
pub enum Projection<'a> {
    Undefined, Null, Bool(bool), Number(f64), Text(&'static [u16]),
    Borrowed(JsonRef<'a>), Array(Vec<Self>), Object(Vec<(&'static str, Self)>),
}
impl<'a> Projection<'a> {
    fn borrow(value: Option<JsonRef<'a>>) -> Self {
        value.map_or(Self::Undefined,Self::Borrowed)
    }
}
fn truthy(value: Option<JsonRef<'_>>) -> bool {
    use crate::wire::JsonKind;
    match value.map(JsonRef::kind) {
        None | Some(JsonKind::Null) => false,
        Some(JsonKind::Bool) => value.and_then(JsonRef::boolean) == Some(true),
        Some(JsonKind::Number) => value.and_then(JsonRef::number).is_some_and(|n| n != 0.0 && !n.is_nan()),
        Some(JsonKind::Text) => value.and_then(JsonRef::text).is_some_and(|s| !s.0.is_empty()),
        Some(JsonKind::Array | JsonKind::Object) => true,
    }
}
type Predicate = for<'a> fn(Option<JsonRef<'a>>) -> Result<bool,PredicateError>;

fn array_every(value: Option<JsonRef<'_>>, f: Predicate) -> Result<bool,PredicateError> {
    every(value,|v|f(Some(v)))
}
fn array_some(value: Option<JsonRef<'_>>, f: Predicate) -> Result<bool,PredicateError> {
    for v in value.and_then(JsonRef::items).expect("verified array") { if f(Some(v))? { return Ok(true); } }
    Ok(false)
}
fn array_filter<'a>(value: Option<JsonRef<'a>>, f: Predicate) -> Result<Vec<Projection<'a>>,PredicateError> {
    let mut out = Vec::new();
    for v in value.and_then(JsonRef::items).expect("verified array") {
        if f(Some(v))? { out.push(Projection::Borrowed(v)); }
    }
    Ok(out)
}
fn array_find<'a>(value: Option<JsonRef<'a>>, f: Predicate) -> Result<Option<JsonRef<'a>>,PredicateError> {
    for v in value.and_then(JsonRef::items).expect("verified array") { if f(Some(v))? { return Ok(Some(v)); } }
    Ok(None)
}
`;

export function predicateConsumers(sources,predicateModules,{eligible=sources,occupied=new Map(),...rest}={}) {
  const options={eligible,...rest}, owner=sourceBindings(sources,predicateModules,options);
  const coverage={...inventory(owner,eligible),generated:0,duplicates:0,generatedPredicate:0,generatedProjection:0,filesEmitted:0};
  const modules=new Map(), done=new Set(), seed=new Set(predicateModules.flatMap(r=>r.functions.map(f=>id(r.path,f.name))));
  for (let changed=true;changed;) {
    changed=false;
    for (const [path,candidates] of owner.candidates) {
      if (!eligible.has(path)) continue;
      const file=owner.files.get(path);
      for (const c of candidates) {
        const key=id(path,c.name);
        if (done.has(key)||seed.has(key)||c.fn.parameters.length!==1 || owner.graph.info(path).writes.has('*') ||
            owner.graph.info(path).writes.has(c.name)) continue;
        const found=compileOwner(file,c,owner.checker,n=>owner.resolve(path,n));
        if (!found) continue;
        done.add(key);
        if (occupied.get(path)?.has(c.name)) {coverage.duplicates++; continue;}
        const m=modules.get(path)??{functions:[],codes:[]};
        m.functions.push(found.row); m.codes.push(found.code); modules.set(path,m);
        coverage.generated++;
        if (found.row.result==='projection') coverage.generatedProjection++;
        else {
          coverage.generatedPredicate++;
          const entry={path,name:c.name,start:found.row.start,kind:'consumer',rust:'crate::predicate_consumers::'+wireModuleId(path)+'::'+found.row.symbol,
            yes:found.yes,no:found.no};
          if (owner.register(path,c,entry)) changed=true;
        }
      }
    }
  }
  for (const m of modules.values()) {
    m.rust='#![allow(non_snake_case,unused_parens)]\nuse super::*;\n\n'+m.codes.join('\n\n')+'\n';
    delete m.codes;
  }
  const calls=[...modules.values()].flatMap(m=>m.functions.flatMap(f=>f.dependencies));
  coverage.seedCallSites=calls.filter(d=>d.kind==='predicate').reduce((n,d)=>n+d.sites.length,0);
  coverage.consumerCallSites=calls.filter(d=>d.kind==='consumer').reduce((n,d)=>n+d.sites.length,0);
  coverage.filesEmitted=modules.size;
  return {modules,coverage,support};
}
