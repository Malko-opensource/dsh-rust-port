import ts from 'typescript';
import {units} from './language.mjs';
import {propertyReaderInput} from './native-property-readers.mjs';
import {stringPartsExpression,partsType} from './scalar-string-parts.mjs';
import {scalarRegex,rustPattern} from './scalar-regex.mjs';

const number = 'number', string = 'string', boolean = 'boolean';
const rustType = {number:'f64',boolean:'bool',string:'Vec<u16>'};
const kind = ts.SyntaxKind;
const unsupported = Symbol('outside the scalar fragment');
export { unsupported as unsupportedScalarBody };
const requireShape = condition => { if (!condition) throw unsupported; };
const expr = (type, code, borrowed = false) => ({type,code,borrowed});
const own = value => value.borrowed ? '(' + value.code + ').to_vec()' : value.code;
const ref = value => value.borrowed ? value.code : '(' + value.code + ').as_slice()';
const typed = (value, type) => { requireShape(value.type === type); return type === string ? ref(value) : value.code; };
const truth = v => v.type===partsType ? '{ let _ = &('+v.code+'); true }' : v.type === boolean ? v.code : v.type === string ? '(!('+ref(v)+').is_empty())' : 'crate::scalar_ops::truth('+v.code+')';
const simpleName = n => n && ts.isIdentifier(n) && /^[a-zA-Z_][a-zA-Z0-9_]*$/.test(n.text);
const isExport = n => !!n.modifiers?.some(m => m.kind === kind.ExportKeyword);
const normal = n => !n.modifiers?.some(m => m.kind !== kind.ExportKeyword);
const isConst = n => ts.isVariableStatement(n) && (n.declarationList.flags & ts.NodeFlags.BlockScoped) === ts.NodeFlags.Const;
const localDeclaration = n => isConst(n) || ts.isVariableStatement(n) && (n.declarationList.flags & ts.NodeFlags.BlockScoped) === ts.NodeFlags.Let;
const scalarType = n => ({[kind.StringKeyword]:string,[kind.BooleanKeyword]:boolean,[kind.NumberKeyword]:number})[n?.kind];
function literalUnionType(node) {
  if (!node || !ts.isUnionTypeNode(node)) return;
  const types = node.types.map(type => ts.isLiteralTypeNode(type) && literal(type.literal)?.type);
  if (types[0] && types.every(type => type === types[0])) return types[0];
}
function literal(n) {
  if (!n) return;
  if (ts.isStringLiteralLike(n)) {
    const code = n.text.length === 0 ? '(&[] as &[u16])' : '&[' + units(n.text).map(u => u + 'u16').join(', ') + '][..]';
    return expr(string, code, true);
  }
  if (n.kind === kind.TrueKeyword || n.kind === kind.FalseKeyword) return expr(boolean,String(n.kind===kind.TrueKeyword));
  const neg = ts.isPrefixUnaryExpression(n) && n.operator === kind.MinusToken;
  const num = neg ? n.operand : n;
  if (ts.isNumericLiteral(num)) {
    const bytes=Buffer.alloc(8); bytes.writeDoubleBE((neg ? -1 : 1)*Number(num.text));
    return expr(number,'f64::from_bits(0x'+bytes.toString('hex')+')');
  }
}
const binary = new Map([
  [kind.PlusToken,'+'],[kind.MinusToken,'-'],[kind.AsteriskToken,'*'],[kind.SlashToken,'/'],[kind.PercentToken,'%'],
  [kind.EqualsEqualsEqualsToken,'=='],[kind.ExclamationEqualsEqualsToken,'!='],[kind.LessThanToken,'<'],
  [kind.GreaterThanToken,'>'],[kind.LessThanEqualsToken,'<='],[kind.GreaterThanEqualsToken,'>='],
  [kind.AmpersandAmpersandToken,'&&'],[kind.BarBarToken,'||'],
]);

