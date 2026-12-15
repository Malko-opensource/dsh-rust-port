import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import ts from 'typescript';
import {referenceBytes} from './reference-values.mjs';
import {root} from './convert.mjs';
import {programFor} from './remote-errors.mjs';
import {linkedOwners} from './linked-scalar-owners.mjs';
import {constructorText,constructorTextRust} from './native-import-text.mjs';
import {profileBody} from './native-profile-bodies.mjs';
import {preloadChecker,untyped} from './electron-forwarding-shape.mjs';

export function nativeImportSourcePaths(rows){
  const paths=new Set();
  for(const row of rows){
    paths.add(row.path);for(const p of row.typeInputs??[])paths.add(p);
    for(const v of [...row.exports,...row.imports,...row.types]){
      paths.add(v.origin);if(v.binding)paths.add(v.binding.path);
      for(const e of v.edges??[]){
        paths.add(e.source);paths.add(e.target);
        if(!e.specifier.startsWith('.')){
          const at=e.target.lastIndexOf('/src/');
          if(at<0)throw Error('Missing package source root: '+e.target);
          paths.add(e.target.slice(0,at)+'/package.json');
        }
      }
    }
  }
  return [...paths].sort();
}

function structure(path,raw){
  const f=ts.createSourceFile(path,raw.toString('utf8'),ts.ScriptTarget.Latest,true);
  assert.equal(f.parseDiagnostics.length,0,path);
  const defs=new Map(),types=new Set(),imports=new Map(),exports=new Map(),stars=new Set(),nodes=new Map();
  const pub=s=>s.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword);
  for(const s of f.statements){
    if(ts.isImportDeclaration(s)){
      const c=s.importClause,b=c?.namedBindings;
      if(!c||c.isTypeOnly)continue;
      if(c.name)imports.set(c.name.text,[s.moduleSpecifier.text,'default']);
      if(b&&ts.isNamedImports(b))for(const e of b.elements)if(!e.isTypeOnly)imports.set(e.name.text,[s.moduleSpecifier.text,(e.propertyName??e.name).text]);
    }else if(ts.isExportDeclaration(s)){
      if(s.isTypeOnly)continue;
      if(!s.exportClause){stars.add(s.moduleSpecifier.text);continue;}
      if(ts.isNamedExports(s.exportClause))for(const e of s.exportClause.elements)if(!e.isTypeOnly)
        exports.set(e.name.text,{spec:s.moduleSpecifier?.text,name:(e.propertyName??e.name).text});
    }else{
      if(ts.isClassDeclaration(s)||ts.isTypeAliasDeclaration(s)||ts.isInterfaceDeclaration(s))types.add(s.name?.text);
      const decls=ts.isVariableStatement(s)?s.declarationList.declarations:ts.isClassDeclaration(s)||ts.isFunctionDeclaration(s)?[s]:[];
      for(const d of decls)if(d.name&&ts.isIdentifier(d.name)){
        const name=d.name.text;defs.set(name,d);
        if(pub(s))exports.set(s.modifiers?.some(m=>m.kind===ts.SyntaxKind.DefaultKeyword)?'default':name,{name});
      }
    }
  }
  function walk(n){if(ts.isIdentifier(n))nodes.set(n.getStart(f),n);ts.forEachChild(n,walk);}
  walk(f);return {f,defs,types,imports,exports,stars,nodes};
}

