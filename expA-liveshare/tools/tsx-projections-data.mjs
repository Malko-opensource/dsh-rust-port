import ts from 'typescript';

const unwrap=n=>ts.isParenthesizedExpression(n)?unwrap(n.expression):n;
const scalar=n=>ts.isNumericLiteral(n)||ts.isStringLiteralLike(n)||[ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.NullKeyword].includes(n.kind);
const fields=o=>ts.isObjectLiteralExpression(o)&&o.properties.every(f=>ts.isPropertyAssignment(f)&&
  (ts.isIdentifier(f.name)||ts.isStringLiteral(f.name))&&f.name.text!=='__proto__')?o.properties:undefined;
const numeric=ts.factory.createNumericLiteral(0);
function data(n){
  return scalar(n)||ts.isArrayLiteralExpression(n)&&n.elements.every(data)||fields(n)?.every(f=>data(f.initializer));
}
const aggregate=n=>(ts.isArrayLiteralExpression(n)||ts.isObjectLiteralExpression(n))&&data(n);
const exported=s=>s.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword||m.kind===ts.SyntaxKind.DefaultKeyword);

// Track the actual literal values reaching private, non-escaping JSX components
// and native Array.map callbacks. A readonly annotation alone cannot certify
// dense arrays, unique keys, ordinary data fields or how a caller mutates them.
export function literalDataFlow(tree,factory,symbol,candidates,constants){
  // ExportSpecifier has its own alias symbol in the emitted program. A local
  // export name still exposes the original object/component to another module.
  const publicLocals=new Set(tree.statements.filter(s=>ts.isExportDeclaration(s)&&!s.moduleSpecifier&&
    s.exportClause&&ts.isNamedExports(s.exportClause)).flatMap(s=>s.exportClause.elements.map(e=>(e.propertyName??e.name).text)));
  for(const [id,d] of constants)if(publicLocals.has(d.name.text))constants.delete(id);
  const uses=new Map(),inputs=new Map(),lists=new Map(),callers=new Map();
  function scan(n){
    if(ts.isIdentifier(n)){
      const id=symbol(n);
      if(id){if(!uses.has(id))uses.set(id,[]);uses.get(id).push(n);}
    }
    if(ts.isCallExpression(n)&&ts.isPropertyAccessExpression(n.expression)&&!n.expression.questionDotToken&&n.expression.name.text==='map'&&
        !n.questionDotToken&&n.arguments.length===1&&ts.isArrowFunction(n.arguments[0])){
      const cb=n.arguments[0];
      if(cb.parameters.length<1||cb.parameters.length>2||cb.parameters.some(p=>
          !ts.isIdentifier(p.name)||p.dotDotDotToken||p.initializer)){
        ts.forEachChild(n,scan);return;
      }
      cb.parameters.forEach((p,i)=>{if(ts.isIdentifier(p.name)&&i<2)lists.set(symbol(p.name),{list:n.expression.expression,index:i});});
    }
    ts.forEachChild(n,scan);
  }
  scan(tree);
  const jsx=n=>ts.isCallExpression(n)&&ts.isIdentifier(n.expression)&&n.expression.text===factory;
  for(const c of candidates){
    if(exported(c.s)||publicLocals.has(c.name)||c.fn.parameters.length!==1||!ts.isObjectBindingPattern(c.fn.parameters[0].name))continue;
    const refs=(uses.get(c.id)??[]).filter(n=>n!==c.d.name);
    if(!refs.length||refs.some(n=>!jsx(n.parent)||n.parent.arguments[0]!==n))continue;
    const params=new Map();
    for(const b of c.fn.parameters[0].name.elements){
      if(b.dotDotDotToken||!ts.isIdentifier(b.name)||b.propertyName&&!ts.isIdentifier(b.propertyName))continue;
      const name=(b.propertyName??b.name).text,id=symbol(b.name);
      inputs.set(id,{name,sites:refs.map(n=>n.parent),default:b.initializer});params.set(name,id);
    }
    callers.set(c.id,params);
  }
  function known(node,active=new Set()){
    const n=unwrap(node);
    if(data(n))return [n];
    if(ts.isConditionalExpression(n)){
      const a=known(n.whenTrue,active),b=known(n.whenFalse,active);return a&&b&&[...a,...b];
    }
    if(ts.isPropertyAccessExpression(n)&&!n.questionDotToken){
      const values=known(n.expression,active);
      if(!values)return;
      const result=[];
      for(const v of values){
        if(ts.isArrayLiteralExpression(v)&&n.name.text==='length')result.push(numeric);
        else{
          const p=fields(v)?.findLast(x=>x.name.text===n.name.text);if(!p)return;
          result.push(p.initializer);
        }
      }
      return result;
    }
    if(!ts.isIdentifier(n))return;
    const id=symbol(n);if(!id||active.has(id))return;
    const next=new Set(active).add(id);
    if(constants.has(id))return [constants.get(id).initializer];
    if(lists.has(id)){
      const row=lists.get(id),values=known(row.list,next);
      if(!values?.every(ts.isArrayLiteralExpression))return;
      return row.index?[numeric]:values.flatMap(v=>Array.from(v.elements));
    }
    const input=inputs.get(id);if(!input)return;
    const result=[];
    for(const call of input.sites){
      const props=call.arguments[1];
      if(!ts.isObjectLiteralExpression(props)&&props.kind!==ts.SyntaxKind.NullKeyword)return;
      if(props.properties?.some(f=>!ts.isPropertyAssignment(f)||ts.isComputedPropertyName(f.name)))return;
      const value=props.properties?.findLast(f=>f.name.text===input.name)?.initializer??input.default;
      if(!value)return;
      const shapes=known(value,next);if(!shapes)return;
      result.push(...shapes);
    }
    return result;
  }
  function write(n){
    for(let value=n;value.parent;value=value.parent){
      const p=value.parent;
      if(ts.isParenthesizedExpression(p)||ts.isArrayLiteralExpression(p)||ts.isSpreadElement(p)||
          ts.isObjectLiteralExpression(p)||ts.isSpreadAssignment(p)||
          ts.isPropertyAssignment(p)&&p.initializer===value)continue;
      return ts.isBinaryExpression(p)&&p.left===value&&p.operatorToken.kind>=ts.SyntaxKind.FirstAssignment&&p.operatorToken.kind<=ts.SyntaxKind.LastAssignment||
        (ts.isForOfStatement(p)||ts.isForInStatement(p))&&p.initializer===value||
        ts.isDeleteExpression(p)||ts.isPostfixUnaryExpression(p)||
        ts.isPrefixUnaryExpression(p)&&[ts.SyntaxKind.PlusPlusToken,ts.SyntaxKind.MinusMinusToken].includes(p.operator);
    }
    return false;
  }
  function readOnly(id,active=new Set()){
    if(active.has(id))return false;
    const next=new Set(active).add(id);
    function read(n){
      if(write(n))return false;
      if(known(n)?.every(scalar))return true;
      const p=n.parent;
      if(ts.isPropertyAccessExpression(p)&&p.expression===n){
        const call=p.parent;
        if(p.name.text==='map'&&ts.isCallExpression(call)&&call.expression===p){
          const cb=call.arguments[0],param=cb?.parameters?.[0];
          if(!param||!ts.isIdentifier(param.name)||!lists.has(symbol(param.name))||cb!==call.arguments[0])return false;
          return readOnly(symbol(param.name),next);
        }
        if(known(p)?.every(scalar))return !write(p);
        return !!known(p)&&read(p);
      }
      if(ts.isPropertyAssignment(p)&&p.initializer===n){
        const props=p.parent,call=props.parent;
        if(jsx(call)&&call.arguments[1]===props){
          const dest=callers.get(symbol(call.arguments[0]))?.get(p.name.text);
          return !!dest&&readOnly(dest,next);
        }
      }
      return !!known(n)?.every(scalar);
    }
    return (uses.get(id)??[]).every(n=>id.declarations?.some(d=>d.name===n)||read(n));
  }
  const privateInputs=new Map(inputs);
  // A Svelte style directive may serialize via cssText on first attachment.
  // Only admit a closed set of valid length tokens, so a string can neither
  // introduce another declaration nor change CSS error recovery.
  const cssLength=/^(?:0|(?:[0-9]+(?:\.[0-9]+)?)(?:px|%|em|rem|vw|vh))$/;
  function safeLength(n,active=new Set()){
    n=unwrap(n);
    if(ts.isStringLiteralLike(n))return cssLength.test(n.text);
    if(ts.isIdentifier(n)){
      const id=symbol(n),input=privateInputs.get(id);
      if(!input||active.has(id)||(uses.get(id)??[]).some(node=>write(node)))return false;
      const next=new Set(active).add(id);
      return input.sites.every(call=>{
        const props=call.arguments[1];
        if(props.kind!==ts.SyntaxKind.NullKeyword&&(!ts.isObjectLiteralExpression(props)||
          props.properties.some(f=>!ts.isPropertyAssignment(f)||ts.isComputedPropertyName(f.name))))return false;
        const value=props.properties?.findLast(f=>f.name.text===input.name)?.initializer??input.default;
        return !value||safeLength(value,next);
      });
    }
    const template=ts.isTemplateExpression(n)&&n.head.text===''&&n.templateSpans.length===1&&n.templateSpans[0];
    const concat=ts.isBinaryExpression(n)&&n.operatorToken.kind===ts.SyntaxKind.PlusToken&&ts.isStringLiteralLike(n.right);
    if(!template&&!concat)return false;
    const expression=template?template.expression:n.left,suffix=template?template.literal.text:n.right.text;
    // Only literal numbers or direct reads of proven private numeric inputs
    // occur before the unit. Calls, getters and coercible objects stay pending.
    if(!ts.isIdentifier(expression)&&!ts.isNumericLiteral(expression))return false;
    const numericValues=known(expression);
    return !!numericValues?.every(v=>ts.isNumericLiteral(v)&&cssLength.test(String(Number(v.text))+suffix));
  }
  for(const id of [...constants.keys()])if(!readOnly(id))constants.delete(id);
  for(const id of [...inputs.keys()])if(!readOnly(id))inputs.delete(id);
  return {
    safeLength,
    scalar:n=>!!known(n)?.every(scalar),
    strings:n=>!!known(n)?.every(ts.isStringLiteralLike),
    lists:n=>{const v=known(n);return v?.every(ts.isArrayLiteralExpression)?v:undefined;},
  };
}

export function privateLiteralData(s,d){return !exported(s)&&d.initializer&&aggregate(d.initializer);}
