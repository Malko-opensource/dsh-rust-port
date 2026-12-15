import ts from 'typescript';
import {units} from './language.mjs';
import {preloadChecker} from './electron-forwarding-shape.mjs';
import {blob} from './native-host-types.mjs';

const T = ts.TypeFlags;
const rustType = {text:'Vec<u16>', number:'f64', boolean:'bool', null:'()', undefined:'()'};
const variant = {text:'Text', number:'Number', boolean:'Boolean', null:'Null', undefined:'Undefined'};
const order = Object.keys(variant);
const key = parts => parts.map(s=>variant[s]).join('Or');
const rust = parts => parts.length===1 ? rustType[parts[0]] : key(parts);
const range = n => [n.getStart(),n.end];

function types(type) {
  const kinds = new Set();
  for (const part of type.isUnion() ? type.types : [type]) {
    if (part.flags & (T.Enum | T.EnumLiteral)) return;
    if (part.flags & (T.String | T.StringLiteral | T.TemplateLiteral)) kinds.add('text');
    else if (part.flags & (T.Number | T.NumberLiteral)) kinds.add('number');
    else if (part.flags & (T.Boolean | T.BooleanLiteral)) kinds.add('boolean');
    else if (part.flags & T.Null) kinds.add('null');
    else if (part.flags & T.Undefined) kinds.add('undefined');
    else return;
  }
  return order.filter(k=>kinds.has(k));
}

function strip(node) {
  while (ts.isParenthesizedExpression(node)) node=node.expression;
  return node;
}
// Require the base and every member to have a declaration in this source file.
// Getters and optional chaining are evaluated by the operand reader at its own position.
function ownedRead(node, file, checker) {
  node=strip(node);
  if (!ts.isIdentifier(node) && !ts.isPropertyAccessExpression(node)) return false;
  if (ts.isPropertyAccessExpression(node) && !ownedRead(node.expression,file,checker)) return false;
  const point=ts.isIdentifier(node)?node:node.name;
  const symbol=checker.getSymbolAtLocation(point), declarations=symbol?.declarations;
  return !!declarations?.length && !(symbol.flags & ts.SymbolFlags.Alias) && declarations.every(d=>
    d.getSourceFile()===file && (ts.isParameter(d)||ts.isVariableDeclaration(d)||ts.isBindingElement(d)||
      ts.isPropertySignature(d)||ts.isPropertyDeclaration(d)||ts.isPropertyAssignment(d)||ts.isGetAccessorDeclaration(d)));
}
function constant(n) {
  if (ts.isStringLiteralLike(n)) return n.text;
  if (ts.isNumericLiteral(n)) return String(Number(n.text));
  if (n.kind===ts.SyntaxKind.TrueKeyword) return 'true';
  if (n.kind===ts.SyntaxKind.FalseKeyword) return 'false';
  if (n.kind===ts.SyntaxKind.NullKeyword) return 'null';
}

function whole(node, slots, checker) {
  let body=node;
  while (ts.isParenthesizedExpression(body.parent)) body=body.parent;
  let fn=body.parent;
  if (ts.isReturnStatement(fn)&&fn.expression===body&&ts.isBlock(fn.parent)&&fn.parent.statements.length===1) fn=fn.parent.parent;
  else if (!ts.isArrowFunction(fn)||fn.body!==body) return;
  if (!ts.isFunctionDeclaration(fn)&&!ts.isFunctionExpression(fn)&&!ts.isArrowFunction(fn)&&!ts.isMethodDeclaration(fn)) return;
  if (fn.asteriskToken || fn.typeParameters?.length || fn.modifiers?.some(x=>x.kind===ts.SyntaxKind.AsyncKeyword || ts.isDecorator(x))) return;
  const point=fn.name ?? (ts.isVariableDeclaration(fn.parent)||ts.isPropertyAssignment(fn.parent)?fn.parent.name:undefined);
  if (!point||!ts.isIdentifier(point)) return;
  const params=[];
  for (const p of fn.parameters) {
    if (!ts.isIdentifier(p.name)||p.name.text==='this'||p.initializer||p.dotDotDotToken||p.modifiers?.length||!p.type) return;
    const kinds=types(checker.getTypeAtLocation(p.name));
    if (!kinds?.length) return;
    params.push({name:p.name.text,kinds,symbol:checker.getSymbolAtLocation(p.name)});
  }
  const reads=[];
  for(const slot of slots) {
    if (!slot.kinds) continue;
    const n=strip(slot.expression);
    const index=ts.isIdentifier(n)?params.findIndex(p=>p.symbol===checker.getSymbolAtLocation(n)):-1;
    if(index<0||key(slot.kinds)!==key(params[index].kinds))return;
    reads.push(index);
  }
  return {name:point.text,range:range(fn),params:params.map(({symbol,...p})=>p),reads};
}

