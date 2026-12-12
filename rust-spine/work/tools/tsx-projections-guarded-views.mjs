import ts from 'typescript';
import {popupMarkup} from './popup-markup.mjs';
import {raw, unwrap} from './popup-hooks.mjs';

const K=ts.SyntaxKind;
const dom=new Set(['div','span','p','dl','dt','dd','section','h3','h4']);
const binary=new Set([K.EqualsEqualsEqualsToken,K.ExclamationEqualsEqualsToken,K.MinusToken,K.PlusToken,K.QuestionQuestionToken,K.AmpersandAmpersandToken]);
function requireView(ok,detail) { if(!ok) throw Error('Unsupported data view '+detail); }
function props(fn) {
  const [p]=fn.parameters;
  requireView(fn.parameters.length===1 && !p.initializer && ts.isObjectBindingPattern(p.name) &&
    p.name.elements.every(e=>ts.isIdentifier(e.name)&&!e.propertyName&&!e.initializer&&!e.dotDotDotToken),'props');
  return p.name.elements.map(e=>e.name.text);
}

function condition(expr,scope) {
  const n=unwrap(expr);
  return ts.isBinaryExpression(n) && (n.operatorToken.kind===K.AmpersandAmpersandToken
    ? condition(n.left,scope)&&condition(n.right,scope)
    : [K.EqualsEqualsEqualsToken,K.ExclamationEqualsEqualsToken].includes(n.operatorToken.kind)&&
      value(n.left,scope)&&value(n.right,scope));
}

// This boundary takes ordinary projected records containing primitive fields,
// a checked local calculation and the owning locale translator. Unknown fields,
// getters on arbitrary objects, user callbacks, hooks and DOM effects stay out.
function value(expr,scope) {
  const n=unwrap(expr);
  if(ts.isStringLiteralLike(n)||ts.isNumericLiteral(n)||[K.TrueKeyword,K.FalseKeyword,K.NullKeyword].includes(n.kind))return true;
  if(ts.isIdentifier(n))return n.text==='undefined'||scope.locals.has(n.text)||scope.records.has(n.text);
  if(ts.isPropertyAccessExpression(n)&&ts.isIdentifier(n.expression))
    return scope.records.get(n.expression.text)?.includes(n.name.text)===true;
  if(ts.isBinaryExpression(n)&&binary.has(n.operatorToken.kind))return value(n.left,scope)&&value(n.right,scope);
  if(ts.isConditionalExpression(n))return condition(n.condition,scope)&&value(n.whenTrue,scope)&&value(n.whenFalse,scope);
  if(!ts.isCallExpression(n)||n.questionDotToken||!ts.isIdentifier(n.expression))return false;
  if(scope.calculations.has(n.expression.text))return n.arguments.length===1&&ts.isIdentifier(n.arguments[0])&&scope.records.has(n.arguments[0].text);
  if(n.expression.text!==scope.translate || n.arguments.length<1 || n.arguments.length>2 || !ts.isStringLiteralLike(n.arguments[0]))return false;
  const fields=n.arguments[1];
  return !fields||ts.isObjectLiteralExpression(fields)&&fields.properties.every(p=>ts.isPropertyAssignment(p)&&
    ts.isIdentifier(p.name)&&p.name.text!=='__proto__'&&value(p.initializer,scope));
}

function returnValue(statement) {
  requireView(statement,'missing return');
  const list=ts.isBlock(statement)?statement.statements:[statement];
  requireView(list.length===1&&ts.isReturnStatement(list[0])&&list[0].expression,'return branch');
  return list[0].expression;
}

export function dataCalculation(fn,fields) {
  const [param]=fn.parameters;
  requireView(fn.parameters.length===1&&ts.isIdentifier(param.name)&&!param.initializer&&!param.dotDotDotToken,'calculation argument');
  const scope={records:new Map([[param.name.text,fields]]),locals:new Set(),calculations:new Set()};
  const statements=[...fn.body.statements],last=statements.pop();
  requireView(last&&statements.every(s=>ts.isIfStatement(s)&&!s.elseStatement&&condition(s.expression,scope)&&
    value(returnValue(s.thenStatement),scope))&&value(returnValue(last),scope),'calculation body');
  return raw(fn);
}

