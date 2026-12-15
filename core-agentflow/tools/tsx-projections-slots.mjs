import ts from 'typescript';
import {lookupProofs} from './tsx-projections-lookups.mjs';
import {dirname,posix} from 'node:path';
import {pickedSlotProps} from './tsx-projections-slot-props.mjs';
import {slotCorePath} from './root-slots.mjs';

const fields=new Set(['renderSlot','renderSlotChain','renderFactorySlot']);
const scope='/dsh-projection-source/';
const selectorOwner='packages/client/store/src/client/contract.ts';
const jsxPath=p=>/\.tsx?$/.test(p);
const routeKey=(field,seat)=>JSON.stringify([field,seat]);

// Resolve original component prop contracts, including aliases, mapped types and
// declaration merging. Keep the declaration owner's identity for host functions.
export function slotCapabilities(pending,{sources,resolvePath,slotOutlets,staticComponents,packages,projectedSlotTypes,lookupTypes,partTrees}){
  const evidence=new Map();
  if(!partTrees&&(!slotOutlets||!sources.has(slotCorePath)))return evidence;
  slotOutlets??={};
  const roots=[...pending.keys()].map(p=>scope+p);
  if(!roots.length)return evidence;
  const opts={module:ts.ModuleKind.ESNext,target:ts.ScriptTarget.ES2022,strict:true,
    lib:['lib.es2022.d.ts','lib.dom.d.ts'],jsx:ts.JsxEmit.Preserve,types:[],skipLibCheck:true};
  const host=ts.createCompilerHost(opts),get=host.getSourceFile.bind(host);
  const lib=dirname(ts.getDefaultLibFilePath(opts)).replaceAll('\\','/')+'/';
  host.getSourceFile=(file,...args)=>{
    if(!file.startsWith(scope))return file.replaceAll('\\','/').startsWith(lib)?get(file,...args):undefined;
    const path=file.slice(scope.length);
    if(sources.has(path)&&jsxPath(path))return ts.createSourceFile(file,sources.get(path).toString(),opts.target,true);
  };
  host.resolveModuleNames=(names,from)=>names.map(name=>{
    if(!from.startsWith(scope))return;
    const path=resolvePath(from.slice(scope.length),name);
    if(path&&sources.has(path)&&jsxPath(path))return {resolvedFileName:scope+path,extension:path.endsWith('.tsx')?ts.Extension.Tsx:ts.Extension.Ts};
  });
  // A component often imports only its locale's constants. The factory's public
  // entry owns the matching LocaleNamespaceMap and SlotMap augmentations.
  const packageNames=new Map([...packages].map(([name,pkg])=>[pkg.root,{name,exports:pkg.exports}]));
  const entries=new Set(),packageEntry=new Map();
  for(const path of pending.keys()){
    let directory=posix.dirname(path);
    while(directory!=='.'&&directory!=='/'){
      const pkg=packageNames.get(directory);
      if(pkg){
        const entry=pkg.exports?.['./client']&&resolvePath(path,pkg.name+'/client');
        if(entry&&sources.has(entry)&&jsxPath(entry)){entries.add(entry);packageEntry.set(path,entry);}
        break;
      }
      directory=posix.dirname(directory);
    }
  }
  const program=ts.createProgram([...roots,...Array.from(entries,p=>scope+p)],opts,host),checker=program.getTypeChecker();
  const dependencies=new Map();
  function reachable(from,owner){
    const queue=[from,packageEntry.get(from)].filter(Boolean),seen=new Set();
    for(const path of queue){
      if(path===owner)return true;
      if(seen.has(path))continue;
      seen.add(path);
      if(!dependencies.has(path)){
        const tree=program.getSourceFile(scope+path);
        const found=new Set();
        if(tree)for(const st of tree.statements){
          if((ts.isImportDeclaration(st)||ts.isExportDeclaration(st))&&st.moduleSpecifier&&ts.isStringLiteralLike(st.moduleSpecifier)){
            const next=resolvePath(path,st.moduleSpecifier.text);
            if(next&&sources.has(next)&&jsxPath(next))found.add(next);
          }
        }
        dependencies.set(path,found);
      }
      queue.push(...dependencies.get(path));
    }
    return false;
  }
  function dispatch(sig,field){
    const n=sig?.declaration;
    if(!n||n.getSourceFile().fileName!==scope+slotCorePath)return false;
    const names=n.parameters.map(p=>p.name?.text).join(',');
    let owner=n;while(owner&&!ts.isTypeAliasDeclaration(owner))owner=owner.parent;
    if(!owner||!ts.isTypeReferenceNode(n.type??n)||n.type.typeName.text!=='ReactNode')return false;
    if(field==='renderSlot')return owner.name.text==='RenderSlotFn'&&names==='key,owner,opts';
    if(field==='renderSlotChain')return owner.name.text==='PropsRenderSlots'&&names==='key,owner,opts';
    return owner.name.text==='RenderFactorySlot'&&names==='name,props,options';
  }
  function sourceTranslator(signature){
    const n=signature?.declaration;
    return !!n&&ts.isFunctionTypeNode(n)&&ts.isTypeAliasDeclaration(n.parent)&&n.parent.name.text==='Translate'&&
      n.getSourceFile().fileName===scope+slotCorePath&&n.parameters.length===2&&n.parameters[0].name.text==='key'&&
      n.parameters[1].name.text==='params'&&!!n.parameters[1].questionToken&&n.type.kind===ts.SyntaxKind.StringKeyword;
  }
  function sourceSelector(sig){
    const type=sig?.declaration?.parent;
    return type&&ts.isTypeAliasDeclaration(type)&&type.name.text==='SnapshotSelectorHook'&&
      type.getSourceFile().fileName===scope+selectorOwner;
  }
  function standardField(param,field){
    if(!param.type)return false;
    const member=checker.getTypeFromTypeNode(param.type).getProperty(field);
    const decls=member?.declarations;
    return decls?.length&&decls.every(d=>{
      const iface=d.parent,block=iface.parent,owner=block?.parent;
      if(!ts.isInterfaceDeclaration(iface)||!['GlobalStandardProps','SessionStandardProps'].includes(iface.name.text))return false;
      const file=d.getSourceFile().fileName;
      if(file===scope+slotCorePath)return true;
      return ts.isModuleBlock(block)&&ts.isModuleDeclaration(owner)&&ts.isStringLiteralLike(owner.name)&&
        resolvePath(file.slice(scope.length),owner.name.text)===slotCorePath;
    });
  }
  function capture(path,fn,name){
    const param=fn.parameters[0];
    if(!param||fn.parameters.length!==1||!fn.body)return;
    const record=(key,target)=>{
      const module=evidence.get(path)??new Map(),seats=module.get(name)??new Map();
      if(seats.get(key)!==false)seats.set(key,target);
      module.set(name,seats);evidence.set(path,module);
    };
    const primitives=ts.TypeFlags.StringLike|ts.TypeFlags.NumberLike|ts.TypeFlags.BigIntLike|ts.TypeFlags.Null|
        ts.TypeFlags.Undefined|ts.TypeFlags.BooleanLike;
    const scalar=type=>(type.isUnion()?type.types:[type]).every(part=>(part.flags&primitives)!==0);
    if(ts.isObjectBindingPattern(param.name)){
      for(const b of param.name.elements){
        if(b.dotDotDotToken||!ts.isIdentifier(b.name)||b.propertyName&&!ts.isIdentifier(b.propertyName))continue;
        const type=checker.getTypeAtLocation(b.name);
        if(scalar(type))
          record('scalar:'+(b.propertyName??b.name).text,true);
      }
    }
    function visit(n){
      if(n!==fn.body&&ts.isFunctionLike(n)&&!(ts.isArrowFunction(n)&&ts.isCallExpression(n.parent)&&
        n.parent.arguments[0]===n&&ts.isPropertyAccessExpression(n.parent.expression)&&n.parent.expression.name.text==='map'))return;
      if(ts.isPropertyAccessExpression(n)&&!n.questionDotToken){
        const fieldPath=propPath(n,fn,x=>checker.getSymbolAtLocation(x));
        if(fieldPath){
          // Require every use of this path to have a primitive result from
          // declared data properties; a single narrowed use cannot certify it.
          let v=n;
          while(ts.isPropertyAccessExpression(v)){
            const ds=checker.getSymbolAtLocation(v.name)?.declarations;
            if(!ds?.length||!ds.every(d=>ts.isPropertySignature(d)||ts.isPropertyDeclaration(d)||ts.isPropertyAssignment(d)))break;
            v=v.expression;
          }
          record('data:'+JSON.stringify(fieldPath),ts.isIdentifier(v)&&scalar(checker.getTypeAtLocation(n)));
        }
      }
      if(ts.isCallExpression(n)&&!n.questionDotToken){
        const expr=n.expression;
        let field;
        if(ts.isPropertyAccessExpression(expr)&&!expr.questionDotToken&&ts.isIdentifier(expr.expression)&&
           ts.isIdentifier(param.name)&&checker.getSymbolAtLocation(expr.expression)===checker.getSymbolAtLocation(param.name))field=expr.name.text;
        if(ts.isIdentifier(expr)&&ts.isObjectBindingPattern(param.name)){
          const sym=checker.getSymbolAtLocation(expr);
          const binding=param.name.elements.find(e=>!e.initializer&&!e.dotDotDotToken&&ts.isIdentifier(e.name)&&checker.getSymbolAtLocation(e.name)===sym);
          if(binding)field=(binding.propertyName??binding.name).text;
        }
        if(field){
          const chosen=checker.getResolvedSignature(n);
          if(n.arguments.length>=1&&n.arguments.length<=2&&sourceTranslator(chosen)){
            const all=checker.getTypeAtLocation(expr).getCallSignatures();
            const keys=checker.getTypeOfSymbolAtLocation(chosen.parameters[0],n);
            const actual=checker.getTypeAtLocation(n.arguments[0]);
            record('translate:'+field,all.length>0&&all.every(sourceTranslator)&&
              !(actual.flags&(ts.TypeFlags.Any|ts.TypeFlags.Unknown))&&checker.isTypeAssignableTo(actual,keys));
          }else record('translate:'+field,false);
        }
        if(field&&/^use[A-Z]/.test(field)&&n.arguments.length===1&&ts.isArrowFunction(n.arguments[0])){
          const chosen=checker.getResolvedSignature(n),all=checker.getTypeAtLocation(expr).getCallSignatures();
          if(sourceSelector(chosen)&&all.length&&all.every(sourceSelector)&&standardField(param,field))record('selector:'+field,true);
        }
        if(fields.has(field)&&n.arguments.length>=2&&n.arguments.length<=3&&ts.isStringLiteralLike(n.arguments[0])){
          const target=field==='renderFactorySlot'?slotOutlets.factory:slotOutlets.ordinary;
          const chosen=checker.getResolvedSignature(n),signatures=checker.getTypeAtLocation(expr).getCallSignatures();
          if(target&&posix.normalize(target)===target&&target.startsWith('app/src/')&&target.endsWith('.svelte')&&staticComponents.get(target)&&
            dispatch(chosen,field)&&signatures.length&&signatures.every(sig=>dispatch(sig,field))&&
            checker.isTypeAssignableTo(checker.getTypeAtLocation(n.arguments[0]),checker.getTypeOfSymbolAtLocation(chosen.parameters[0],n))){
            record(routeKey(field,n.arguments[0].text),target);
          }
        }
      }
      ts.forEachChild(n,visit);
    }
    visit(fn.body);
    const seats=evidence.get(path)?.get(name);
    if(seats&&projectedSlotTypes?.size){
      const info=pickedSlotProps({fn,path,program,checker,scope,sources,resolvePath,projectedSlotTypes,seats,reachable});
      if(info)record('component:slot-props',info);
    }
  }
  for(const file of roots){
    const tree=program.getSourceFile(file);if(!tree||tree.parseDiagnostics.length)continue;
    if(lookupTypes)lookupTypes.set(file.slice(scope.length),lookupProofs(tree,checker));
    const path=file.slice(scope.length);
    if(partTrees)partTrees.set(path,{tree,checker,translator:sourceTranslator});
    for(const st of tree.statements){
      if(ts.isFunctionDeclaration(st)&&st.name)capture(path,st,st.name.text);
      if(ts.isVariableStatement(st))for(const d of st.declarationList.declarations){
        if(!ts.isIdentifier(d.name)||!d.initializer)continue;
        const value=d.initializer,fn=ts.isCallExpression(value)&&value.arguments.length===1?value.arguments[0]:value;
        if(ts.isArrowFunction(fn)||ts.isFunctionExpression(fn))capture(path,fn,d.name.text);
      }
    }
  }
  return evidence;
}