function append(kind,value,indent) {
  const statement={
    text:'text.extend('+value+');',
    boolean:'text.extend((if '+value+' { "true" } else { "false" }).encode_utf16());',
    number:'text.extend(crate::scalar_ops::number_text('+value+').encode_utf16());',
    null:'text.extend("null".encode_utf16());',
    undefined:'text.extend("undefined".encode_utf16());',
  }[kind];
  return indent+statement;
}
function emit(sites, enums) {
  const lines=['// Source-local untagged templates. Operand readers run once, from left to right.'];
  for (const parts of enums.values()) {
    lines.push('#[derive(Clone)]','pub enum '+key(parts)+' {');
    for(const k of parts) lines.push('    '+variant[k]+(rustType[k]==='()'?'':'('+rustType[k]+')')+',');
    lines.push('}');
  }
  for(const site of sites) {
    const reads=site.slots.filter(s=>s.kinds);
    lines.push('pub fn '+site.id+'<E>(',...reads.map((s,i)=>'    read_'+i+': impl FnOnce() -> Result<'+rust(s.kinds)+', E>,'),
      ') -> Result<Vec<u16>, E> {','    let mut text = Vec::new();');
    let index=0;
    const literal=chars=>{if(chars.length)lines.push('    text.extend_from_slice(&['+chars.join(', ')+']);');};
    literal(site.head);
    for(const slot of site.slots) {
      if (!slot.kinds) literal(slot.constant);
      else {
        const parts=slot.kinds, value='value_'+index;
        lines.push('    let '+(parts.length===1&&rustType[parts[0]]==='()'?'_':value)+' = read_'+index+'()?;');
        if(parts.length===1) lines.push(append(parts[0],value,'    '));
        else {
          lines.push('    match '+value+' {');
          for(const k of parts) {
            const payload=rustType[k]!=='()';
            lines.push('        '+key(parts)+'::'+variant[k]+(payload?'(v)':'')+' => {');
            lines.push(append(k,'v','            '),'        }');
          }
          lines.push('    }');
        }
        index++;
      }
      literal(slot.tail);
    }
    lines.push('    Ok(text)','}');
    const fn=site.function;
    if(fn) {
      lines.push('pub fn function_'+fn.range[0]+'('+fn.params.map((p,i)=>(fn.reads.includes(i)?'':'_')+'p'+i+': '+rust(p.kinds)).join(', ')+') -> Vec<u16> {');
      const operands=fn.reads.map(i=>'|| Ok(p'+i+(rust(fn.params[i].kinds)==='Vec<u16>'||fn.params[i].kinds.length>1?'.clone()':'')+')');
      lines.push('    match '+site.id+'::<std::convert::Infallible>('+operands.join(', ')+') {',
        '        Ok(text) => text,','        Err(never) => match never {},','    }','}');
    }
  }
  return lines.join('\n')+'\n';
}

export function primitiveTemplateSites(path, raw, {occupied=[], ownedFunctions=[]}={}) {
  const source=raw.toString();
  if (!source.includes('${')) return;
  const file=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);
  if (file.parseDiagnostics.length) return;
  const skip=[...occupied], owned=new Set(ownedFunctions);
  for(const node of file.statements) {
    if(ts.isFunctionDeclaration(node)&&owned.has(node.name?.text)) skip.push(range(node));
    if(ts.isVariableStatement(node)) for(const d of node.declarationList.declarations) {
      if(ts.isIdentifier(d.name)&&owned.has(d.name.text)) skip.push(range(d));
    }
  }
  const candidates=[];
  function collect(n) {
    if (ts.isTaggedTemplateExpression(n)) return;
    if (ts.isTemplateExpression(n)) candidates.push(n);
    ts.forEachChild(n,collect);
  }
  collect(file);
  if (!candidates.length) return;
  const checker=preloadChecker(new Map([[path,file]]),{strict:true});
  const sites=[],enums=new Map();
  for (const n of candidates) {
    const [start,end]=range(n);
    if (skip.some(([a,b])=>a<end&&start<b)) continue;
    const slots=[];
    for (const span of n.templateSpans) {
      const e=strip(span.expression), literal=constant(e);
      const slot={range:range(span.expression),tail:units(span.literal.text)};
      if(literal!==undefined) slots.push({...slot,constant:units(literal),expression:e});
      else {
        if(!ownedRead(e,file,checker)) break;
        const kinds=types(checker.getTypeAtLocation(e));
        if(!kinds?.length) break;
        slots.push({...slot,kinds,expression:e,read:ts.isIdentifier(e)?'binding':'member'});
      }
    }
    if(slots.length!==n.templateSpans.length) continue;
    const fn=whole(n,slots,checker);
    for(const parts of [...slots.map(s=>s.kinds),...fn?.params.map(p=>p.kinds)??[]]) {
      if(parts?.length>1)enums.set(key(parts),parts);
    }
    sites.push({id:'template_'+start,range:[start,end],head:units(n.head.text),slots:slots.map(({expression,...s})=>s),
      ...(fn&&{function:fn})});
  }
  if(!sites.length) return;
  return {path,gitBlob:blob(raw),sites,code:emit(sites,enums),whole:false};
}
