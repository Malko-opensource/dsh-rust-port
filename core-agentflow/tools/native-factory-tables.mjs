import {createHash} from 'node:crypto';
import {posix} from 'node:path';
import ts from 'typescript';
import {binding,preloadChecker} from './electron-forwarding-shape.mjs';

const fail=Symbol('unproved registry initialization');
function check(x){if(!x)throw fail;return x;}
const id=n=>n&&ts.isIdentifier(n)?n.text:undefined;
const key=n=>n&&(ts.isIdentifier(n)||ts.isStringLiteral(n))?n.text:undefined;
const git=b=>createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');
function call(n,name,count) {
  check(n&&ts.isCallExpression(n)&&!n.questionDotToken&&n.arguments.length===count&&
    ts.isPropertyAccessExpression(n.expression)&&!n.expression.questionDotToken&&n.expression.name.text===name);
  return n.expression.expression;
}
function stringList(f,name) {
  check(f.statements.length===1);
  const s=f.statements[0];check(ts.isVariableStatement(s)&&s.declarationList.flags&ts.NodeFlags.Const&&s.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword));
  check(s.declarationList.declarations.length===1);
  const d=s.declarationList.declarations[0];check(id(d.name)===name&&ts.isArrayLiteralExpression(d.initializer));
  return d.initializer.elements.map(e=>{check(ts.isStringLiteral(e));return e.text;});
}

function tables(p,f,sources,owners) {
  const K=ts.SyntaxKind,imports=new Map(),vars=new Map(),conditions=[],functions=[];
  for(const s of f.statements) {
    if(ts.isImportDeclaration(s)){
      check(!s.attributes);const clause=s.importClause;if(clause?.isTypeOnly)continue;
      check(clause && !clause.name && clause.namedBindings && s.moduleSpecifier.text.startsWith('.'));
      const path=posix.join(posix.dirname(p),s.moduleSpecifier.text).replace(/\.js$/,'.ts'), b=clause.namedBindings;
      if(ts.isNamespaceImport(b))imports.set(b.name.text,{path,ns:true});
      else for(const i of b.elements.filter(i=>!i.isTypeOnly))imports.set(i.name.text,{path,key:(i.propertyName??i.name).text});
    }else if(ts.isVariableStatement(s)){
      check(s.declarationList.flags & ts.NodeFlags.Const && s.declarationList.declarations.length===1);
      const d=s.declarationList.declarations[0];check(id(d.name)&&!vars.has(d.name.text));
      vars.set(d.name.text,d.initializer);
    }else if(ts.isIfStatement(s))conditions.push(s);
    else if(ts.isFunctionDeclaration(s))functions.push(s);
    else throw fail;
  }
  check(!vars.has('Object')&&!imports.has('Object')&&functions.length===1&&conditions.length===1);
  const fn=functions[0];check(fn.name&&fn.parameters.length===0&&fn.modifiers?.length===1&&fn.modifiers[0].kind===K.ExportKeyword&&!fn.asteriskToken);
  const statements=fn.body?.statements;check(statements?.length===3);
  const [make,loop,ret]=statements;check(ts.isVariableStatement(make)&&make.declarationList.flags & ts.NodeFlags.Const&&make.declarationList.declarations.length===1);
  const result=make.declarationList.declarations[0],local=check(id(result.name)), init=result.initializer;
  check(ts.isObjectLiteralExpression(init)&&init.properties.length===1&&ts.isSpreadAssignment(init.properties[0]));
  const externalName=check(id(init.properties[0].expression));
  check(ts.isReturnStatement(ret)&&id(ret.expression)===local&&ts.isForOfStatement(loop)&&!loop.awaitModifier&&ts.isVariableDeclarationList(loop.initializer));
  const decl=loop.initializer;check(decl.flags&ts.NodeFlags.Const&&decl.declarations.length===1);
  const binding=decl.declarations[0].name;check(ts.isArrayBindingPattern(binding)&&binding.elements.length===2);
  const [name,callback]=binding.elements.map(b=>{check(ts.isBindingElement(b)&&!b.initializer&&!b.dotDotDotToken);return check(id(b.name));});
  check(new Set([name,callback,local,'Object']).size===4&&id(call(loop.expression,'entries',1))==='Object');
  const builtinName=check(id(loop.expression.arguments[0]));check(ts.isBlock(loop.statement)&&loop.statement.statements.length===2);
  const assigned=loop.statement.statements.map(s=>{
    check(ts.isExpressionStatement(s)&&ts.isBinaryExpression(s.expression)&&s.expression.operatorToken.kind===K.EqualsToken);
    const left=s.expression.left;check(ts.isElementAccessExpression(left)&&!left.questionDotToken&&id(left.expression)===local&&id(s.expression.right)===callback);
    return left.argumentExpression;
  });
  check(id(assigned[0])===name);
  const template=assigned[1];check(ts.isTemplateExpression(template)&&template.templateSpans.length===1&&id(template.templateSpans[0].expression)===name);
  const makeAlias=k=>template.head.text+k+template.templateSpans[0].literal.text;
  const maps=new Map();
  for(const [v,n] of vars){
    if(!ts.isObjectLiteralExpression(n))continue;
    const table=new Map();
    for(const m of n.properties){
      check(ts.isPropertyAssignment(m));const k=key(m.name),a=m.initializer;
      check(typeof k==='string'&&k!=='__proto__'&&k.isWellFormed()&&!table.has(k)&&ts.isArrowFunction(a)&&!a.modifiers&&a.parameters.length===0);
      const imp=check(imports.get(id(a.body)));check(imp.ns);table.set(k,imp.path);
    }
    maps.set(v,table);
  }
  const external=check(maps.get(externalName)),builtin=check(maps.get(builtinName));
  // Prove the original top-level agreement check over the complete external
  // table, including the entries whose implementations are still pending.
  const guard=conditions[0],compare=guard.expression;
  check(!guard.elseStatement&&ts.isBinaryExpression(compare)&&compare.operatorToken.kind===K.ExclamationEqualsEqualsToken);
  const declared=check(vars.get(id(compare.left))),wired=check(vars.get(id(compare.right)));
  check(vars.size===maps.size+2);
  function joined(n) {
    const sort=call(n,'join',1);check(ts.isStringLiteral(n.arguments[0])&&n.arguments[0].text===',');
    return call(sort,'sort',0);
  }
  const list=joined(declared),keys=joined(wired);
  check(ts.isArrayLiteralExpression(list)&&list.elements.length===1&&ts.isSpreadElement(list.elements[0]));
  check(id(call(keys,'keys',1))==='Object'&&id(keys.arguments[0])===externalName);
  const expected=check(imports.get(id(list.elements[0].expression)));check(!expected.ns);
  const input=check(sources.get(expected.path)), ef=ts.createSourceFile(expected.path,input.toString(),ts.ScriptTarget.Latest,true);
  const strings=stringList(ef,expected.key);
  check(strings.length===external.size&&new Set(strings).size===strings.length&&strings.every(s=>external.has(s)));
  // Matching sets make the original throw branch unreachable at this pin.
  const route=new Map(external);for(const [k,target] of builtin){route.set(k,target);route.set(makeAlias(k),target);}
  const entries=[...route].filter(([,target])=>owners.has(target)).map(([specifier,path])=>({specifier,path}));
  check(entries.length);
  return {path:p,gitBlob:git(sources.get(p)),method:fn.name.text,whole:false,phase:'after registry initialization',
    evidence:[{path:expected.path,gitBlob:git(input)}],entries};
}