// The selector and outlet both have to be a direct original prop, including a
// renamed destructured binding. Local shadows and reassignments have no grant.
function propField(call,fn,symbol){
  const param=fn.parameters[0],expr=call.expression;
  if(!param)return;
  if(ts.isPropertyAccessExpression(expr)&&!expr.questionDotToken&&ts.isIdentifier(expr.expression)&&ts.isIdentifier(param.name)&&
    symbol(expr.expression)===symbol(param.name))return expr.name.text;
  if(ts.isIdentifier(expr)&&ts.isObjectBindingPattern(param.name)){
    const b=param.name.elements.find(e=>ts.isIdentifier(e.name)&&!e.initializer&&!e.dotDotDotToken&&symbol(e.name)===symbol(expr));
    return b&&(b.propertyName??b.name).text;
  }
}

function propPath(node,fn,symbol){
  const path=[];
  let root=node;
  while(ts.isPropertyAccessExpression(root)&&!root.questionDotToken){path.unshift(root.name.text);root=root.expression;}
  if(!ts.isIdentifier(root))return;
  const param=fn.parameters[0]?.name;
  if(param&&ts.isIdentifier(param)&&symbol(param)===symbol(root))return path;
  if(param&&ts.isObjectBindingPattern(param)){
    const b=param.elements.find(b=>ts.isIdentifier(b.name)&&!b.dotDotDotToken&&symbol(b.name)===symbol(root));
    if(b)return [(b.propertyName??b.name).text,...path];
  }
}

