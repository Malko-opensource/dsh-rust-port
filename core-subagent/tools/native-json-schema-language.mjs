import ts from 'typescript';
import {rustString} from './contracts.mjs';
import {binding,preloadChecker,untyped} from './electron-forwarding-shape.mjs';

const reject=Symbol('unsupported schema');
const need=condition=>{if(!condition)throw reject;};
const prop=name=>/^[A-Za-z_$][\w$]*$/.test(name) && !(name in Object.prototype);
const number=n=>n && ts.isNumericLiteral(n) && /^\d{1,10}$/.test(n.text) && Number(n.text)<=0xffff_ffff;

export function schemaCompiler(file,{brandIdentity=false}={}) {
  const checker=preloadChecker(new Map([[file.fileName,file]]));
  const zod=new Set(),brands=new Set(),locals=new Map();
  for (const st of file.statements) {
    if (!ts.isImportDeclaration(st)||st.importClause?.isTypeOnly||st.attributes)continue;
    const imports=st.importClause?.namedBindings;
    if (!imports || !ts.isNamedImports(imports)) continue;
    for(const item of imports.elements) {
      if (item.isTypeOnly) continue;
      const exported=(item.propertyName??item.name).text;
      if (st.moduleSpecifier.text==='zod' && exported==='z') zod.add(item);
      if (brandIdentity && st.moduleSpecifier.text==='@deepseek-ai/dsh-brand' && exported==='brandString') brands.add(item);
    }
  }
  for(const st of file.statements)if(ts.isVariableStatement(st)&&st.declarationList.flags&ts.NodeFlags.Const) {
    for(const d of st.declarationList.declarations)if(ts.isIdentifier(d.name)&&d.initializer)locals.set(d,d.initializer);
  }
  const changed=new Set(), aliases=[];
  function inspect(n) {
    if (ts.isTypeNode(n)) return;
    if (ts.isIdentifier(n)) {
      const d=binding(n,checker);
      if (locals.has(d)||zod.has(d)) {
        let root=n;
        while (untyped(root.parent)===untyped(root) ||
            (ts.isPropertyAccessExpression(root.parent)||ts.isElementAccessExpression(root.parent))&&root.parent.expression===root)
          root=root.parent;
        const p=root.parent;
        if (ts.isDeleteExpression(p)||ts.isPostfixUnaryExpression(p)||ts.isPrefixUnaryExpression(p)&&
            [ts.SyntaxKind.PlusPlusToken,ts.SyntaxKind.MinusMinusToken].includes(p.operator)||
            ts.isBinaryExpression(p)&&p.left===root&&p.operatorToken.kind>=ts.SyntaxKind.FirstAssignment&&p.operatorToken.kind<=ts.SyntaxKind.LastAssignment)
          changed.add(d);
        if (ts.isCallExpression(p)&&p.arguments.includes(root) &&
            !(ts.isPropertyAccessExpression(p.expression)&&ts.isIdentifier(p.expression.expression)&&
              zod.has(binding(p.expression.expression,checker)))) changed.add(d);
        if (ts.isVariableDeclaration(p)&&p.initializer===root&&locals.has(d)) {
          if(untyped(root)===n&&locals.has(p))aliases.push([d,p]);
          else changed.add(d);
        }
        if (zod.has(d)&&ts.isVariableDeclaration(p)&&p.initializer===root)changed.add(d);
      }
    }
    ts.forEachChild(n,inspect);
  }
  inspect(file);
  // Any alias may expose or replace the underlying schema's methods.
  let more=true;
  while (more) {
    more=false;
    for (const [a,b] of aliases) {
      if(changed.has(a)===changed.has(b))continue;
      changed.add(a);changed.add(b);more=true;
    }
  }
  function read(expr,at) {
    const n=untyped(expr);
    if(ts.isIdentifier(n)){
      const d=binding(n,checker);need(locals.has(d)&&!changed.has(d)&&d.end<=at);return read(locals.get(d),d.getStart(file));
    }
    need(ts.isCallExpression(n)&&!n.questionDotToken&&ts.isPropertyAccessExpression(n.expression)&&!n.expression.questionDotToken);
    const base=untyped(n.expression.expression),op=n.expression.name.text,args=n.arguments;
    if(ts.isIdentifier(base)&&zod.has(binding(base,checker))){
      need(!changed.has(binding(base,checker)));
      const primitives={string:'Text(0)',number:'Number',boolean:'Bool',null:'Null'};
      if(!args.length&&Object.hasOwn(primitives,op))return 'Schema::'+primitives[op];
      if(op==='literal' && args.length===1){
        const value=untyped(args[0]);
        if(ts.isStringLiteral(value)&&value.text.isWellFormed())return 'Schema::LiteralText('+rustString(value.text)+')';
        if(value.kind===ts.SyntaxKind.TrueKeyword||value.kind===ts.SyntaxKind.FalseKeyword)return 'Schema::LiteralBool('+(value.kind===ts.SyntaxKind.TrueKeyword)+')';
      }
      if(op==='enum'&&args.length===1&&ts.isArrayLiteralExpression(untyped(args[0]))){
        const members=untyped(args[0]).elements;
        need(members.length&&members.every(x=>ts.isStringLiteral(x)&&x.text.isWellFormed()));
        return 'Schema::Enum(&['+members.map(x=>rustString(x.text)).join(', ')+'])';
      }
      if(op==='array'&&args.length===1)return 'Schema::Array(&'+read(args[0],at)+')';
      if(op==='union'&&args.length===1&&ts.isArrayLiteralExpression(untyped(args[0]))){
        const items=untyped(args[0]).elements;need(items.length>=2);
        return 'Schema::Union(&['+items.map(x=>read(x,at)).join(', ')+'])';
      }
      if(['object','strictObject'].includes(op)&&args.length===1&&ts.isObjectLiteralExpression(untyped(args[0]))){
        const keys=new Set();
        const fields=untyped(args[0]).properties.map(p=>{
          need(ts.isPropertyAssignment(p)&&(ts.isIdentifier(p.name)||ts.isStringLiteral(p.name))&&prop(p.name.text)&&!keys.has(p.name.text));keys.add(p.name.text);
          const val=untyped(p.initializer);
          // JSON objects may omit a property, but cannot store JS undefined.
          const optional=ts.isCallExpression(val)&&ts.isPropertyAccessExpression(val.expression)&&!val.questionDotToken&&
            !val.expression.questionDotToken&&!val.arguments.length&&['optional','exactOptional'].includes(val.expression.name.text);
          return '('+[rustString(p.name.text),read(optional?val.expression.expression:val,at),String(optional)].join(', ')+')';
        });
        return 'Schema::'+(op==='object'?'Object':'StrictObject')+'(&['+fields.join(', ')+'])';
      }
      throw reject;
    }
    const parent=read(base,at);
    if(op==='transform'&&args.length===1&&ts.isExpressionWithTypeArguments(args[0])&&ts.isIdentifier(args[0].expression)&&brands.has(binding(args[0].expression,checker)))return parent;
    if(op==='nullable'&&!args.length)return 'Schema::Nullable(&'+parent+')';
    if(op==='array'&&!args.length)return 'Schema::Array(&'+parent+')';
    if(op==='min'&&args.length===1&&number(args[0])&&parent==='Schema::Text(0)')return 'Schema::Text('+Number(args[0].text)+')';
    if(op==='strict'&&!args.length&&parent.startsWith('Schema::Object('))return parent.replace('Schema::Object(','Schema::StrictObject(');
    if(op==='int'&&!args.length&&parent==='Schema::Number')return 'Schema::SafeInteger';
    if(op==='nonnegative'&&!args.length&&parent==='Schema::SafeInteger')return 'Schema::NonnegativeInteger';
    throw reject;
  }
  function compile(expr) {
    try{return read(expr,expr.getStart(file));}catch(e){if(e!==reject)throw e;}
  }
  return {compile,checker,locals,changed};
}
