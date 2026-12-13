import ts from 'typescript';
import {binding,preloadChecker} from './electron-forwarding-shape.mjs';
import {rustString} from './contracts.mjs';

// The pattern has lexical slots for locals, three imported owners, and eight
// diagnostic strings. Tokens, operators, loop/throw order and indexing are fixed.
const shape=`function unpack(value: Json, limit: number): readonly number[] {
  if (!Array.isArray(value)) throw new Failure('array')
  const output: number[] = []
  let ranged = false
  for (const entry of value) {
    if (!Array.isArray(entry)) {
      output.push(count(entry, 'member'))
      continue
    }
    if (entry.length !== 2) throw new Failure('pair')
    const first = count(entry[0], 'start')
    const last = count(entry[1], 'end')
    if (first > last || last >= limit || last - first + 1 > limit - output.length) {
      throw new Failure('limit')
    }
    for (let at = first; at <= last; at += 1) output.push(at)
    ranged = true
  }
  const seen = new Set<number>()
  for (const item of output) {
    if (item >= limit || seen.has(item)) {
      throw new Failure('unique')
    }
    seen.add(item)
  }
  if (ranged && output.some((item, index) => index > 0 && item <= (output[index - 1] as number))) {
    throw new Failure('order')
  }
  return output
}`;
const tree=text=>ts.createSourceFile('shape.ts',text,ts.ScriptTarget.Latest,true);
const form=tree(shape),bound=src=>preloadChecker(new Map([[src.fileName,src]]));
const formChecker=bound(form);
function sourcesFor(fn,src,resolve) {
  const check=bound(src),locals=new Map(),targets=new Set(),owners=new Map(),strings=new Map();
  const candidates=new Set(['Json','Failure','count']);
  function matches(pattern,actual) {
    if(pattern.kind!==actual.kind)return false;
    if(ts.isIdentifier(pattern)){
      if(ts.isPropertyAccessExpression(pattern.parent)&&pattern.parent.name===pattern)return pattern.text===actual.text;
      const decl=binding(pattern,formChecker),target=binding(actual,check);
      if(decl){
        if(!target)return false;
        if(locals.has(decl))return locals.get(decl)===target;
        if(targets.has(target))return false;
        locals.set(decl,target);targets.add(target);return true;
      }
      if(!candidates.has(pattern.text))return pattern.text===actual.text&&!target;
      if(!target||!ts.isImportSpecifier(target))return false;
      const clause=target.parent.parent,mod=clause.parent;
      const value=resolve(mod.moduleSpecifier.text,(target.propertyName??target.name).text);
      if(value?.kind!==pattern.text || (pattern.text==='Json')!==Boolean(clause.isTypeOnly||target.isTypeOnly) ||
        pattern.text!=='Json'&&!/^crate::[a-zA-Z0-9_:]+$/.test(value.rust))return false;
      if(owners.has(pattern.text)&&owners.get(pattern.text)!==value.rust)return false;
      owners.set(pattern.text,value.rust);return true;
    }
    if(ts.isStringLiteral(pattern)){strings.set(pattern.text,actual.text);return true;}
    if(ts.isNumericLiteral(pattern))return Number(pattern.text)===Number(actual.text);
    // Semicolons are optional on statements. In a for header they separate the
    // initializer/condition/increment, which must all be present in both trees.
    const children=n=>n.getChildren().filter(t=>t.kind!==ts.SyntaxKind.SemicolonToken);
    const left=children(pattern),right=children(actual);
    return left.length===right.length&&left.every((child,index)=>matches(child,right[index]));
  }
  return matches(form.statements[0],fn)?{owners,strings}:undefined;
}

// The live caller has verified a dense row number, so limit is also bounded by
// the number of already observed events. All admitted JS counts fit in u64.
export function inclusiveRangeDecoder(src,name,resolve) {
  if(!ts.isExternalModule(src)||src.parseDiagnostics.length)return;
  const functions=src.statements.filter(s=>ts.isFunctionDeclaration(s)&&s.name?.text===name);
  if(functions.length!==1)return;
  const proof=sourcesFor(functions[0],src,resolve);if(!proof)return;
  const text=key=>{const s=proof.strings.get(key);
    return s.isWellFormed()?'crate::wire::WireText::from('+rustString(s)+')':
      'crate::wire::WireText(vec!['+Array.from({length:s.length},(_,i)=>s.charCodeAt(i)).join(', ')+'])';
  };
  const fail=key=>proof.owners.get('Failure')+'(Some(&'+text(key)+'), None)';
  const count=(value,key)=>proof.owners.get('count')+'('+value+', &'+text(key)+'.0)?';
  return [
    '/// Expand a physical event reference list after the reader verifies its sequence.',
    'pub(crate) fn decode_sequence_ranges(value: JsonRef<\'_>, limit: usize) -> Result<Vec<usize>, crate::error_classes::NativeError> {',
    '    let entries = value.items().ok_or_else(|| '+fail('array')+')?;',
    '    let mut output = Vec::new();',
    '    let mut ranged = false;',
    '    for entry in entries {',
    '        let Some(mut pair) = entry.items() else {',
    '            output.push('+count('Some(entry)','member')+');',
    '            continue;',
    '        };',
    '        if pair.len() != 2 { return Err('+fail('pair')+'); }',
    '        let first = '+count('pair.next()','start')+';',
    '        let last = '+count('pair.next()','end')+';',
    '        if first > last || last >= limit as u64 || output.len() > limit || last - first + 1 > (limit - output.len()) as u64 {',
    '            return Err('+fail('limit')+');',
    '        }',
    '        output.extend(first..=last);',
    '        ranged = true;',
    '    }',
    '    let mut seen = std::collections::HashSet::new();',
    '    for &item in &output {',
    '        if item >= limit as u64 || !seen.insert(item) { return Err('+fail('unique')+'); }',
    '    }',
    '    if ranged && output.windows(2).any(|pair| pair[1] <= pair[0]) { return Err('+fail('order')+'); }',
    '    Ok(output.into_iter().map(|item| item as usize).collect())',
    '}',
  ].join('\n');
}