export function scalarDataField(node,fn,seats,symbol){
  if(!seats||!ts.isPropertyAccessExpression(node))return false;
  const path=propPath(node,fn,symbol);
  return !!path&&seats.get('data:'+JSON.stringify(path))===true;
}

// Follow the exact original locale contract through the erased lexical prop.
export function translationCall(call,fn,seats,symbol){
  if(!seats||!ts.isCallExpression(call)||call.questionDotToken||seats.get('translate:'+propField(call,fn,symbol))!==true)return false;
  return call.arguments.length>=1&&call.arguments.length<=2;
}

export function snapshotSelector(call,fn,seats,symbol){
  if(!seats||!ts.isCallExpression(call)||call.questionDotToken||call.arguments.length!==1||
    !seats.has('selector:'+propField(call,fn,symbol)))return;
  const select=call.arguments[0],p=select.parameters?.[0];
  if(!ts.isArrowFunction(select)||select.modifiers?.length||select.parameters.length!==1||!ts.isIdentifier(p.name)||
    p.initializer||p.dotDotDotToken||ts.isBlock(select.body))return;
  function pure(node){
    if(ts.isParenthesizedExpression(node))return pure(node.expression);
    if(ts.isIdentifier(node))return symbol(node)===symbol(p.name)||fn.parameters[0]?.name.elements?.some(e=>symbol(e.name)===symbol(node));
    if(ts.isStringLiteralLike(node)||ts.isNumericLiteral(node)||[ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.NullKeyword].includes(node.kind))return true;
    if(ts.isPropertyAccessExpression(node))return pure(node.expression);
    if(ts.isElementAccessExpression(node))return pure(node.expression)&&pure(node.argumentExpression);
    if(ts.isConditionalExpression(node))return pure(node.condition)&&pure(node.whenTrue)&&pure(node.whenFalse);
    return ts.isBinaryExpression(node)&&[ts.SyntaxKind.EqualsEqualsEqualsToken,ts.SyntaxKind.ExclamationEqualsEqualsToken].includes(node.operatorToken.kind)&&pure(node.left)&&pure(node.right);
  }
  return pure(select.body);
}

// Match the erased runtime call back to the same component parameter and seat.
// An unrelated method, local or optional callable can never gain this capability.
export function slotTarget(call,fn,seats,symbol){
  const param=fn.parameters[0];
  if(!seats||!param||!ts.isCallExpression(call)||call.questionDotToken||call.arguments.length<2||
      call.arguments.length>3||!ts.isStringLiteralLike(call.arguments[0]))return;
  const field=propField(call,fn,symbol);
  const target=seats.get(routeKey(field,call.arguments[0].text));
  if(!target)return;
  const options=call.arguments[2];
  function supported(p){
    if(!ts.isPropertyAssignment(p)&&!ts.isShorthandPropertyAssignment(p))return false;
    if(['entryKey','only','hookContext'].includes(p.name.text))return true;
    return field==='renderFactorySlot'&&p.name.text==='slots'&&ts.isObjectLiteralExpression(p.initializer??p)&&
      p.initializer.properties.every(s=>ts.isPropertyAssignment(s)&&ts.isIdentifier(s.name)&&ts.isIdentifier(s.initializer));
  }
  if(options&&(!ts.isObjectLiteralExpression(options)||!options.properties.every(supported)))return;
  return target;
}
