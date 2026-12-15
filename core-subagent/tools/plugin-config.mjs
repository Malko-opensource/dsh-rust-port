import ts from 'typescript';
import { pinnedModule } from './remote-errors.mjs';
import { rustString } from './contracts.mjs';
import {settingPattern} from './setting-patterns.mjs';

const outside = Symbol('dynamic configuration schema');
const check = value => { if (!value) throw outside; };
const has = (node, kind) => node.modifiers?.some(mod => mod.kind === kind);
const unwrap = node => ts.isAsExpression(node) || ts.isSatisfiesExpression(node) ||
  ts.isParenthesizedExpression(node) || ts.isTypeAssertionExpression(node) ? unwrap(node.expression) : node;
const kind = ts.SyntaxKind;
const intrinsicKeys = new Set(Object.getOwnPropertyNames(Object.prototype));

function property(prop) {
  check(ts.isPropertyAssignment(prop) && (ts.isIdentifier(prop.name) || ts.isStringLiteral(prop.name) ||
    ts.isNumericLiteral(prop.name)) && prop.name.text.isWellFormed() && prop.name.text !== '__proto__');
  return prop.name.text;
}

function literal(raw, constants, used) {
  const node = unwrap(raw);
  if (ts.isStringLiteralLike(node)) { check(node.text.isWellFormed()); return node.text; }
  if (ts.isNumericLiteral(node)) { const n=Number(node.text); check(Number.isFinite(n)); return n; }
  if (node.kind === kind.TrueKeyword || node.kind === kind.FalseKeyword) return node.kind === kind.TrueKeyword;
  if (node.kind === kind.NullKeyword) return null;
  if (ts.isPropertyAccessExpression(node) && !node.questionDotToken && ts.isIdentifier(node.expression) &&
      node.expression.text==='Number') {
    const name='Number.'+node.name.text;
    check(constants.has(name)); return constants.get(name).value;
  }
  if (ts.isIdentifier(node)) {
    check(constants.has(node.text));
    const item=constants.get(node.text);
    used.add(node.text);
    for (const ref of item.used) used.add(ref);
    return item.value;
  }
  if (ts.isPrefixUnaryExpression(node) && [kind.PlusToken,kind.MinusToken].includes(node.operator)) {
    const n=literal(node.operand,constants,used); check(typeof n==='number');
    return node.operator===kind.MinusToken ? -n : n;
  }
  if (ts.isBinaryExpression(node)) {
    const a=literal(node.left,constants,used), b=literal(node.right,constants,used);
    check(typeof a==='number' && typeof b==='number');
    const op=node.operatorToken.kind;
    const result=op===kind.PlusToken?a+b:op===kind.MinusToken?a-b:op===kind.AsteriskToken?a*b:
      op===kind.SlashToken?a/b:op===kind.AsteriskAsteriskToken?a**b:NaN;
    check(Number.isFinite(result)); return result;
  }
  if (ts.isArrayLiteralExpression(node)) return node.elements.map(n=>literal(n,constants,used));
  if (ts.isObjectLiteralExpression(node)) return Object.fromEntries(node.properties.map(p=>
    [property(p),literal(p.initializer,constants,used)]));
  throw outside;
}