export function verifyNativeImportBindings(rows,inputRows,buildRows,{
  read=referenceBytes,readTarget=p=>readFileSync(join(root,p),'utf8'),
  tracked=new Map(JSON.parse(readFileSync(join(root,'inventory/all-files.json'),'utf8')).files.map(r=>[r.path,r])),
}={}){
  const sources=new Map(inputRows.map(r=>[r.path,read(r)])),build=new Map(buildRows.map(r=>[r.path,read(r)]));
  for(const p of nativeImportSourcePaths(rows))assert.ok(sources.has(p),'missing import witness '+p);
  const packages=new Map();
  for(const [p,b]of sources)if(p.endsWith('/package.json')){
    const pkg=JSON.parse(b);packages.set(pkg.name,{root:p.slice(0,-13),exports:pkg.exports});
  }
  const cfg=build.get('tsconfig.base.json');
  const resolver=linkedOwners(sources,{}, {tracked,packages,buildInputs:build,paths:cfg?ts.parseConfigFileTextToJson('tsconfig.base.json',cfg.toString()).config.compilerOptions.paths:{}});
  const program=programFor(sources,packages,rows.map(r=>r.path)),checker=program.getTypeChecker();
  const trees=new Map();
  function tree(p){if(!trees.has(p))trees.set(p,structure(p,sources.get(p)));return trees.get(p);}
  const counts={modules:rows.length,publicValues:0,imports:0,types:0,sites:0,bodies:0,edges:0};
  for(const row of rows){
    const original=tree(row.path),target=readTarget(row.target);
    function verify(entry,imported){
      const edges=entry.edges,visiting=new Set(),proven=new Set();
      function edge(from,spec,name){
        const dest=resolver.target(from,spec);
        assert.ok(dest,'unresolved runtime entry '+from+' '+spec);
        const i=edges.findIndex(e=>e.source===from&&e.specifier===spec&&e.imported===name&&e.target===dest);
        assert.ok(i>=0,'missing source edge '+from+' '+spec+' '+name);
        proven.add(i);return dest;
      }
      function local(p,name,binding){
        const t=tree(p),data=t.imports.get(name);
        if(data){const [spec,orig]=data;return pub(edge(p,spec,orig),orig,binding);}
        const n=t.defs.get(name);assert.ok(n,'missing native-owner declaration '+p+' '+name);
        if(!binding){assert.deepEqual(entry.binding,{path:p,name});binding=true;}
        if(p===entry.origin&&name===entry.local)return;
        assert.ok(ts.isVariableDeclaration(n)&&n.initializer&&ts.isIdentifier(untyped(n.initializer)),'unsupported canonical-owner alias '+p+' '+name);
        return local(p,untyped(n.initializer).text,binding);
      }
      function pub(p,name,binding=false){
        const k=p+'\0'+name;
        assert.ok(!visiting.has(k),'unresolved alias cycle '+k);
        visiting.add(k);
        const t=tree(p),e=t.exports.get(name);
        if(e?.spec)pub(edge(p,e.spec,e.name),e.name,binding);
        else if(e)local(p,e.name,binding);
        else {
          const stars=edges.filter(e=>e.source===p&&e.imported===name&&t.stars.has(e.specifier));
          assert.ok(stars.length&&!t.exports.has(name)&&name!=='default','no original public binding '+p+' '+name);
          for(const s of stars)pub(edge(p,s.specifier,name),name,binding);
        }
        visiting.delete(k);
      }
      if(imported)local(row.path,entry.name,false);else pub(row.path,entry.name);
      assert.equal(proven.size,new Set(edges.map(e=>[e.source,e.specifier,e.imported,e.target].join('\0'))).size,'unused source edges '+row.path+' '+entry.name);
      counts.edges+=proven.size;
      if(entry.narrowed){
        const published=entry.binding.path===row.path&&entry.name===entry.local&&entry.origin===row.path&&!imported;
        assert.ok(target.includes(published?'pub fn narrowed_'+entry.name+'(':'pub use '+entry.narrowed+' as narrowed_'+entry.name+';'));
      }
      if(entry.call)assert.ok(target.includes('pub use '+entry.call+' as f_'+entry.name+';'),'missing typed constructor '+entry.name);
      if(entry.rust&&entry.registry!=='native-import-body')assert.ok(target.includes('pub use '+entry.rust+' as '+entry.symbol+';'),'missing Rust alias '+entry.symbol);
      else if(entry.getter)assert.ok(target.includes('pub fn '+entry.symbol+'('),'missing realm getter '+entry.symbol);
      else if(entry.registry==='native-import-body')assert.ok(target.includes('pub fn '+entry.symbol+'(')||row.bodies.some(b=>b.name===entry.name&&b.operation==='callback-error-template')&&target.includes('pub fn '+entry.symbol+'<T>(')||target.includes('pub use '+entry.rust+' as '+entry.symbol+';'),'missing forwarded Rust body '+entry.symbol);
    }
    for(const e of row.exports){verify(e,false);counts.publicValues++;}
    for(const e of row.imports){
      verify(e,true);counts.imports++;
      // A second compiler binding pass checks every recorded identifier position.
      const options={noLib:true,noResolve:true,target:ts.ScriptTarget.ESNext};
      let checker=original.checker;
      if(!checker){const host=ts.createCompilerHost(options);host.getSourceFile=p=>p===row.path?original.f:undefined;
        checker=ts.createProgram([row.path],options,host).getTypeChecker();original.checker=checker;}
      for(const use of e.uses){
        const n=original.nodes.get(use.at);assert.equal(n?.text,e.name,'missing import usage '+row.path+' '+use.at);
        const symbol=ts.isShorthandPropertyAssignment(n.parent)?checker.getShorthandAssignmentValueSymbol(n.parent):checker.getSymbolAtLocation(n);
        assert.ok(symbol?.declarations?.some(d=>ts.isImportSpecifier(d)||ts.isImportClause(d)),'shadowed import '+row.path+' '+use.at);
        counts.sites++;
      }
    }
    const typeTree=program.getSourceFile('/pinned-port/'+row.path);
    const typeNames=new Map(checker.getExportsOfModule(checker.getSymbolAtLocation(typeTree)).map(s=>[s.name,s]));
    for(const t of row.types){
      const symbol=typeNames.get(t.name);
      const actual=symbol&&(symbol.flags&ts.SymbolFlags.Alias?checker.getAliasedSymbol(symbol):symbol);
      assert.equal(actual?.declarations?.[0]?.getSourceFile().fileName,'/pinned-port/'+t.origin,'incorrect exported type '+row.path+' '+t.name);
      assert.equal(actual.name,t.local,'incorrect original type name '+row.path+' '+t.name);
      assert.ok(tree(t.origin).types.has(t.local),'missing type owner '+t.origin+' '+t.local);
      assert.ok(target.includes('pub use '+t.rust+' as '+t.symbol+';'),'missing Rust type alias '+t.symbol);counts.types++;}
    for(const b of row.bodies){
      const d=original.defs.get(b.name),fn=d&&ts.isVariableDeclaration(d)?untyped(d.initializer):d;
      assert.ok(fn?.body,'missing original function body '+b.name);
      if(['recursive-flat-map','reflect-type-predicate'].includes(b.operation)){
        const originalChecker=preloadChecker(new Map([[row.path,original.f]]));
        const emitted=profileBody({node:fn,exported:!!fn.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)},original.f,originalChecker,()=>b.targetType);
        assert.ok(emitted&&target.includes(emitted.rust),'profile body Rust replay '+row.path+' '+b.name);
        const {rust:_,...metadata}=emitted;assert.deepEqual(metadata,b);
      }
      if(b.operation==='recursive-flat-map'){
        const call=untyped(fn.body.statements[0]?.expression);
        assert.equal(call?.expression?.name?.text,'flatMap');assert.equal(call.expression.expression.text,fn.parameters[0].name.text);
        const arr=untyped(call.arguments[0].body),tree=untyped(arr.elements[1].expression);
        assert.equal(tree.condition.left.name.text,b.flag);assert.equal(tree.condition.right.arguments[0].name.text,b.children);
        assert.equal(tree.whenTrue.expression.text,b.name);assert.equal(untyped(tree.whenTrue.arguments[0]).name.text,b.children);
        assert.ok(target.includes('fn f_'+b.name+'(')&&target.includes('::flatten_rows(rows,'));assert.equal(b.full,false);counts.bodies++;continue;
      }
      if(b.operation==='reflect-type-predicate'){
        const stmt=typeTree.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name?.text===b.name);
        assert.ok(ts.isTypePredicateNode(stmt.type));const sym=checker.getSymbolAtLocation(stmt.type.type.typeName);
        const orig=sym.flags&ts.SymbolFlags.Alias?checker.getAliasedSymbol(sym):sym;
        assert.equal(orig.name,b.targetType.name);assert.equal(orig.declarations[0].getSourceFile().fileName,'/pinned-port/'+b.targetType.origin);
        const reads=[];function visit(node){if(ts.isCallExpression(node)&&ts.isPropertyAccessExpression(node.expression)&&
          node.expression.expression.text==='Reflect'&&node.expression.name.text==='get'){
          const key=node.arguments[1];reads.push(ts.isStringLiteralLike(key)?['Text',key.text]:['RegisteredSymbol',key.arguments[0].text]);
        }ts.forEachChild(node,visit);}visit(stmt.body);assert.deepEqual(reads,b.reads);
        assert.ok(target.includes('fn f_'+b.name+'(')&&target.includes('fn narrowed_'+b.name+'(')&&target.includes(b.targetType.rust));
        counts.bodies++;continue;
      }
      if(b.operation==='callback-error-template'){
        const attempt=fn.body.statements?.[0],ok=attempt?.tryBlock?.statements[0],failure=attempt?.catchClause?.block?.statements[0];
        assert.ok(ts.isTryStatement(attempt)&&ts.isReturnStatement(ok)&&ts.isThrowStatement(failure));
        assert.equal(ok.expression.expression.text,fn.parameters[0].name.text);
        const ctor=failure.expression,span=ctor.arguments[0].templateSpans[0];
        assert.ok(ts.isNewExpression(ctor));assert.equal(ctor.expression.text,b.callee);
        assert.equal(ctor.arguments[0].head.text,b.prefix);assert.equal(span.literal.text,b.suffix);assert.equal(untyped(span.expression).name.text,'message');
        assert.equal(ctor.arguments[1].text,b.code);assert.ok(target.includes(b.constructor+'(&message,'));
        assert.ok(target.includes('error.template_message()?'));counts.bodies++;continue;
      }
      let body=fn.body,throws=false;
      if(ts.isBlock(body)){
        assert.equal(body.statements.length,1);
        const statement=body.statements[0];throws=ts.isThrowStatement(statement);
        assert.ok(throws||ts.isReturnStatement(statement));
        body=statement.expression;
      }
      body=untyped(body);
      if(b.operation==='instanceof'){
        assert.ok(ts.isBinaryExpression(body)&&body.operatorToken.kind===ts.SyntaxKind.InstanceOfKeyword);
        assert.equal(body.right.getText(original.f),b.callee);
        assert.ok(target.includes('instance_of(&imports::C_'+b.callee+')'));
      }else{
        assert.ok(ts.isNewExpression(body));assert.equal(body.expression.getText(original.f),b.callee);
        assert.equal(throws,b.operation==='throw-constructor');
        assert.ok(target.includes('imports::f_'+b.callee+'('));
        const hasTextArgument=body.arguments?.some(raw=>{
          const n=untyped(raw);
          return ts.isTemplateExpression(n)||ts.isBinaryExpression(n)&&n.operatorToken.kind===ts.SyntaxKind.PlusToken;
        });
        if(b.textArguments||hasTextArgument){
          const originalChecker=preloadChecker(new Map([[row.path,original.f]]));
          const params=new Map(fn.parameters.filter(p=>ts.isIdentifier(p.name)&&p.type?.kind===ts.SyntaxKind.StringKeyword&&!p.questionToken&&!p.initializer)
            .map(p=>[originalChecker.getSymbolAtLocation(p.name),p.name.text]));
          const replay=body.arguments.flatMap((arg,index)=>{
            const parts=constructorText(arg,id=>params.get(originalChecker.getSymbolAtLocation(id)));
            return parts?[{index,parts}]:[];
          });
          assert.deepEqual(replay,b.textArguments,'constructor text witness '+b.name);
          const fragments=new Map(replay.map(({index,parts})=>[index,constructorTextRust(parts)]));
          const args=body.arguments.map((raw,index)=>{
            if(fragments.has(index))return fragments.get(index);
            const n=untyped(raw);
            if(ts.isIdentifier(n))return 'p_'+n.text;
            if(ts.isStringLiteralLike(n)){
              const units=Array.from({length:n.text.length},(_,i)=>n.text.charCodeAt(i));
              return '&crate::wire::WireText(vec!['+units.join(', ')+'])';
            }
            assert.ok(ts.isObjectLiteralExpression(n)&&n.properties.length===1);
            const cause=n.properties[0];assert.equal(cause.name.getText(original.f),'cause');
            const ref=ts.isShorthandPropertyAssignment(cause)?cause.name:cause.initializer;
            assert.ok(ts.isIdentifier(ref));return 'Some(p_'+ref.text+')';
          });
          const rust=target.split(' fn f_'+b.name+'(')[1]?.split('\n}')[0];
          const call='imports::f_'+b.callee+'('+args.join(', ');
          assert.ok(rust?.includes(call+')')||rust?.includes(call+', None)'),'constructor argument order '+b.name);
        }
      }
      assert.ok(target.includes('fn f_'+b.name+'('),'missing Rust body '+b.name);counts.bodies++;
    }
  }
  return counts;
}
