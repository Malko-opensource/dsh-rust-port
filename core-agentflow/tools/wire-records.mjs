import ts from 'typescript';
import {recursiveJsonAlias} from './recursive-json.mjs';
import {recordStructures} from './wire-structure.mjs';

const nameOf = node => node?.name && ts.isIdentifier(node.name) ? node.name.text : undefined;
// Nesting names use a separate Rust namespace prefix and a length boundary, so a
// user field or alias containing another field's spelling cannot collide.
const nested = (owner, role) => 'N_' + owner.length + '_' + owner + '_' + role;
const publicName = name => /^[A-Za-z_][A-Za-z0-9_]*$/.test(name);
const exported = node => node.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword);
const nil = node => ts.isLiteralTypeNode(node) && node.literal.kind === ts.SyntaxKind.NullKeyword;
const rustString = value => '"' + [...value].map(c => c === '"' || c === '\\' ? '\\' + c :
  c.codePointAt(0) < 32 || c.codePointAt(0) === 127 ? '\\u{' + c.codePointAt(0).toString(16) + '}' : c).join('') + '"';

export function stringIndexedAccess(node) {
  const keys = [];
  while (ts.isParenthesizedTypeNode(node) || ts.isIndexedAccessTypeNode(node)) {
    if (ts.isParenthesizedTypeNode(node)) {
      node = node.type;
    } else {
      if (!ts.isLiteralTypeNode(node.indexType) || !ts.isStringLiteral(node.indexType.literal)) return;
      keys.unshift(node.indexType.literal.text);
      node = node.objectType;
    }
  }
  if (keys.length && ts.isTypeReferenceNode(node) && ts.isIdentifier(node.typeName) && !node.typeArguments) {
    return { name: node.typeName.text, keys };
  }
}