function compileSchema(raw, binding, constants, used, reference, synced, settingsPatterns) {
  const node=unwrap(raw);
  if (!ts.isCallExpression(node)) {
    if (ts.isIdentifier(node) && !constants.has(node.text)) {
      const entry=reference(node.text); check(entry); return entry.schema;
    }
    const value=literal(node,constants,used);
    if (value===null) return {type:'any'};
    check(['string','number','boolean'].includes(typeof value));
    return {type:'const',value,required:true};
  }
  check(!node.questionDotToken && ts.isPropertyAccessExpression(node.expression) && !node.expression.questionDotToken);
  const base=node.expression.expression, method=node.expression.name.text, args=node.arguments;
  const child=n=>compileSchema(n,binding,constants,used,reference,synced,settingsPatterns);
  const data=n=>literal(n,constants,used);
  if (ts.isIdentifier(base) && base.text===binding) {
    if (['string','boolean','number','any','never','natural'].includes(method)) {
      check(args.length===0);
      return method==='natural'?{type:'number',step:1,min:0}:{type:method};
    }
    if (method==='object') {
      check(args.length===1 && ts.isObjectLiteralExpression(args[0]));
      const fields=args[0].properties.map(p=>{
        const key=property(p); check(!intrinsicKeys.has(key)); return [key,child(p.initializer)];
      });
      return {type:method,fields:Object.fromEntries(fields),fallback:{}};
    }
    if (method==='array' || method==='dict') {
      check(args.length===1);
      return {type:method,inner:child(args[0]),fallback:method==='array'?[]:{}};
    }
    if (method==='union') {
      check(args.length===1 && ts.isArrayLiteralExpression(unwrap(args[0])));
      return {type:method,choices:unwrap(args[0]).elements.map(child)};
    }
    if (method==='const') {
      check(args.length===1); const value=data(args[0]);
      check(value===null || ['string','number','boolean'].includes(typeof value));
      return {type:method,value};
    }
    throw outside;
  }
  check(ts.isCallExpression(unwrap(base)) || ts.isIdentifier(unwrap(base)) && reference(unwrap(base).text));
  const schema=child(base);
  if (settingsPatterns && method==='pattern') {
    check(schema.type==='string' && args.length===1 && args[0].kind===kind.RegularExpressionLiteral);
    const pattern=settingPattern(args[0].text);check(pattern);return {...schema,pattern};
  }
  if (synced && method==='volatile') {
    check(!schema.volatile && args.length===0);
    return {...schema,volatile:true};
  }
  if (synced && method==='role') {
    check(args.length>=1 && args.length<=2);
    const [role]=args.map(data);
    return {...schema,secret:role==='secret'};
  }
  if (method==='required' || method==='loose') {
    check(args.length<=1);
    const flag=args.length?data(args[0]):true; check(typeof flag==='boolean');
    return {...schema,[method]:flag};
  }
  if (method==='default') { check(args.length===1); return {...schema,fallback:data(args[0])}; }
  if (['min','max','step'].includes(method)) {
    check(args.length===1); const n=data(args[0]);
    check(typeof n==='number' && (method!=='step' || Number.isSafeInteger(n)));
    return {...schema,[method]:n};
  }
  if (['description','role','comment','link','hidden','collapse','disabled','deprecated','experimental'].includes(method)) {
    // Presentation metadata cannot change JSON input validation. Keep the arguments
    // closed so an initializer with a call or other side effect stays pending.
    args.forEach(data);
    return schema;
  }
  throw outside;
}

function fixedVolatilePaths(schema,blocked=false) {
  if (blocked && schema.volatile) return false;
  if (schema.fields && !Object.values(schema.fields).every(child=>fixedVolatilePaths(child,blocked || schema.volatile))) return false;
  if (schema.inner && !fixedVolatilePaths(schema.inner,true)) return false;
  return !schema.choices || schema.choices.every(child=>fixedVolatilePaths(child,true));
}

