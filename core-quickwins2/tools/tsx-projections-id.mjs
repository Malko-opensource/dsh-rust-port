import ts from 'typescript';

const ungroup=n=>ts.isParenthesizedExpression(n)?ungroup(n.expression):n;
const direct=n=>ts.isIdentifier(n);
function resultOf(fn){
  if(!ts.isBlock(fn.body))return fn.body;
  return fn.body.statements.length===1&&ts.isReturnStatement(fn.body.statements[0])?fn.body.statements[0].expression:undefined;
}

// An ID is opaque. Straight-line local hooks may add a constant prefix/suffix
// or remove punctuation from the opaque token. Its digits must survive.
export function projectIds(symbol,refs,plain){
  const wrappers=new Map();
  function shape(node){
    if(!node)return;
    const n=ungroup(node);
    if(ts.isCallExpression(n)&&!n.questionDotToken&&!n.arguments.length&&direct(n.expression)){
      const id=symbol(n.expression),imp=refs.get(id);
      if(imp?.name==='useId'&&imp.specifier==='react'&&!imp.annotated)return {before:'',after:'',clean:false};
      if(wrappers.has(id))return {...wrappers.get(id),wrapper:id};
    }
    if(ts.isCallExpression(n)&&!n.questionDotToken&&ts.isPropertyAccessExpression(n.expression)&&!n.expression.questionDotToken&&
      n.expression.name.text==='replace'&&n.arguments.length===2&&n.arguments[0].kind===ts.SyntaxKind.RegularExpressionLiteral&&
      n.arguments[0].text==='/[^\\w-]/g'&&ts.isStringLiteral(n.arguments[1])&&n.arguments[1].text===''){
      const base=shape(n.expression.expression);
      if(base&&!base.before&&!base.after)return {...base,clean:true};
    }
    if(ts.isTemplateExpression(n)&&n.templateSpans.length===1){
      const span=n.templateSpans[0],base=shape(span.expression);
      if(base)return {...base,before:n.head.text+base.before,after:base.after+span.literal.text};
    }
  }
  for(const c of plain){
    if(c.fn.parameters.length||c.fn.asteriskToken||c.fn.modifiers?.some(m=>m.kind===ts.SyntaxKind.AsyncKeyword)||
      c.s.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)||!/^use[A-Z]/.test(c.name))continue;
    const value=shape(resultOf(c.fn));
    if(value&&!value.wrapper)wrappers.set(c.id,value);
  }
  return {wrappers,shape};
}

// Every occurrence must be an HTML or SVG identifier declaration or a local
// ID reference. Opaque values may not flow into data, callbacks or visible text.
export function idAttributes(fn,id,symbol,factory){
  const names=new Set(),references=new Set(),patterns=[];
  function walk(n){
    if(ts.isIdentifier(n)&&symbol(n)===id&&n!==id.valueDeclaration.name){
      let expr=n,start='',end='';
      if(ts.isTemplateSpan(n.parent)&&n.parent.expression===n&&ts.isTemplateExpression(n.parent.parent)){
        expr=n.parent.parent;
        if(expr.templateSpans.length!==1)return false;
        start=expr.head.text;end=expr.templateSpans[0].literal.text;
      }
      const property=expr.parent,attrs=property.parent,tag=attrs.parent;
      if(!ts.isPropertyAssignment(property)||property.initializer!==expr||!ts.isObjectLiteralExpression(attrs)||
        !ts.isCallExpression(tag)||!ts.isIdentifier(tag.expression)||tag.expression.text!==factory||
        tag.arguments[1]!==attrs||!ts.isStringLiteral(tag.arguments[0]))return false;
      // The reference and its definition must be in the same rendered tree.
      // Nested components, callbacks and conditional branches can omit either.
      for(let parent=tag.parent;parent&&parent!==fn;parent=parent.parent){
        if(ts.isParenthesizedExpression(parent)||ts.isReturnStatement(parent)||ts.isBlock(parent))continue;
        if(ts.isCallExpression(parent)&&ts.isIdentifier(parent.expression)&&parent.expression.text===factory&&
          ts.isStringLiteral(parent.arguments[0]))continue;
        return false;
      }
      const key=property.name.text;
      if(key==='id'){
        const name=JSON.stringify([start,end]);
        if(names.has(name))return false;
        names.add(name);
      }
      else if(['fill','stroke','clipPath','mask','filter'].includes(key)&&start.startsWith('url(#')&&end.endsWith(')'))
        references.add(JSON.stringify([start.slice(5),end.slice(0,-1)]));
      else if(['aria-labelledby','aria-describedby','htmlFor'].includes(key))references.add(JSON.stringify([start,end]));
      else if(key==='href'&&start.startsWith('#'))references.add(JSON.stringify([start.slice(1),end]));
      else return false;
    }
    let ok=true;ts.forEachChild(n,child=>{if(ok&&!walk(child))ok=false;});return ok;
  }
  if(!walk(fn)||!names.size||[...references].some(r=>!names.has(r)))return;
  for(const name of names)patterns.push(JSON.parse(name));
  return patterns;
}
