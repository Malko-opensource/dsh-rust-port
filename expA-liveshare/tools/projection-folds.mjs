import ts from 'typescript';
import { rustString } from './contracts.mjs';
import { projections } from './projection-views.mjs';

const { SyntaxKind: K } = ts;
const local = name => 'v_' + name;
const fnName = (key,name) => 'fold_' + key + '_' + name;
const indent = text => text.split('\n').map(line=>'    '+line).join('\n');
const block = text => '{\n' + indent(text) + '\n}';
function unwrap(n) {
  while (ts.isParenthesizedExpression(n) || ts.isSatisfiesExpression(n)) n = n.expression;
  return n;
}
function field(n, key) {
  const entry = n.properties.find(p => ts.isPropertyAssignment(p) && p.name.text === key);
  if (!entry) throw Error('Missing projection member ' + key);
  return entry.initializer;
}
function lower(path, raw, defName) {
  const source = ts.createSourceFile(path, raw.toString(), ts.ScriptTarget.Latest, true);
  const helpers = new Map(), bindings = new Map(), emitted = new Map();
  for (const n of source.statements) {
    if (ts.isFunctionDeclaration(n) && n.name && n.body) helpers.set(n.name.text,n);
    if (ts.isVariableStatement(n) && n.declarationList.flags & ts.NodeFlags.Const) {
      for (const decl of n.declarationList.declarations) bindings.set(decl.name.getText(),decl.initializer);
    }
  }
  const def = unwrap(bindings.get(defName)), id = field(def,'key').text;
  if (!/^[a-zA-Z_][a-zA-Z0-9_]*$/.test(id)) throw Error('Invalid projection key');
  const fail = n => { throw Error('Unsupported projection fold at '+path+': '+n.getText()); };
  function emit(name, fn, inputs) {
    if (emitted.has(name)) return;
    emitted.set(name,null);
    const locals = new Set(), records = new Set(), args = [], preamble = [];
    function bind(n) {
      if (!ts.isIdentifier(n) || locals.has(n.text)) fail(n);
      locals.add(n.text);
      return local(n.text);
    }
    for (const [i,p] of fn.parameters.entries()) {
      if (p.dotDotDotToken || p.initializer || p.questionToken) fail(p);
      if (ts.isIdentifier(p.name)) {
        args.push(bind(p.name)+': &'+inputs[i]);
        if (inputs[i] === 'Input') records.add(p.name.text);
      } else if (ts.isObjectBindingPattern(p.name) && inputs[i]==='Js') {
        args.push('arg'+i+': &Js');
        for (const b of p.name.elements) {
          if (b.propertyName || b.initializer || b.dotDotDotToken) fail(b);
          preamble.push('let '+bind(b.name)+' = arg'+i+'.field('+rustString(b.name.text)+')?;');
        }
      } else fail(p);
    }
    // init() may deliberately ignore its header.
    for (let i=fn.parameters.length;i<inputs.length;i++) args.push('_unused'+i+': &'+inputs[i]);
    if (fn.parameters.length>inputs.length) fail(fn);
    function receiver(n) {
      n=unwrap(n);
      if (ts.isIdentifier(n) && locals.has(n.text) && !records.has(n.text)) return local(n.text);
      return expr(n);
    }
    function inputPath(n) {
      const path=[];
      while (ts.isPropertyAccessExpression(n) && !n.questionDotToken) {
        path.unshift(n.name.text);
        n=n.expression;
      }
      if (ts.isIdentifier(n) && records.has(n.text) && path.length > 1) return {root:local(n.text),path};
    }
    function condition(n) {
      n=unwrap(n);
      if (ts.isBinaryExpression(n)) {
        const op=n.operatorToken.kind;
        if (op===K.EqualsEqualsEqualsToken || op===K.ExclamationEqualsEqualsToken) {
          const negation = op===K.EqualsEqualsEqualsToken?'':'!';
          const lens = inputPath(n.left);
          if (lens && ts.isStringLiteral(n.right)) {
            return negation+lens.root+'.text_matches(&['+lens.path.map(rustString).join(', ')+'], '+rustString(n.right.text)+')?';
          }
          return negation+receiver(n.left)+'.same(&'+expr(n.right)+')';
        }
        if (op===K.AmpersandAmpersandToken || op===K.BarBarToken) {
          return '('+condition(n.left)+(op===K.AmpersandAmpersandToken?' && ':' || ')+condition(n.right)+')';
        }
      }
      return receiver(n)+'.truthy()';
    }
    function expr(n) {
      n=unwrap(n);
      if (ts.isIdentifier(n)) {
        if (n.text === 'undefined') return 'Js::missing()';
        if (locals.has(n.text) && !records.has(n.text)) return local(n.text)+'.clone()';
        fail(n);
      }
      if (n.kind===K.NullKeyword) return 'Js::null()';
      if (n.kind===K.TrueKeyword || n.kind===K.FalseKeyword) return 'Js::boolean('+String(n.kind===K.TrueKeyword)+')';
      if (ts.isStringLiteral(n)) return 'Js::text('+rustString(n.text)+')';
      if (ts.isPropertyAccessExpression(n)) {
        const key=rustString(n.name.text);
        if (ts.isIdentifier(n.expression) && records.has(n.expression.text)) {
          if (name.endsWith('_init') && !['agentPreset','cwd'].includes(n.name.text)) fail(n);
          return local(n.expression.text)+'.field('+key+')?';
        }
        return receiver(n.expression)+'.'+(n.questionDotToken?'optional':'field')+'('+key+')?';
      }
      if (ts.isConditionalExpression(n)) return 'if '+condition(n.condition)+' '+block(expr(n.whenTrue))+' else '+block(expr(n.whenFalse));
      if (ts.isBinaryExpression(n)) {
        const op=n.operatorToken.kind;
        if (op===K.EqualsEqualsEqualsToken || op===K.ExclamationEqualsEqualsToken) return 'Js::boolean('+condition(n)+')';
        if ([K.AmpersandAmpersandToken,K.BarBarToken,K.QuestionQuestionToken].includes(op)) {
          const check = op===K.AmpersandAmpersandToken?'left.truthy()':op===K.BarBarToken?'!left.truthy()':'left.nullish()';
          return block('let left = '+expr(n.left)+';\nif '+check+' '+block(expr(n.right))+' else { left }');
        }
        fail(n);
      }
      if (ts.isObjectLiteralExpression(n)) {
        const steps=[];
        for (const p of n.properties) {
          if (ts.isSpreadAssignment(p)) steps.push('spread(&mut object, '+expr(p.expression)+')?;');
          else if ((ts.isPropertyAssignment(p) || ts.isShorthandPropertyAssignment(p)) && ts.isIdentifier(p.name) && !p.objectAssignmentInitializer) {
            steps.push('insert(&mut object, '+rustString(p.name.text)+', '+expr(p.initializer ?? p.name)+');');
          } else fail(p);
        }
        return steps.length ? block(['let mut object = Object::default();',...steps,'Js::object(object)'].join('\n')) : 'Js::object(Object::default())';
      }
      if (ts.isCallExpression(n) && ts.isIdentifier(n.expression) && helpers.has(n.expression.text)) {
        const helper=helpers.get(n.expression.text);
        if (helper.parameters.length!==n.arguments.length || n.questionDotToken) fail(n);
        const target=fnName(id,n.expression.text);
        emit(target,helper,helper.parameters.map(()=>'Js'));
        return target+'('+n.arguments.map(a=>'&'+expr(a)).join(', ')+')?';
      }
      fail(n);
    }
    function statement(s) {
      if (ts.isReturnStatement(s) && s.expression) return 'return Ok('+expr(s.expression)+');';
      if (ts.isBlock(s)) return block(s.statements.map(statement).join('\n'));
      if (ts.isIfStatement(s)) {
        const branch = n => ts.isBlock(n) ? statement(n) : block(statement(n));
        return 'if '+condition(s.expression)+' '+branch(s.thenStatement)+(s.elseStatement?' else '+branch(s.elseStatement):'');
      }
      if (ts.isVariableStatement(s) && s.declarationList.flags & ts.NodeFlags.Const) {
        return s.declarationList.declarations.map(d=>{
          if (!d.initializer) fail(d);
          const value=expr(d.initializer);
          return 'let '+bind(d.name)+' = '+value+';';
        }).join('\n');
      }
      fail(s);
    }
    const body=ts.isBlock(fn.body)?fn.body.statements.map(statement).join('\n'):'Ok('+expr(fn.body)+')';
    emitted.set(name,'pub(in crate::projection_cache) fn '+name+'('+args.join(', ')+') -> Result<Js, String> '+block(preamble.concat(body).join('\n')));
  }
  for (const [action,inputs] of [['init',['Input']],['apply',['Js','Input']]]) {
    const n=field(def,action);
    const fn=ts.isArrowFunction(n)?n:ts.isIdentifier(n)?helpers.get(n.text):undefined;
    if (!fn) fail(n);
    emit(fnName(id,action),fn,inputs);
  }
  return [...emitted.values()].join('\n\n');
}
export function projectionFolds(sources) {
  return '// Generated from the pinned projection initializers, reducers and their local helpers.\n'+
    '#![allow(non_snake_case, unused_parens, unused_mut, unused_imports)]\n'+
    'use super::{insert, spread, Input, Js, Object};\n\n'+projections.map(([path, name])=>lower(path,sources.get(path),name)).join('\n\n')+'\n';
}