export function pluginConfig(path, source, external=()=>undefined, synced=false, settingsPatterns=false) {
  if (!source.includes('@deepseek-ai/schemastery')) return;
  const tree=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true);
  const imports=tree.statements.filter(s=>ts.isImportDeclaration(s) && s.moduleSpecifier.text==='@deepseek-ai/schemastery'
    && !s.importClause?.isTypeOnly && s.importClause?.name);
  if (tree.parseDiagnostics.length || imports.length!==1) return;
  const binding=imports[0].importClause.name.text;
  const constants=new Map(), schemas=[];
  const numberBound = n => ts.isIdentifier(n) && n.text==='Number' && !(
    ts.isPropertyAccessExpression(n.parent) && n.parent.expression===n) || ts.forEachChild(n,numberBound);
  if (!numberBound(tree)) for (const key of ['EPSILON','MAX_VALUE','MIN_VALUE','MAX_SAFE_INTEGER','MIN_SAFE_INTEGER']) {
    constants.set('Number.'+key,{value:Number[key]});
  }
  const locals=new Map(), imported=new Map();
  for (const s of tree.statements) {
    if (!ts.isImportDeclaration(s) || !ts.isStringLiteral(s.moduleSpecifier) || s.importClause?.isTypeOnly) continue;
    const named=s.importClause?.namedBindings;
    if (!named || !ts.isNamedImports(named)) continue;
    for (const e of named.elements) if (!e.isTypeOnly) imported.set(e.name.text,[s.moduleSpecifier.text,(e.propertyName??e.name).text]);
  }
  function referencedOnlyAsSchema(name) {
    function escape(n) {
      if (ts.isIdentifier(n) && n.text===name) {
        // A construction-time helper may be used in a Config/Schema initializer
        // or called to validate a value. Other uses could mutate or export it
        // under a live alias; keep such references outside the closed graph.
        if (n.parent.name===n || ts.isCallExpression(n.parent) && n.parent.expression===n) return false;
        for (let p=n.parent;p && p!==tree;p=p.parent) {
          if (ts.isTypeNode(p)) return false;
          if ((ts.isVariableDeclaration(p) || ts.isPropertyDeclaration(p)) && p.initializer &&
              (p.name.getText(tree)==='Config' || p.name.getText(tree).endsWith('Schema'))) return false;
        }
        return true;
      }
      return ts.forEachChild(n,escape);
    }
    return !escape(tree);
  }
  function add(expr, owner, helper=false) {
    const used=new Set(), refs=new Map();
    function reference(name) {
      const spec=imported.get(name);
      const target=locals.get(name) ?? (spec && external(...spec));
      if (target) refs.set(name,{local:name,path:target.path,owner:target.owner});
      return target;
    }
    try {
      const root=unwrap(expr);
      check(ts.isCallExpression(root) || (ts.isIdentifier(root) && reference(root.text)));
      const schema=compileSchema(root,binding,constants,used,reference,synced,settingsPatterns);
      if (synced) check(fixedVolatilePaths(schema));
      const shareable=helper && referencedOnlyAsSchema(owner);
      const entry={path,owner,schema,binding,helper,shareable,refs:[...refs.values()],constants:[...constants.keys()].filter(n=>used.has(n))};
      schemas.push(entry);
      if (shareable) locals.set(owner,entry);
    } catch (e) { if (e!==outside) throw e; }
  }
  for (const s of tree.statements) {
    if (ts.isVariableStatement(s) && (s.declarationList.flags & ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const) {
      for (const d of s.declarationList.declarations) {
        if (!ts.isIdentifier(d.name) || !d.initializer) continue;
        if (has(s,kind.ExportKeyword) && (d.name.text==='Config' || d.name.text.endsWith('Schema'))) {
          add(d.initializer,d.name.text,d.name.text!=='Config');
        }
        try {
          const used=new Set(), value=literal(d.initializer,constants,used);
          // Keep mutable object and array bindings outside constant substitution.
          if (value===null || typeof value!=='object') constants.set(d.name.text,{value,used});
        } catch (e) { if (e!==outside) throw e; }
      }
    }
    if (ts.isClassDeclaration(s) && s.name && has(s,kind.ExportKeyword) && s.name.text!==binding) {
      for (const p of s.members) if (ts.isPropertyDeclaration(p) && p.name.getText(tree)==='Config' &&
          has(p,kind.StaticKeyword) && p.initializer) add(p.initializer,s.name.text+'.Config');
    }
  }
  return schemas.length?schemas:undefined;
}