export function factoryRegistrationTables(sources,parsed,owners) {
  const out=[];
  for(const [p,f]of parsed) {
    if(!f.statements.some(s=>ts.isFunctionDeclaration(s)&&s.body?.statements.some(ts.isForOfStatement)))continue;
    try{out.push(tables(p,f,sources,owners));}catch(e){if(e!==fail)throw e;}
  }
  for(const table of out) {
    table.uses=[];
    for(const [p,file] of parsed){
      const imports=new Map();
      for(const n of file.statements) {
        if(!ts.isImportDeclaration(n)||n.importClause?.isTypeOnly||!n.moduleSpecifier.text.startsWith('.'))continue;
        const target=posix.join(posix.dirname(p),n.moduleSpecifier.text).replace(/\.js$/,'.ts');
        for(const item of n.importClause?.namedBindings?.elements??[])if(!item.isTypeOnly)
          imports.set(item,{target,name:(item.propertyName??item.name).text});
      }
      if(![...imports.values()].some(i=>i.target===table.path && i.name===table.method))continue;
      const checker=preloadChecker(new Map([[p,file]]));
      function visit(n){
        if(ts.isCallExpression(n)&&!n.questionDotToken&&ts.isIdentifier(n.expression)&&n.arguments.length===0){
          const fn=imports.get(binding(n.expression,checker)),prop=n.parent,obj=prop?.parent,inv=obj?.parent;
          if(fn?.target===table.path&&fn.name===table.method&&ts.isPropertyAssignment(prop)&&ts.isObjectLiteralExpression(obj)&&
            ts.isCallExpression(inv)&&inv.arguments.includes(obj)&&ts.isIdentifier(inv.expression)){
            const receiver=imports.get(binding(inv.expression,checker));
            if(receiver && obj.properties.every(m=>m.name&&key(m.name)!==undefined) &&
              new Set(obj.properties.map(m=>key(m.name))).size===obj.properties.length){
              const conditions=[];for(let v=inv.parent;v;v=v.parent)if(ts.isIfStatement(v))conditions.push(v.expression.getText(file));
              table.uses.push({path:p,gitBlob:git(sources.get(p)),field:key(prop.name),callee:receiver.name,calleePath:receiver.target,
                range:[n.getStart(file),n.end],conditions});
            }
          }
        }
        ts.forEachChild(n,visit);
      }
      visit(file);
    }
    table.uses.sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:a.range[0]-b.range[0]);
  }
  return out.sort((a,b)=>a.path<b.path?-1:a.path>b.path?1:0);
}
