import ts from 'typescript';
import {tryPredicateBody} from './native-predicates.mjs';

export function isPredicateCallback(node) {
  if (!(ts.isArrowFunction(node) || ts.isFunctionExpression(node)) ||
      node.parameters.length !== 1 || !ts.isIdentifier(node.parameters[0].name) ||
      !ts.isCallExpression(node.parent) || !node.parent.arguments.includes(node)) return false;
  // Constant and aggregate results belong to the ordinary value compiler.
  const body=node.body;
  return ts.isBlock(body) || ts.isBinaryExpression(body) || ts.isPrefixUnaryExpression(body) ||
    ts.isCallExpression(body) || ts.isParenthesizedExpression(body);
}

export const predicateCallbackImports=[
  '#[allow(unused_imports)]',
  'use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};',
  '#[allow(unused_imports)]',
  'use crate::wire_json::JsonRef;',
].join('\n');

export function lowerPredicateCallback(file, fn, checker) {
  const start=fn.getStart(file), name='linked_callable_at_'+start;
  const p=fn.parameters[0];
  const lowered=tryPredicateBody(file,{fn,name,owner:p.name},checker);
  if (!lowered) return;
  const receiver=fn.parent.expression;
  return {
    kind:'callable',start,end:fn.end,captures:[],
    owner:ts.isPropertyAccessExpression(receiver)?receiver.name.text:
      ts.isIdentifier(receiver)?receiver.text:null,
    operations:lowered.features,fields:lowered.fields,
    result:{lowered:{
      name,exported:false,params:[{name:p.name.text,type:'json|undefined'}],type:'json-predicate',
      domain:lowered.domain,code:lowered.code.replace(/^pub fn /,'pub(crate) fn '),patterns:[],
    },linked:[],patterns:new Map()},
  };
}