// Resolve named schema imports only through pinned workspace exports. Revisit
// a cyclic module in a later pass if another declaration breaks the cycle.
export function configCatalog(paths, sources, packages, synced=false) {
  const selected=[...paths].filter(p=>sources.get(p).includes('@deepseek-ai/schemastery'));
  const eligible=new Set(selected), entries=new Map();
  let changed;
  do {
    changed=false;
    for (const path of selected) {
      const refs=pluginConfig(path,sources.get(path).toString('utf8'),(spec,name)=>{
        const source=pinnedModule(sources,packages,spec,path);
        return eligible.has(source) && entries.get(source)?.find(e=>e.shareable && e.owner===name);
      },synced);
      if (refs && refs.length>(entries.get(path)?.length??0)) { entries.set(path,refs); changed=true; }
    }
  } while (changed);
  return entries;
}

const nativeNumber = n => {
  const b=Buffer.alloc(8); b.writeDoubleBE(n);
  return 'f64::from_bits(0x'+b.toString('hex')+')';
};
function nativeValue(value) {
  if (value===null) return 'Value::Null';
  if (typeof value==='number') return 'Value::from('+nativeNumber(value)+')';
  if (typeof value==='boolean') return 'Value::Bool('+value+')';
  if (typeof value==='string') return 'Value::from('+rustString(value)+')';
  if (Array.isArray(value)) return 'Value::Array(vec!['+value.map(nativeValue).join(', ')+'])';
  const fields=Object.entries(value).map(([k,v])=>'('+rustString(k)+'.into(), '+nativeValue(v)+')');
  return fields.length?'Value::Object(Map::from_iter(['+fields.join(', ')+']))':'Value::Object(Map::new())';
}
function nativeNode(schema) {
  const type='Kind::'+schema.type[0].toUpperCase()+schema.type.slice(1);
  let kind=type;
  if (schema.type==='object') {
    const pairs=Object.entries(schema.fields).map(([k,v])=>'('+rustString(k)+'.into(), '+nativeNode(v)+')');
    kind+=' { fields: '+(pairs.length?'IndexMap::from(['+pairs.join(',\n')+'])':'IndexMap::new()')+' }';
  }
  if (schema.inner) kind+=' { inner: Box::new('+nativeNode(schema.inner)+') }';
  if (schema.type==='const') kind+=' { value: '+nativeValue(schema.value)+' }';
  if (schema.type==='union') kind+=' { choices: vec!['+schema.choices.map(nativeNode).join(', ')+'] }';
  const fields=[];
  for (const key of ['required','loose','volatile','secret']) if (schema[key]) fields.push(key+': true');
  for (const key of ['min','max','step']) if (Object.hasOwn(schema,key)) fields.push(key+': Some('+nativeNumber(schema[key])+')');
  if (Object.hasOwn(schema,'fallback')) fields.push('fallback: Some('+nativeValue(schema.fallback)+')');
  if (schema.pattern) fields.push('pattern: Some(('+rustString(schema.pattern.literal)+', regex::Regex::new('+rustString(schema.pattern.rust)+').expect("compiled settings pattern")))');
  const base='Node::new('+kind+')';
  return fields.length?'Node { '+fields.join(', ')+', ..'+base+' }':base;
}

export function nativeConfigCatalog(entries,lookup='lookup') {
  const code=['// Generated from the pinned plugin configuration declarations.','fn '+lookup+'(path: &str, owner: &str) -> Option<&\'static Node> {',
    '    match (path, owner) {'];
  for (const [path, owners] of entries) for (const {owner,schema} of owners) {
    code.push('        ('+rustString(path)+', '+rustString(owner)+') => {',
      '            static RULE: LazyLock<Node> = LazyLock::new(|| '+nativeNode(schema)+');',
      '            Some(&RULE)','        }');
  }
  return [...code,'        _ => None,','    }','}',''].join('\n');
}