// Translate the declared JSON surface only. Keep object methods, open index
// signatures with mixed properties, non-JSON recursion and value-level imports pending for their own rules.
export function wireRecords(path, text, importedType = () => undefined, finiteDomain = () => undefined, importedFields = () => undefined, augmented = () => false, session = {}) {
  const file = typeof text === 'string' ? ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true) : text;
  if (file.parseDiagnostics.length || !ts.isExternalModule(file)) return;
  const imports = new Map(), declarations = new Map(), ready = new Map(), building = new Set();
  for (const item of file.statements) {
    if (ts.isImportDeclaration(item) && item.importClause?.namedBindings && ts.isNamedImports(item.importClause.namedBindings)) {
      for (const spec of item.importClause.namedBindings.elements) {
        imports.set(spec.name.text,{path:item.moduleSpecifier.text,name:(spec.propertyName ?? spec.name).text});
      }
    }
    if (ts.isTypeAliasDeclaration(item) || ts.isInterfaceDeclaration(item)) {
      const name = nameOf(item);
      if (name && publicName(name)) declarations.set(name, declarations.has(name) ? null : item);
    }
  }
  const shadowed = new Set([...declarations.keys(), ...imports.keys()]);
  for (const stmt of file.statements) {
    if (stmt.name && ts.isIdentifier(stmt.name)) shadowed.add(stmt.name.text);
    if (ts.isImportDeclaration(stmt)) {
      if (stmt.importClause?.name) shadowed.add(stmt.importClause.name.text);
      const binding = stmt.importClause?.namedBindings;
      if (binding && ts.isNamespaceImport(binding)) shadowed.add(binding.name.text);
    }
  }
  const synthetic = new Map();
  function addSynthetic(rust, payload) {
    if (shadowed.has(rust)) return false;
    shadowed.add(rust);
    declarations.set(rust, ts.factory.createTypeAliasDeclaration(undefined, rust, undefined, payload));
    return true;
  }
  for (const { event, payload, rust, sourceStart } of session.events ?? []) {
    if (addSynthetic(rust, payload)) synthetic.set(rust, { event, sourceStart });
  }
  const requested = (session.indices ?? []).filter(({ rust, payload }) => addSynthetic(rust, payload));
  const ambiguous=new Set(imports.keys());
  for(const s of file.statements){
    if(s.name&&ts.isIdentifier(s.name)&&!ts.isInterfaceDeclaration(s)&&!ts.isTypeAliasDeclaration(s))ambiguous.add(s.name.text);
    if(ts.isImportDeclaration(s)){
      if(s.importClause?.name)ambiguous.add(s.importClause.name.text);
      if(s.importClause?.namedBindings&&ts.isNamespaceImport(s.importClause.namedBindings))ambiguous.add(s.importClause.namedBindings.name.text);
    }
  }
  const structure=recordStructures(declarations,imports,shadowed,importedFields,augmented,finiteDomain,ambiguous);
  const recordFields=new Map(), indexing=new Set();
  function indexedField(node) {
    if (ts.isParenthesizedTypeNode(node)) return indexedField(node.type);
    if (!ts.isIndexedAccessTypeNode(node) || !ts.isLiteralTypeNode(node.indexType)
      || !ts.isStringLiteral(node.indexType.literal)) return;
    let object = node.objectType;
    if (ts.isIndexedAccessTypeNode(object) || ts.isParenthesizedTypeNode(object)) {
      while (ts.isParenthesizedTypeNode(object)) object = object.type;
      if (ts.isIndexedAccessTypeNode(object)) {
        const field = indexedField(object);
        if (!field || structure.target(field)) return;
        object = field.type;
      }
    }
    const key = node.indexType.literal.text;
    const field = structure.members(object)?.find(member => member.name.text === key);
    return field && ts.isPropertySignature(field) && !field.questionToken && field.type ? field : undefined;
  }
  function stringChoices(type) {
    if (!type) return;
    const values = ts.isUnionTypeNode(type) ? type.types : [type];
    if (values.every(n => ts.isLiteralTypeNode(n) && ts.isStringLiteral(n.literal) && n.literal.text.isWellFormed())) {
      return [...new Set(values.map(n => n.literal.text))];
    }
  }
  // Flatten named local sums before choosing the discriminant. Keep an alias to a
  // single record as its existing Rust type so the same payload can be reused.
  function variants(type, seen = new Set()) {
    if (ts.isParenthesizedTypeNode(type)) return variants(type.type,seen);
    if (ts.isUnionTypeNode(type)) {
      const arms = type.types.map(t => variants(t,seen));
      return arms.every(Boolean) ? arms.flat() : undefined;
    }
    if (ts.isTypeLiteralNode(type)) return [{node:type,members:type.members}];
    if (ts.isIntersectionTypeNode(type)) {
      const members=structure.members(type);
      if(members)return [{node:type,members}];
      const parts=type.types.map(t=>variants(t,seen));
      if(!parts.every(Boolean))return;
      // One discriminated union plus object fields shared by every variant.
      // Independent unions need a multi-key discriminator.
      const axes=parts.filter(group=>group.length>1);
      if(axes.length!==1)return;
      const rows=[];
      for(const arm of axes[0]){
        const fields=structure.unique(parts.flatMap(group=>(group===axes[0]?arm:group[0]).members));
        if(!fields)return;
        rows.push({node:ts.factory.createTypeLiteralNode(fields),members:fields});
      }
      return rows;
    }
    if(ts.isTypeReferenceNode(type) && (type.typeArguments || imports.has(type.typeName.text))){
      const members=structure.members(type);
      return members && [{node:type,members}];
    }
    if (!ts.isTypeReferenceNode(type) || !ts.isIdentifier(type.typeName) || type.typeArguments) return;
    const decl = declarations.get(type.typeName.text);
    if (!decl || decl.typeParameters || seen.has(decl)) return;
    if (ts.isInterfaceDeclaration(decl)) {
      const members = inherited(decl) ?? structure.interfaceMembers(decl);
      return members && [{node:type,members}];
    }
    const arms = variants(decl.type,new Set([...seen,decl]));
    return arms?.length === 1 ? [{node:type,members:arms[0].members}] : arms;
  }
  function tagged(type, owner, inner) {
    const arms = variants(type);
    if (!arms || arms.length < 2) return;
    const tags = arms.map(({members}) => {
      const fields = new Map();
      for (const member of members) {
        if (!ts.isPropertySignature(member) || member.questionToken ||
            !(ts.isIdentifier(member.name) || ts.isStringLiteral(member.name))) continue;
        const choices = stringChoices(member.type);
        if (choices) fields.set(member.name.text,choices);
        else if (member.type && ts.isLiteralTypeNode(member.type)) {
          const kind = member.type.literal.kind;
          if (kind === ts.SyntaxKind.TrueKeyword || kind === ts.SyntaxKind.FalseKeyword) fields.set(member.name.text,[kind === ts.SyntaxKind.TrueKeyword]);
        }
      }
      return fields;
    });
    // One required field must distinguish every arm independently of declaration order.
    const key = [...tags[0].keys()].find(name => {
      if (!tags.every(t => t.has(name))) return false;
      const values = tags.flatMap(t => t.get(name));
      return values.every(value => typeof value === typeof values[0]) && new Set(values).size === values.length;
    });
    if (key === undefined) return;
    const cases = [], factories = [];
    const boolean = typeof tags[0].get(key)[0] === 'boolean';
    for (const [i,arm] of arms.entries()) {
      const variant = 'V'+i;
      const fields = [];
      const payloadName = nested(owner,variant);
      const payload = ts.isTypeLiteralNode(arm.node) ? record(arm.members,payloadName,inner,fields) : lower(arm.node,payloadName,inner);
      if (!payload) return;
      const values = tags[i].get(key);
      if (fields.length && values.length === 1 && (boolean || /^[a-z][A-Za-z0-9_]*$/.test(values[0]))) {
        const params = fields.filter(f=>f.name !== key).map(f=>f.id+': '+(f.optional ? 'MaybeMissing<'+f.target+'>' : f.target));
        const tag = fields.find(f=>f.name === key);
        const literal = boolean ? 'crate::wire::LiteralBool::<'+values[0]+'>' : tag.target+'::V0';
        const members = fields.map(f=>f===tag ? f.id+': '+literal : f.id);
        factories.push('    pub fn from_'+values[0]+'('+params.join(', ')+') -> Self { Self::'+variant+'('+payload+' { '+members.join(', ')+' }) }');
      }
      cases.push(variant+'('+payload+') => ['+values.map(boolean ? String : rustString).join(', ')+']');
    }
    inner.push('crate::tagged_wire_union!('+owner+', '+rustString(key)+(boolean ? ', bool;' : ',')+'\n    '+cases.join(',\n    ')+',\n);');
    if (factories.length) inner.push('impl '+owner+' {\n'+factories.join('\n')+'\n}');
    return owner;
  }
  function safeInteger(node) {
    if (!ts.isLiteralTypeNode(node)) return;
    const expr = node.literal;
    const negative = ts.isPrefixUnaryExpression(expr) && expr.operator === ts.SyntaxKind.MinusToken;
    const number = negative ? expr.operand : expr;
    if (!ts.isNumericLiteral(number)) return;
    const value = Number(number.text) * (negative ? -1 : 1);
    if (Number.isSafeInteger(value)) return value;
  }
  function jsonKind(node, seen = new Set()) {
    if (ts.isParenthesizedTypeNode(node) || ts.isTypeOperatorNode(node) && node.operator === ts.SyntaxKind.ReadonlyKeyword) return jsonKind(node.type,seen);
    if (node.kind === ts.SyntaxKind.StringKeyword || ts.isLiteralTypeNode(node) && ts.isStringLiteral(node.literal)) return 'Text';
    if (node.kind === ts.SyntaxKind.BooleanKeyword || ts.isLiteralTypeNode(node) && [ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.FalseKeyword].includes(node.literal.kind)) return 'Bool';
    if (node.kind === ts.SyntaxKind.NumberKeyword || safeInteger(node) !== undefined) return 'Number';
    if (ts.isArrayTypeNode(node) || ts.isTupleTypeNode(node)) return 'Array';
    if (ts.isTypeLiteralNode(node)) return 'Object';
    if ((ts.isIntersectionTypeNode(node) || ts.isTypeReferenceNode(node) && node.typeArguments) && structure.members(node)) return 'Object';
    if (ts.isUnionTypeNode(node)) {
      const kinds = node.types.map(arm => jsonKind(arm,seen));
      return kinds[0] && kinds.every(kind => kind === kinds[0]) ? kinds[0] : undefined;
    }
    if (!ts.isTypeReferenceNode(node) || !ts.isIdentifier(node.typeName)) return;
    const name=node.typeName.text, args=node.typeArguments;
    if (!shadowed.has(name) && args) {
      if (name==='Readonly' && args.length===1) return jsonKind(args[0],seen);
      if ((name==='Array' || name==='ReadonlyArray') && args.length===1) return 'Array';
      if (name==='Record' && args.length===2 && args[0].kind===ts.SyntaxKind.StringKeyword) return 'Object';
    }
    const decl=declarations.get(name);
    if (!decl || args || decl.typeParameters || seen.has(decl)) return;
    if (ts.isInterfaceDeclaration(decl)) return 'Object';
    return jsonKind(decl.type,new Set([...seen,decl]));
  }
  function shapeUnion(node,owner,inner) {
    const groups=new Map();
    for (const arm of node.types) {
      const kind=jsonKind(arm);
      if (!kind) return;
      if (!groups.has(kind)) groups.set(kind,[]);
      groups.get(kind).push(arm);
    }
    if (groups.size<2) return;
    const variants=[], definitions=[];
    for (const [kind,arms] of groups) {
      const payload=arms.length===1 ? arms[0] : ts.factory.createUnionTypeNode(arms);
      const target=lower(payload,nested(owner,kind),definitions);
      if (!target) return;
      variants.push(kind+'('+target+')');
    }
    inner.push(...definitions,'crate::wire_shape_union!('+owner+', '+variants.join(', ')+');');
    return owner;
  }
  function lower(node, owner, inner) {
    if (!node) return;
    if (ts.isParenthesizedTypeNode(node) || ts.isTypeOperatorNode(node) && node.operator === ts.SyntaxKind.ReadonlyKeyword) return lower(node.type,owner,inner);
    if (nil(node)) return '()';
    if (node.kind === ts.SyntaxKind.StringKeyword) return 'WireText';
    if (node.kind === ts.SyntaxKind.BooleanKeyword) return 'bool';
    if (node.kind === ts.SyntaxKind.NumberKeyword) return 'WireNumber';
    const integer=safeInteger(node);
    if (integer!==undefined) return 'crate::wire::LiteralInteger<'+integer+'>'; 
    if (ts.isLiteralTypeNode(node) && node.literal.kind === ts.SyntaxKind.TrueKeyword) return 'True';
    if (ts.isLiteralTypeNode(node) && node.literal.kind === ts.SyntaxKind.FalseKeyword) return 'False';
    if (ts.isUnionTypeNode(node) && node.types.some(nil)) {
      const rest = node.types.filter(t => !nil(t));
      if (!rest.length) return;
      const base = rest.length === 1 ? rest[0] : ts.factory.createUnionTypeNode(rest);
      const target = lower(base,nested(owner,'present'),inner); return target && 'Nullable<' + target + '>';
    }
    if (ts.isTupleTypeNode(node)) {
      if (node.elements.length===2) {
        const [head,tail]=node.elements;
        const first=ts.isNamedTupleMember(head)?head.type:head;
        const rest=ts.isRestTypeNode(tail)||ts.isNamedTupleMember(tail)&&tail.dotDotDotToken ? tail.type : undefined;
        if (!head.questionToken && !head.dotDotDotToken && !tail.questionToken && rest && ts.isArrayTypeNode(rest) &&
            first.getText(file)===rest.elementType.getText(file)) {
          const member=lower(first,nested(owner,'item'),inner);
          return member && 'crate::wire::NonEmpty<'+member+'>';
        }
      }
      if (node.elements.length > 16) return;
      if (!node.elements.length) return '[crate::wire::Never; 0]';
      const items = [];
      for (const [i,item] of node.elements.entries()) {
        const named = ts.isNamedTupleMember(item);
        if (named && (item.dotDotDotToken || item.questionToken)) return;
        const target = lower(named ? item.type : item,nested(owner,'item'+i),inner);
        if (!target) return;
        items.push(target);
      }
      return '('+items.join(', ')+',)';
    }
    if (ts.isTypeReferenceNode(node) && ts.isIdentifier(node.typeName) && !shadowed.has(node.typeName.text)) {
      const args = node.typeArguments;
      if (node.typeName.text === 'Readonly' && args?.length === 1) return lower(args[0],owner,inner);
      if (node.typeName.text === 'Record' && args?.length === 2 && args[0].kind === ts.SyntaxKind.StringKeyword) {
        return dictionary(args[1],owner,inner);
      }
    }
    const array = ts.isArrayTypeNode(node) ? node.elementType : ts.isTypeReferenceNode(node) && ts.isIdentifier(node.typeName) &&
      !shadowed.has(node.typeName.text) && ['Array','ReadonlyArray'].includes(node.typeName.text) &&
      node.typeArguments?.length === 1 ? node.typeArguments[0] : undefined;
    if (array) { const target = lower(array,nested(owner,'item'),inner); return target && 'Vec<' + target + '>'; }
    if (ts.isTypeReferenceNode(node) && ts.isIdentifier(node.typeName) && !node.typeArguments) {
      const name = node.typeName.text;
      if (declarations.has(name)) return build(name) && 'T_' + name;
      const ref = imports.get(name); if (ref) return importedType(ref.path,ref.name);
    }
    if (ts.isTypeLiteralNode(node)) return record(node.members,owner,inner);
    if (ts.isIndexedAccessTypeNode(node) && ts.isLiteralTypeNode(node.indexType) && ts.isStringLiteral(node.indexType.literal)) {
      const access = stringIndexedAccess(node);
      const reference = access && !declarations.has(access.name) && imports.get(access.name);
      const linked = reference && session.importedIndex?.(reference.path, reference.name, access.keys);
      if (linked) return linked;
      const field = indexedField(node);
      if(!field || indexing.has(node))return;
      indexing.add(node);
      try{return structure.target(field) ?? lower(field.type,owner,inner);}
      finally{indexing.delete(node);}
    }
    if (ts.isIntersectionTypeNode(node) || ts.isTypeReferenceNode(node) && node.typeArguments) {
      const fields=structure.members(node);
      return fields ? record(fields,owner,inner) : ts.isIntersectionTypeNode(node) ? tagged(node,owner,inner) : undefined;
    }
    const values = stringChoices(node);
    if (values) {
      inner.push('crate::wire_choices!(' + owner + ', ' + values.map((v,i) => 'V' + i + ' => ' + rustString(v)).join(', ') + ');');
      return owner;
    }
    if (ts.isUnionTypeNode(node)) {
      // Expand only finite named sets whose declaration and defining owner
      // are both known. Preserve direct string-choice and nominal types above.
      const domains=node.types.map(arm=>{
        if (ts.isTypeReferenceNode(arm) && ts.isIdentifier(arm.typeName) && !arm.typeArguments) {
          const name=arm.typeName.text, ref=imports.get(name);
          if (ref) return finiteDomain(ref.path,ref.name)?.values;
          if (declarations.has(name)) return finiteDomain(null,name)?.values;
        }
        return stringChoices(arm);
      });
      if (domains.every(Boolean)) {
        const choices=[...new Set(domains.flat())];
        inner.push('crate::wire_choices!('+owner+', '+choices.map((v,i)=>'V'+i+' => '+rustString(v)).join(', ')+');');
        return owner;
      }
      const integers = [...new Set(node.types.map(safeInteger))];
      if (!integers.includes(undefined)) {
        inner.push('crate::wire_integer_choices!('+owner+', '+integers.map((n,i)=>'V'+i+' => '+n).join(', ')+');');
        return owner;
      }
      return shapeUnion(node,owner,inner) ?? tagged(node,owner,inner);
    }
  }
  function dictionary(value,owner,inner) {
    const target = value.kind === ts.SyntaxKind.NeverKeyword ? 'crate::wire::Never' : lower(value,nested(owner,'value'),inner);
    return target && 'crate::wire::WireMap<'+target+'>';
  }
  function record(members, owner, inner, exposedFields) {
    if (!members?.length) return;
    if (members.length === 1 && ts.isIndexSignatureDeclaration(members[0])) {
      const index = members[0];
      if (index.parameters.length !== 1 || index.parameters[0].type?.kind !== ts.SyntaxKind.StringKeyword || !index.type) return;
      return dictionary(index.type,owner,inner);
    }
    const seen = new Set(), fields = [];
    for (const m of members) {
      if (!ts.isPropertySignature(m) || !(ts.isIdentifier(m.name) || ts.isStringLiteral(m.name)) || !m.type ||
          !m.name.text.isWellFormed() || seen.has(m.name.text)) return;
      seen.add(m.name.text);
      let id = 'f_' + m.name.text.replace(/[^A-Za-z0-9_]/g,'_');
      while (fields.some(f => f.id === id)) id += '_';
      let type = m.type;
      if (m.questionToken && ts.isUnionTypeNode(type)) {
        const rest = type.types.filter(t => t.kind !== ts.SyntaxKind.UndefinedKeyword);
        if (!rest.length) return;
        type = rest.length === 1 ? rest[0] : ts.factory.createUnionTypeNode(rest);
      }
      const target = structure.target(m) ?? lower(type,nested(owner,id),inner);
      if (!target) return;
      fields.push({id,target,optional:Boolean(m.questionToken),name:m.name.text});
    }
    if (exposedFields) exposedFields.push(...fields);
    recordFields.set(owner,fields.map(({target},i)=>({member:members[i],target})));
    inner.push('crate::named_wire_record!(' + owner + ' {\n' + fields.map(f => {
      const attrs = 'rename = ' + rustString(f.name) + (f.optional ? ', default, skip_serializing_if = "MaybeMissing::is_missing"' : ', deserialize_with = "serde::Deserialize::deserialize"');
      return '    #[serde(' + attrs + ')]\n    pub ' + f.id + ': ' + (f.optional ? 'MaybeMissing<' + f.target + '>' : f.target) + ',';
    }).join('\n') + '\n});');
    return owner;
  }
  function inherited(decl, chain = new Set()) {
    if (chain.has(decl) || decl.typeParameters) return;
    const next = new Set([...chain,decl]), fields = [];
    for (const clause of decl.heritageClauses ?? []) {
      for (const ref of clause.types) {
        if (ref.typeArguments || !ts.isIdentifier(ref.expression)) return;
        const parent = declarations.get(ref.expression.text);
        if (!parent || !ts.isInterfaceDeclaration(parent)) return;
        const base = inherited(parent,next); if (!base) return;
        fields.push(...base);
      }
    }
    return [...fields,...decl.members];
  }
  function build(name) {
    if (ready.has(name)) return ready.get(name);
    const decl = declarations.get(name);
    if (!decl || decl.typeParameters || building.has(name)) return;
    building.add(name);
    try {
      const inner = [], owner = 'T_' + name;
      const type = importedType(null,name) ?? (ts.isInterfaceDeclaration(decl) ? record(inherited(decl) ?? structure.interfaceMembers(decl),owner,inner)
        : recursiveJsonAlias(decl,declarations,shadowed) ? 'crate::wire_json::WireJson' : lower(decl.type,owner,inner) ?? finiteDomain(null,name)?.rust);
      if (!type) return;
      if (type !== owner) inner.push('pub type ' + owner + ' = ' + type + ';');
      ready.set(name,inner); return inner;
    } finally { building.delete(name); }
  }
  const types = [...declarations].filter(([name,decl]) => decl && exported(decl) && build(name)).map(([name]) => name);
  const events = [...synthetic].filter(([name]) => build(name)).map(([name, source]) => ({
    ...source, type: 'T_' + name, constructor: 'event_' + name,
  }));
  const indices = new Map(requested.filter(({ rust }) => build(rust)).map(({ key, rust }) => [key, 'T_' + rust]));
  if (!types.length && !events.length && !indices.size) return;
  const whole = file.statements.every(stmt => ts.isImportDeclaration(stmt) && stmt.importClause?.isTypeOnly ||
    ts.isExportDeclaration(stmt) && !stmt.moduleSpecifier && stmt.exportClause?.elements?.length === 0 ||
    (ts.isTypeAliasDeclaration(stmt) || ts.isInterfaceDeclaration(stmt)) && !stmt.modifiers?.some(m=>m.kind === ts.SyntaxKind.DefaultKeyword) &&
      (!exported(stmt) || types.includes(nameOf(stmt))));
  const code = ['#![allow(non_camel_case_types, non_snake_case, unused_imports)]',
    'use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};', ...[...ready.values()].flat(), ''].join('\n');
  const fields=new Map();
  function layoutOf(name,seen=new Set()){
    if(seen.has(name)||augmented(name))return;
    const decl=declarations.get(name);
    if(!decl || !structure.members(ts.factory.createTypeReferenceNode(name)))return;
    const direct=recordFields.get('T_'+name);
    if(direct)return direct;
    if(!ts.isTypeAliasDeclaration(decl))return;
    let type=decl.type;
    while(ts.isParenthesizedTypeNode(type) || ts.isTypeReferenceNode(type) && ts.isIdentifier(type.typeName) &&
      type.typeName.text==='Readonly' && !shadowed.has('Readonly') && type.typeArguments?.length===1)
      type=ts.isParenthesizedTypeNode(type)?type.type:type.typeArguments[0];
    if(!ts.isTypeReferenceNode(type) || !ts.isIdentifier(type.typeName) || type.typeArguments)return;
    const ref=imports.get(type.typeName.text);
    return ref?importedFields(ref.path,ref.name):layoutOf(type.typeName.text,new Set([...seen,name]));
  }
  for(const name of types){
    const layout=layoutOf(name);
    if(layout)fields.set(name,layout);
  }
  const eventCode = events.map(({ event, type, constructor }) => {
    const units = Array.from({ length: event.length }, (_, i) => event.charCodeAt(i));
    return 'pub fn ' + constructor + '(payload: &' + type + ') -> Result<crate::sqlite_sessions::SessionEventInput, String> {\n' +
      '    crate::sqlite_sessions::SessionEventInput::from_payload(crate::wire::WireText(vec![' +
      units.join(', ') + ']), payload)\n}';
  });
  return { code: eventCode.length ? code + '\n' + eventCode.join('\n\n') + '\n' : code, types, whole, fields, indices,
    ...(events.length && { events }) };
}
