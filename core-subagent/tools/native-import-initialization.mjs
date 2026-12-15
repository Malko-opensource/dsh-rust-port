import ts from 'typescript';
import {untyped} from './electron-forwarding-shape.mjs';

const S=ts.SyntaxKind;
const mods=(n,k)=>n.modifiers?.some(m=>m.kind===k);
const decorated=n=>ts.canHaveDecorators(n)&&!!ts.getDecorators(n)?.length;

function classLiteral(n){
  if(decorated(n)||n.heritageClauses?.some(c=>c.token===S.ExtendsKeyword))return false;
  return n.members.every(m=>!decorated(m)&&!ts.isClassStaticBlockDeclaration(m)&&
    !ts.isComputedPropertyName(m.name??{})&&(!mods(m,S.StaticKeyword)||!m.initializer)&&
    !m.parameters?.some(decorated));
}

export function importInitialization({info,target,sources,eligible},candidateOwners){
  const certified=new Map(),checking=new Set(),shape=new Map();
  const provenData=new Set([...(candidateOwners.dataModules??[]),...(candidateOwners.dataClosureModules??[])].map(r=>r.path));
  const errors=new Map((candidateOwners.errorModules??[]).map(r=>[r.path,new Set(r.classes.map(c=>c.name))]));
  function identity(path,name,active=new Set()){
    if(!path||!sources.has(path))return false;
    const k=path+'\0'+name;
    if(active.has(k))return false;
    const i=info(path),exp=i.exports.get(name),next=new Set(active).add(k);
    if(exp){
      if(exp.local){
        const own=i.locals.get(exp.local);
        if(own?.dest&&own.name)return identity(own.dest,own.name,next);
        return own?.decl?path+'\0'+exp.local:false;
      }
      return exp.dest?identity(exp.dest,exp.name,next):false;
    }
    if(name==='default')return null;
    let found=null;
    for(const dest of i.stars){const key=identity(dest,name,next);if(key===false||key&&found&&found!==key)return false;if(key)found=key;}
    return found;
  }
  function inspect(path){
    if(shape.has(path))return shape.get(path);
    const {file}=info(path),seen=new Set(),imports=new Set();
    for(const s of file.statements){
      if(ts.isFunctionDeclaration(s)&&s.name&&s.body&&!decorated(s))seen.add(s.name.text);
      if(ts.isImportDeclaration(s)){
        const c=s.importClause,b=c?.namedBindings;if(c?.isTypeOnly)continue;
        if(c?.name)imports.add(c.name.text);if(b&&ts.isNamedImports(b))for(const e of b.elements)if(!e.isTypeOnly)imports.add(e.name.text);
      }
    }
    function pure(raw){
      if(!raw)return false;const n=untyped(raw);
      if(ts.isStringLiteralLike(n)||ts.isNumericLiteral(n)||[S.TrueKeyword,S.FalseKeyword,S.NullKeyword].includes(n.kind))return true;
      if(ts.isIdentifier(n))return seen.has(n.text)||imports.has(n.text);
      if(ts.isArrowFunction(n)||ts.isFunctionExpression(n))return !decorated(n)&&!n.parameters.some(decorated);
      if(ts.isClassExpression(n))return classLiteral(n);
      if(ts.isPrefixUnaryExpression(n))return [S.PlusToken,S.MinusToken].includes(n.operator)&&ts.isNumericLiteral(untyped(n.operand));
      if(ts.isArrayLiteralExpression(n))return n.elements.every(e=>ts.isOmittedExpression(e)||pure(e));
      if(ts.isObjectLiteralExpression(n))return n.properties.every(p=>
        (ts.isPropertyAssignment(p)&&!ts.isComputedPropertyName(p.name)&&p.name.text!=='__proto__'&&pure(p.initializer))||
        (ts.isShorthandPropertyAssignment(p)&&!p.objectAssignmentInitializer&&pure(p.name))||
        ((ts.isMethodDeclaration(p)||ts.isGetAccessorDeclaration(p)||ts.isSetAccessorDeclaration(p))&&!ts.isComputedPropertyName(p.name)&&!decorated(p)));
      return false;
    }
    let reason;
    for(const s of file.statements){
      if(ts.isImportDeclaration(s)||ts.isExportDeclaration(s)){
        if(s.attributes||s.importClause?.phaseModifier&&!s.importClause?.isTypeOnly){reason='unsupported-module-request';break;}
        continue;
      }
      if(ts.isTypeAliasDeclaration(s)||ts.isInterfaceDeclaration(s)||ts.isEmptyStatement(s)||ts.isModuleDeclaration(s)&&mods(s,S.DeclareKeyword))continue;
      if(ts.isFunctionDeclaration(s)&&!decorated(s)&&!s.parameters.some(decorated))continue;
      if(ts.isClassDeclaration(s)&&s.name&&(classLiteral(s)||errors.get(path)?.has(s.name.text))){seen.add(s.name.text);continue;}
      if(ts.isVariableStatement(s)&&(s.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const&&
        !s.modifiers?.some(m=>m.kind!==S.ExportKeyword)){
        let ok=true;
        for(const d of s.declarationList.declarations){
          if(!ts.isIdentifier(d.name)||!d.initializer||(!provenData.has(path)&&!pure(d.initializer))){ok=false;break;}
          seen.add(d.name.text);
        }
        if(ok)continue;
      }
      if(ts.isExportAssignment(s)&&!s.isExportEquals&&pure(s.expression))continue;
      if(ts.isExpressionStatement(s)&&ts.isStringLiteral(s.expression))continue;
      reason='eager-'+ts.SyntaxKind[s.kind];break;
    }
    const requests=[];
    if(!reason){
      const js=ts.transpileModule(file.text,{fileName:path,compilerOptions:{module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022,verbatimModuleSyntax:false}}).outputText;
      const out=ts.createSourceFile('emitted.js',js,99,true,ts.ScriptKind.JS);
      for(const s of out.statements)if((ts.isImportDeclaration(s)||ts.isExportDeclaration(s))&&s.moduleSpecifier){
        const spec=s.moduleSpecifier.text;
        let request=requests.find(r=>r.specifier===spec);
        if(!request){request={specifier:spec,target:target(path,spec)??null,names:[]};requests.push(request);}
        const add=name=>{if(!request.names.includes(name))request.names.push(name);};
        if(ts.isImportDeclaration(s)){
          const c=s.importClause,b=c?.namedBindings;if(c?.name)add('default');
          if(b&&ts.isNamedImports(b))for(const e of b.elements)add((e.propertyName??e.name).text);
        }else if(s.exportClause&&ts.isNamedExports(s.exportClause))for(const e of s.exportClause.elements)add((e.propertyName??e.name).text);
      }
    }
    const item={reason,requests};shape.set(path,item);return item;
  }
  function check(path){
    if(certified.has(path))return certified.get(path);
    if(!path||!sources.has(path)||!eligible.has(path))return {ready:false,reason:'unresolved-runtime-module',path:path??null};
    if(checking.has(path))return {ready:false,reason:'module-cycle',path};
    checking.add(path);
    const {reason,requests}=inspect(path);
    let result=reason?{ready:false,reason,path}:{ready:true,requests};
    for(const request of requests){
      const child=check(request.target);
      if(!child.ready){result={ready:false,reason:child.reason,path:child.path,via:request,requests};break;}
      const missing=request.names.find(n=>!identity(request.target,n));
      if(missing){result={ready:false,reason:'missing-or-ambiguous-import',path:request.target,name:missing,via:request,requests};break;}
    }
    checking.delete(path);certified.set(path,result);return result;
  }
  return check;
}