// The scope includes all local names before lowering. Earlier uses of a later
// const must not accidentally resolve to a same-named module constant or built-in.
export function lowerScalarFunction(candidate, constants, functions, moduleNames, regexNames, patterns, aggregate) {
  const {node, name, exported, returnTypes} = candidate;
  requireShape(normal(node) && !node.asteriskToken && !node.typeParameters && node.body);
  const allowNumberFromText = node.getSourceFile?.()?.fileName && propertyReaderInput(node.getSourceFile().fileName);
  let result=aggregate?.type ?? scalarType(node.type) ?? literalUnionType(node.type);
  if (!result && returnTypes && node.type && ts.isTypeReferenceNode(node.type) &&
      !node.type.typeArguments && ts.isIdentifier(node.type.typeName)) {
    result = returnTypes.get(node.type.typeName.text);
  }
  requireShape(!node.type || result);
  const scope=new Map(constants), locals=new Set(), usedConstants=new Set(), calls=new Set();
  const usedPatterns = new Set(), usedRegexNames = new Set();
  const params=node.parameters.map(p=>{
    const type=scalarType(p.type);
    requireShape(type && simpleName(p.name) && !p.modifiers && !p.initializer && !p.questionToken && !p.dotDotDotToken);
    const name=p.name.text;
    requireShape(name!=='this' && !locals.has(name));
    locals.add(name);
    scope.set(name,{...expr(type,'p_'+name,type===string), stable:true});
    return {name,type};
  });
  function statements(body, env, depth) {
    const lines=[], here=new Set(depth===0 ? locals : []);
    for (const stmt of body) if (localDeclaration(stmt)) for (const d of stmt.declarationList.declarations) {
      const names = ts.isArrayBindingPattern(d.name)
        ? d.name.elements.filter(element => !ts.isOmittedExpression(element)).map(element => element.name)
        : [d.name];
      for (const binding of names) {
        requireShape(simpleName(binding) && !here.has(binding.text));
        here.add(binding.text);
        env.set(binding.text, undefined);
      }
    }
    let returned=false;
    function branch(stmt) {
      return statements(ts.isBlock(stmt) ? stmt.statements : [stmt], new Map(env),depth+1);
    }
    for (const stmt of body) {
      requireShape(!returned);
      if (localDeclaration(stmt)) {
        const mutable = !isConst(stmt);
        for (const d of stmt.declarationList.declarations) {
          requireShape(d.initializer && !d.exclamationToken);
          const val=lower(d.initializer,env);
          if (ts.isArrayBindingPattern(d.name)) {
            requireShape(!mutable && !d.type && val.type === partsType);
            const elements = d.name.elements
              .map((element, index) => ({ element, index }))
              .filter(({ element }) => !ts.isOmittedExpression(element));
            requireShape(elements.length && elements.every(({ element }) =>
              simpleName(element.name) && !element.dotDotDotToken && !element.propertyName && element.initializer
            ));
            const parts = 'parts_' + elements[0].element.name.text;
            lines.push('let ' + parts + ' = &(' + val.code + ');');
            for (const { element, index } of elements) {
              const name = element.name.text, local = 'v_' + name;
              const fallback = lower(element.initializer, env);
              requireShape(fallback.type === string);
              lines.push('let ' + local + ' = ' + parts + '.get(' + index +
                ').cloned().unwrap_or_else(|| ' + own(fallback) + ');');
              env.set(name, { ...expr(string, local + '.as_slice()', true), stable: true });
            }
            continue;
          }
          if(val.type===partsType)requireShape(!mutable&&!val.stable);
          requireShape(!d.type || scalarType(d.type)===val.type);
          const id='v_'+d.name.text;
          lines.push('let '+(mutable ? 'mut ' : '')+id+' = '+own(val)+';');
          const binding=val.type===string ? expr(string,id+'.as_slice()',true) : expr(val.type,id);
          env.set(d.name.text,{...binding,assign:mutable ? id : undefined,stable:!mutable});
        }
      } else if (ts.isExpressionStatement(stmt)) {
        const n=stmt.expression;
        if (ts.isPostfixUnaryExpression(n) || ts.isPrefixUnaryExpression(n)) {
          const v=ts.isIdentifier(n.operand) && env.get(n.operand.text);
          requireShape(v?.assign && v.type===number && [kind.PlusPlusToken,kind.MinusMinusToken].includes(n.operator));
          lines.push(v.assign+(n.operator===kind.PlusPlusToken?' += ':' -= ')+'1.0;');
        } else {
          requireShape(ts.isBinaryExpression(n) && ts.isIdentifier(n.left));
          const v=env.get(n.left.text), right=lower(n.right,env), op=n.operatorToken.kind;
          requireShape(v?.assign && v.type===right.type);
          if(op===kind.EqualsToken) lines.push(v.assign+' = '+own(right)+';');
          else {
            const sign=new Map([[kind.PlusEqualsToken,'+='],[kind.MinusEqualsToken,'-='],[kind.AsteriskEqualsToken,'*='],[kind.SlashEqualsToken,'/=']]).get(op);
            requireShape(sign && v.type===number);
            lines.push(v.assign+' '+sign+' '+right.code+';');
          }
        }
      } else if (ts.isForOfStatement(stmt)) {
        const list=stmt.initializer;
        requireShape(!stmt.awaitModifier && ts.isVariableDeclarationList(list) && (list.flags & ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const && list.declarations.length===1);
        const variable=list.declarations[0];
        requireShape(simpleName(variable.name) && !variable.initializer && !variable.type);
        const name=variable.name.text, id='it_'+name, scope=new Map(env);
        scope.set(name,undefined); // The iteration binding is in its TDZ in the iterable expression.
        const source=lower(stmt.expression,scope);
        if (source.type === partsType) {
          scope.set(name, { ...expr(string, id + '.as_slice()', true), stable: true });
          const loop=statements(ts.isBlock(stmt.statement)?stmt.statement.statements:[stmt.statement],scope,depth+1);
          lines.push('for ' + id + ' in &(' + source.code + ') {\n' + indent(loop.lines.join('\n')) + '\n}');
          continue;
        }
        requireShape(source.type===string);
        scope.set(name,expr(string,id,true));
        const loop=statements(ts.isBlock(stmt.statement)?stmt.statement.statements:[stmt.statement],scope,depth+1);
        const borrow=source.borrowed && (source.stable || source.constant);
        lines.push('{\n    let iterable = '+(borrow ? ref(source) : own(source))+';\n    for '+id+' in crate::scalar_ops::code_points('+(borrow ? 'iterable' : '&iterable')+') {\n'+indent(indent(loop.lines.join('\n')))+'\n    }\n}');
      } else if (ts.isReturnStatement(stmt) && stmt.expression) {
        if(aggregate){
          lines.push('return '+aggregate.expression(stmt.expression,n=>lower(n,env),own)+';');
          returned=true;continue;
        }
        const val=lower(stmt.expression,env);
        requireShape(val.type!==partsType);
        result ??= val.type;
        requireShape(val.type===result);
        lines.push('return '+own(val)+';'); returned=true;
      } else if (ts.isIfStatement(stmt)) {
        const cond=truth(lower(stmt.expression,env)), yes=branch(stmt.thenStatement);
        const no=stmt.elseStatement && branch(stmt.elseStatement);
        lines.push('if '+cond+' {\n'+indent(yes.lines.join('\n'))+'\n}'+(no?' else {\n'+indent(no.lines.join('\n'))+'\n}':''));
        returned=yes.returned && Boolean(no?.returned);
      } else if (ts.isSwitchStatement(stmt)) {
        const value = lower(stmt.expression, env);
        requireShape(value.type !== partsType);
        const clauses = stmt.caseBlock.clauses;
        requireShape(clauses.length > 0 && ts.isDefaultClause(clauses.at(-1)) &&
          clauses.slice(0, -1).every(ts.isCaseClause));
        const conditions = [], arms = [];
        for (const clause of clauses) {
          if (ts.isCaseClause(clause)) {
            const label = clause.expression;
            requireShape(literal(label) || ts.isIdentifier(label) && env.get(label.text)?.constant);
            const test = typed(lower(label, env), value.type);
            const matched = value.type === string ? 'switch_value.as_slice()' : 'switch_value';
            conditions.push(matched + ' == ' + test);
            if (!clause.statements.length) continue;
          }
          // Nonempty arms must return. This also excludes shared switch-scope declarations.
          requireShape(clause.statements.length === 1 && ts.isReturnStatement(clause.statements[0]));
          const arm = branch(clause.statements[0]);
          requireShape(arm.returned);
          if (ts.isDefaultClause(clause)) {
            arms.push(...arm.lines);
          } else {
            arms.push('if ' + conditions.join(' || ') + ' {\n' + indent(arm.lines.join('\n')) + '\n}');
            conditions.length = 0;
          }
        }
        lines.push('{\n' + indent(['let switch_value = ' + own(value) + ';', ...arms].join('\n')) + '\n}');
        returned = true;
      } else throw unsupported;
    }
    return {lines,returned};
  }
  function patternAt(node, env, use) {
    const named = ts.isIdentifier(node) && !env.has(node.text) && regexNames.get(node.text);
    const literal = named || (ts.isRegularExpressionLiteral(node) && node.text);
    if (!literal) return;
    const shape = scalarRegex(literal);
    requireShape(shape && !(named && shape.global && use === 'test') &&
      !(use === 'replaceAll' && !shape.global));
    let pattern = patterns.get(literal);
    if (!pattern) {
      pattern = {...shape, id:'pattern_'+patterns.size};
      patterns.set(literal,pattern);
    }
    usedPatterns.add(literal);
    if (named) usedRegexNames.add(node.text);
    return pattern;
  }

  function replacement(node, env) {
    if (!ts.isArrowFunction(node)) return typed(lower(node,env),string);
    const p = node.parameters[0], body = node.body;
    requireShape(!node.modifiers && !node.typeParameters && node.parameters.length===1 &&
      simpleName(p.name) && !p.initializer && !p.dotDotDotToken && !p.questionToken &&
      ts.isTemplateExpression(body) && body.templateSpans.every(span=>
        ts.isIdentifier(span.expression) && span.expression.text === p.name.text));
    // Callback text is literal. Escape dollars before representing its match insertions as $&.
    let text = body.head.text.split('$').join('$$');
    for (const span of body.templateSpans) text += '$&'+span.literal.text.split('$').join('$$');
    return ref(literal(ts.factory.createStringLiteral(text)));
  }

  function lower(n,env) {
    const lit=literal(n);
    if(lit)return lit;
    const parts=stringPartsExpression(n,env,{lower,typed,truth,own,expr,need:requireShape});
    if(parts)return parts;
    if(ts.isTemplateExpression(n)) {
      const emit=['let mut template_units = Vec::<u16>::new();'];
      function appendText(text) {
        if(text) emit.push('template_units.extend_from_slice('+ref(literal(ts.factory.createStringLiteral(text)))+');');
      }
      appendText(n.head.text);
      for(const span of n.templateSpans) {
        const v=lower(span.expression,env);
        if(v.type===string)emit.push('template_units.extend_from_slice('+ref(v)+');');
        else if(v.type===number)emit.push('template_units.extend(crate::scalar_ops::number_text('+v.code+').encode_utf16());');
        else {
          requireShape(v.type===boolean);
          emit.push('template_units.extend((if '+v.code+' { "true" } else { "false" }).encode_utf16());');
        }
        appendText(span.literal.text);
      }
      return expr(string,'{ '+emit.join(' ')+' template_units }');
    }
    if(ts.isParenthesizedExpression(n))return lower(n.expression,env);
    if(ts.isIdentifier(n)) {
      const value=env.get(n.text);
      requireShape(value);
      if(value.constant)usedConstants.add(n.text);
      return value;
    }
    if(ts.isPrefixUnaryExpression(n)){
      const v=lower(n.operand,env);
      if(n.operator===kind.ExclamationToken)return expr(boolean,'(!'+truth(v)+')');
      requireShape(n.operator===kind.MinusToken || n.operator===kind.PlusToken);
      return expr(number,n.operator===kind.MinusToken?'(-'+typed(v,number)+')':typed(v,number));
    }
    if(ts.isConditionalExpression(n)){
      const cond=truth(lower(n.condition,env)), yes=lower(n.whenTrue,env), no=lower(n.whenFalse,env);
      requireShape(yes.type===no.type&&yes.type!==partsType);
      return expr(yes.type,'(if '+cond+' { '+own(yes)+' } else { '+own(no)+' })');
    }
    if(ts.isBinaryExpression(n)){
      const op=binary.get(n.operatorToken.kind), a=lower(n.left,env), b=lower(n.right,env);
      requireShape(op && a.type===b.type && a.type!==partsType);
      if ((op==='&&' || op==='||') && a.type!==boolean) {
        const left=expr(a.type,'left',a.type===string);
        if (a.type===string) left.code = 'left.as_slice()';
        const takeLeft=op==='||' ? truth(left) : '(!'+truth(left)+')';
        return expr(a.type,'{ let left = '+own(a)+'; if '+takeLeft+' { left } else { '+own(b)+' } }');
      }
      if(op==='+' && a.type===string) return expr(string,'['+ref(a)+', '+ref(b)+'].concat()');
      const comparison=['==','!=','<','<=','>','>='].includes(op);
      if(!comparison)requireShape(a.type===(['&&','||'].includes(op)?boolean:number));
      return expr(comparison?boolean:a.type,'('+typed(a,a.type)+' '+op+' '+typed(b,a.type)+')');
    }
    if(ts.isTemplateExpression(n)){
      const parts=[ref(literal(ts.factory.createStringLiteral(n.head.text)))];
      for(const span of n.templateSpans){
        const value=lower(span.expression,env);
        parts.push(typed(value,string),ref(literal(ts.factory.createStringLiteral(span.literal.text))));
      }
      return expr(string,'['+parts.join(', ')+'].concat()');
    }
    if(ts.isPropertyAccessExpression(n) && !n.questionDotToken && n.name.text==='length') {
      return expr(number,'(('+typed(lower(n.expression,env),string)+').len() as f64)');
    }
    requireShape(ts.isCallExpression(n) && !n.typeArguments && !n.questionDotToken);
    const callee=n.expression;
    if (ts.isPropertyAccessExpression(callee) && !callee.questionDotToken) {
      const op=callee.name.text;
      if (op==='test' && n.arguments.length===1) {
        const pattern=patternAt(callee.expression,env,op);
        requireShape(pattern);
        return expr(boolean,pattern.id+'().test('+typed(lower(n.arguments[0],env),string)+')');
      }
      if (op==='search' && n.arguments.length===1) {
        const pattern=patternAt(n.arguments[0],env,op);
        requireShape(pattern);
        return expr(number,pattern.id+'().search('+typed(lower(callee.expression,env),string)+')');
      }
      if ((op==='replace' || op==='replaceAll') && n.arguments.length===2) {
        const receiver=typed(lower(callee.expression,env),string);
        const pattern=patternAt(n.arguments[0],env,op);
        const substitute=replacement(n.arguments[1],env);
        if (pattern) return expr(string,pattern.id+'().replace('+receiver+', '+substitute+', '+pattern.global+')');
        const needle=typed(lower(n.arguments[0],env),string);
        return expr(string,'crate::scalar_pattern::replace_text('+receiver+', '+needle+', '+substitute+', '+(op==='replaceAll')+')');
      }
    }
    const args=n.arguments.map(arg=>lower(arg,env));
    if(ts.isIdentifier(callee)) {
      if(allowNumberFromText&&callee.text==='Number'&&!env.has('Number')&&!moduleNames.has('Number')&&args.length===1&&args[0].type===string)
        return expr(number,'crate::scalar_ops::number_from_units('+ref(args[0])+')');
      const fn=functions.get(callee.text);
      requireShape(fn && !env.has(callee.text) && args.length===fn.params.length);
      calls.add(callee.text);
      return expr(fn.type,'f_'+callee.text+'('+args.map((v,i)=>typed(v,fn.params[i].type)).join(', ')+')');
    }
    requireShape(ts.isPropertyAccessExpression(callee) && !callee.questionDotToken);
    const op=callee.name.text, base=callee.expression;
    if(ts.isIdentifier(base) && !env.has(base.text) && !moduleNames.has(base.text)) {
      if(base.text==='Buffer' && op==='byteLength') {
        const encoding=n.arguments[1];
        requireShape(args.length===1 || args.length===2 && ts.isStringLiteralLike(encoding) && ['utf8','utf-8'].includes(encoding.text.toLowerCase()));
        return expr(number,'crate::scalar_ops::utf8_byte_length('+typed(args[0],string)+')');
      }
      if(base.text==='Math' && ['min','max'].includes(op)) {
        return expr(number,'crate::scalar_ops::'+op+'(&['+args.map(a=>typed(a,number)).join(', ')+'])');
      }
      if (base.text==='Number' && ['isInteger','isSafeInteger'].includes(op)) {
        requireShape(args.length===1);
        if(args[0].type!==number) return expr(boolean,'{ let _ = '+args[0].code+'; false }');
        return expr(boolean,'crate::scalar_ops::'+(op==='isInteger'?'integer':'safe_integer')+'('+args[0].code+')');
      }
      const intrinsic={
        Math:{abs:'abs',floor:'floor',ceil:'ceil',trunc:'trunc'},Number:{isFinite:'is_finite',isNaN:'is_nan'}
      };
      const method=Object.hasOwn(intrinsic,base.text) && Object.hasOwn(intrinsic[base.text],op) && intrinsic[base.text][op];
      if(method) {
        requireShape(args.length===1);
        return expr(base.text==='Math'?number:boolean,'('+typed(args[0],number)+').'+method+'()');
      }
    }
    const receiver=typed(lower(base,env),string);
    if(['startsWith','endsWith','includes','indexOf','lastIndexOf'].includes(op)){
      requireShape(args.length>=1 && args.length<=2);
      const needle=typed(args[0],string);
      if (args.length===2) {
        const position=typed(args[1],number);
        if (op==='startsWith' || op==='endsWith') return expr(boolean,'crate::scalar_ops::at_edge('+receiver+', '+needle+', '+position+', '+(op==='endsWith')+')');
        const index='crate::scalar_ops::index_from('+receiver+', '+needle+', '+position+', '+(op==='lastIndexOf')+')';
        return expr(op==='includes'?boolean:number,op==='includes'?'('+index+' >= 0.0)':index);
      }
      if(op==='startsWith' || op==='endsWith')return expr(boolean,'('+receiver+').'+(op==='startsWith'?'starts_with':'ends_with')+'('+needle+')');
      const index='crate::scalar_ops::index('+receiver+', '+needle+', '+String(op==='lastIndexOf')+')';
      return expr(op==='includes'?boolean:number,op==='includes'?'('+index+' >= 0.0)':index);
    }
    if (op==='charCodeAt' || op==='charAt') {
      requireShape(args.length<=1);
      const position=args.length ? typed(args[0],number) : '0.0';
      return op==='charAt' ? expr(string,'crate::scalar_ops::char_at('+receiver+', '+position+').to_vec()') :
        expr(number,'crate::scalar_ops::char_code_at('+receiver+', '+position+')');
    }
    if(op==='slice' || op==='substring'){
      requireShape(args.length<=2);
      const nums=args.map(a=>typed(a,number));
      return expr(string,'crate::scalar_ops::'+op+'('+receiver+', '+(nums[0]??'0.0')+', '+(nums.length===2?'Some('+nums[1]+')':'None')+').to_vec()');
    }
    const trimMethod = new Map([
      ['trim','trim'], ['trimStart','trim_start'], ['trimLeft','trim_start'],
      ['trimEnd','trim_end'], ['trimRight','trim_end'],
    ]).get(op);
    requireShape(trimMethod && !args.length);
    return expr(string,'crate::scalar_ops::'+trimMethod+'('+receiver+').to_vec()');
  }
  const body=statements(ts.isBlock(node.body) ? node.body.statements : [ts.factory.createReturnStatement(node.body)],scope,0);
  requireShape(body.returned);
  const signature=params.map(p=>'p_'+p.name+': '+(p.type===string?'&[u16]':rustType[p.type])).join(', ');
  const code=(exported?'pub':'pub(crate)')+' fn f_'+name+'('+signature+') -> '+(aggregate?.rust??rustType[result])+' {\n'+indent(body.lines.join('\n'))+'\n}';
  return {name,params,type:result,exported,constants:[...usedConstants],calls:[...calls],patterns:[...usedPatterns],regexNames:[...usedRegexNames],code};
}
function indent(text){return text.split('\n').map(line=>'    '+line).join('\n');}

export function scalarFunctions(path,source) {
  const tree=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true);
  if(tree.parseDiagnostics.length || !ts.isExternalModule(tree)) return;
  const constants=new Map(), functions=new Map(), names=new Set(), duplicates=new Set(), candidates=[];
  const regexNames = new Map(), patterns = new Map(), returnTypes = new Map();
  const declared = name => { if(names.has(name))duplicates.add(name); names.add(name); };
  function bindings(n){
    if(ts.isIdentifier(n))declared(n.text);
    else if(ts.isBindingPattern(n))for(const part of n.elements)if(ts.isBindingElement(part))bindings(part.name);
  }
  for(const stmt of tree.statements) {
    if(stmt.name && ts.isIdentifier(stmt.name))declared(stmt.name.text);
    if (ts.isTypeAliasDeclaration(stmt) && !stmt.typeParameters) {
      const type = literalUnionType(stmt.type);
      if (type) returnTypes.set(stmt.name.text, type);
    }
    if(ts.isImportDeclaration(stmt) && stmt.importClause) {
      const c=stmt.importClause;
      if(c.name)declared(c.name.text);
      if(c.namedBindings && ts.isNamespaceImport(c.namedBindings))declared(c.namedBindings.name.text);
      else if(c.namedBindings)for(const s of c.namedBindings.elements)declared(s.name.text);
    }
    if(ts.isVariableStatement(stmt))for(const d of stmt.declarationList.declarations) {
      bindings(d.name);
      if (isConst(stmt) && normal(stmt) && simpleName(d.name) && !d.type && !d.exclamationToken && d.initializer && ts.isArrowFunction(d.initializer)) {
        candidates.push({node:d.initializer,name:d.name.text,exported:isExport(stmt)});
      }
      if (isConst(stmt) && !stmt.modifiers && simpleName(d.name) && !d.type && d.initializer &&
          ts.isRegularExpressionLiteral(d.initializer)) regexNames.set(d.name.text,d.initializer.text);
      const v=literal(d.initializer);
      if(!isConst(stmt) || !normal(stmt) || !simpleName(d.name) || !v || (d.type && scalarType(d.type)!==v.type))continue;
      constants.set(d.name.text,{...v,code:'C_'+d.name.text,constant:true,value:v.code,exported:isExport(stmt)});
    }
    if(ts.isFunctionDeclaration(stmt) && simpleName(stmt.name))candidates.push({node:stmt,name:stmt.name.text,exported:isExport(stmt)});
  }
  for(const name of duplicates) { constants.delete(name); regexNames.delete(name); returnTypes.delete(name); }
  // A private regexp may have mutable lastIndex or a replaced test method.
  // Only fresh literals and private constants used solely in these operations qualify.
  function inspectRegexUse(node) {
    if (ts.isIdentifier(node) && regexNames.has(node.text)) {
      const p=node.parent;
      const declaration=ts.isVariableDeclaration(p) && p.name===node && p.initializer &&
        ts.isRegularExpressionLiteral(p.initializer) && p.initializer.text === regexNames.get(node.text);
      const test=ts.isPropertyAccessExpression(p) && p.expression===node && p.name.text==='test' &&
        ts.isCallExpression(p.parent) && p.parent.expression===p && !scalarRegex(regexNames.get(node.text))?.global;
      if (!declaration && !test) regexNames.delete(node.text);
    }
    ts.forEachChild(node,inspectRegexUse);
  }
  if (regexNames.size) inspectRegexUse(tree);
  let previous;
  do {
    previous=functions.size;
    for(const fn of candidates) {
      if(duplicates.has(fn.name) || functions.has(fn.name))continue;
      try{functions.set(fn.name,lowerScalarFunction({...fn,returnTypes},constants,functions,names,regexNames,patterns));}
      catch(error){if(error!==unsupported)throw error;}
    }
  }while(previous!==functions.size);
  if(!functions.size)return;
  const needed=new Set([...functions.values()].flatMap(f=>f.constants));
  for(const [n,c] of constants)if(c.exported)needed.add(n);
  const output=['#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]'];
  for(const name of needed){
    const c=constants.get(name), type=c.type===string?'&[u16]':rustType[c.type];
    // Range indexing is not a const operation. The declared slice type coerces a literal array reference.
    const value=c.type===string?c.value.replace(/\[\.\.\]$/,''):c.value;
    output.push((c.exported?'pub ':'')+'const C_'+name+': '+type+' = '+value+';');
  }
  const selected = new Set([...functions.values()].flatMap(f=>f.patterns));
  const usedRegexNames = new Set([...functions.values()].flatMap(f=>f.regexNames));
  const regexSamples = [];
  for (const literal of selected) {
    const p = patterns.get(literal);
    output.push('fn '+p.id+"() -> &'static crate::scalar_pattern::Pattern {\n"+
      '    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();\n'+
      '    COMPILED.get_or_init(|| '+rustPattern(p)+')\n}');
    regexSamples.push(...p.samples);
  }
  const whole=tree.statements.every(s=>
    ts.isFunctionDeclaration(s) && functions.has(s.name?.text) ||
    isConst(s) && normal(s) && s.declarationList.declarations.every(d=>constants.has(d.name.text) || functions.has(d.name.text) || usedRegexNames.has(d.name.text)) ||
    ts.isImportDeclaration(s) && s.importClause?.isTypeOnly ||
    (ts.isInterfaceDeclaration(s)||ts.isTypeAliasDeclaration(s)) && !isExport(s) ||
    ts.isExportDeclaration(s) && !s.moduleSpecifier && ts.isNamedExports(s.exportClause) && s.exportClause.elements.length===0);
  const exportedConstants=[...constants].filter(([,v])=>v.exported).map(([name,v])=>({name,type:v.type}));
  return {whole,constants:[...needed],regexConstants:[...usedRegexNames],regexSamples:[...new Set(regexSamples)],exportedConstants,functions:[...functions.values()].map(({code,...fn})=>fn),
    code:[...output,...[...functions.values()].map(f=>f.code),''].join('\n\n')};
}