// A guarded tail keeps its derived locals inside the else branch. This is
// essential for reads of fields that exist only after the early return.
// In this subset different native branch roots have distinct DOM lifetimes.
export function dataView(fn,{records,translate,calculations=[],children=new Map(),css,imports={}}) {
  const scope={records,translate,calculations:new Set(calculations.map(f=>f.name.text)),locals:new Set()};
  const parameters=props(fn);
  requireView(parameters.length===records.size+1&&parameters.includes(translate)&&[...records.keys()].every(p=>parameters.includes(p)),'data boundary');
  const used=new Set(),markup=popupMarkup(fn.name.text,{}, {nativeTags:dom});
  function element(expr) {
    const n=unwrap(expr);
    if(ts.isJsxText(n)){requireView(!n.text.trim(),'text');return;}
    if(ts.isJsxExpression(n)){
      const e=n.expression&&unwrap(n.expression);
      if(!e)return;
      if(ts.isBinaryExpression(e)&&e.operatorToken.kind===K.AmpersandAmpersandToken &&
         (ts.isJsxElement(unwrap(e.right))||ts.isJsxSelfClosingElement(unwrap(e.right)))){
        requireView(condition(e.left,scope),'JSX condition');element(e.right);return;
      }
      requireView(ts.isStringLiteralLike(e)||ts.isNumericLiteral(e)||ts.isCallExpression(e)&&
        ts.isIdentifier(e.expression)&&e.expression.text===translate&&value(e,scope),'text expression');return;
    }
    requireView(ts.isJsxElement(n)||ts.isJsxSelfClosingElement(n),'element');
    const tag=n.openingElement??n, name=raw(tag.tagName), child=children.get(name);
    requireView(dom.has(name)||child,'element '+name);
    const bound=new Set();
    for(const a of tag.attributes.properties){
      requireView(ts.isJsxAttribute(a)&&ts.isIdentifier(a.name)&&a.initializer&&ts.isJsxExpression(a.initializer)&&a.initializer.expression,'attribute');
      const key=a.name.text,v=a.initializer.expression;
      requireView(!bound.has(key),'duplicate attribute');bound.add(key);
      if(child)requireView(child.includes(key)&&ts.isIdentifier(v)&&
        (key===translate?v.text===translate:scope.records.has(v.text)),'child argument');
      else requireView(key==='className'&&ts.isPropertyAccessExpression(v)&&ts.isIdentifier(v.expression)&&v.expression.text===css.name,'DOM attribute');
    }
    if(child){
      requireView(ts.isJsxSelfClosingElement(n)&&bound.size===child.length,'child props');
      used.add(name);
    }
    n.children?.forEach(element);
    return name;
  }
  const body=[...fn.body.statements],last=returnValue(body.pop()),first=body[0];
  let guard,guardView;
  if(first&&ts.isIfStatement(first)){
    requireView(!first.elseStatement&&condition(first.expression,scope),'early guard');
    guard=raw(first.expression);guardView=returnValue(first.thenStatement);
    const arm=element(guardView);
    const end=unwrap(last);
    requireView((ts.isJsxElement(end)||ts.isJsxSelfClosingElement(end))&&dom.has(arm)&&arm!==raw((end.openingElement??end).tagName),'early root identity');
    body.shift();
  }
  const locals=[];
  for(const s of body){
    requireView(ts.isVariableStatement(s)&&(s.declarationList.flags&ts.NodeFlags.Const)&&s.declarationList.declarations.length===1,'render statement');
    const d=s.declarationList.declarations[0];
    requireView(ts.isIdentifier(d.name)&&!parameters.includes(d.name.text)&&!scope.locals.has(d.name.text)&&
      !scope.calculations.has(d.name.text)&&d.initializer&&value(d.initializer,scope),'local');
    locals.push([d.name.text,raw(d.initializer)]);scope.locals.add(d.name.text);
  }
  element(last);
  requireView(guard!==undefined||locals.length===0,'unguarded locals');
  const lines=['<script>','import '+css.name+' from '+JSON.stringify(css.path)+';'];
  for(const name of used){
    requireView(Object.hasOwn(imports,name),'missing child');lines.push('import '+name+' from '+JSON.stringify(imports[name])+';');
  }
  for(const fn of calculations)lines.push(dataCalculation(fn,records.values().next().value));
  lines.push('let { '+parameters.join(', ')+' } = $props();','</script>');
  if(guard)lines.push('{#if '+guard+'}',markup.render(guardView),'{:else}',...locals.map(([id,init])=>'{@const '+id+' = '+init+'}'));
  lines.push(markup.render(last));
  if(guard)lines.push('{/if}');
  return lines.join('\n')+'\n';
}
