import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import ts from 'typescript';

export const frameSource='packages/client/ui-sidebar-browser/src/client/electron/ElectronWebViewImpl.ts';
export const catalogTarget='desktop/src/chromium_net_errors.rs';
const chromium='152.0.7977.169'; // https://releases.electronjs.org/release/v44.11.5
const folder='upstream/platform/chromium-'+chromium;
const inputs=[
  ['net_error_list.h','8647b49488fbd0856ff03056c459ddfd115a89533637ddb8037637e9c7def243'],
  ['LICENSE','368cca1106be99d39ecd32a38d8305585d802a475effb66380b91ffc9bcf709b']
];

function ignoredError(frame) {
  const tree=ts.createSourceFile(frameSource,frame,ts.ScriptTarget.Latest,true);
  let ignored;
  function visit(node) {
    if(ts.isCallExpression(node) && node.expression.getText(tree)==='element.addEventListener' &&
        node.arguments[0]?.text==='did-fail-load') {
      const handler=node.arguments[1];
      const condition=handler.body.statements.find(ts.isIfStatement)?.expression;
      if(!condition || !ts.isBinaryExpression(condition) || condition.operatorToken.kind!==ts.SyntaxKind.AmpersandAmpersandToken ||
          condition.left.getText(tree)!=='failure.isMainFrame') throw Error('Changed browser main-frame guard');
      const test=condition.right;
      if(!ts.isBinaryExpression(test) || test.left.getText(tree)!=='failure.errorCode' ||
          test.operatorToken.kind!==ts.SyntaxKind.ExclamationEqualsEqualsToken || !ts.isPrefixUnaryExpression(test.right) ||
          test.right.operator!==ts.SyntaxKind.MinusToken || !ts.isNumericLiteral(test.right.operand) || ignored!==undefined)
        throw Error('Changed browser failure guard');
      ignored=-Number(test.right.operand.text);
    }
    ts.forEachChild(node,visit);
  }
  visit(tree);
  if(!Number.isSafeInteger(ignored)) throw Error('Missing ignored browser failure');
  return ignored;
}

export function browserErrorCatalog(root,lock,frame) {
  const desktop=lock.match(/^  apps\/desktop:\n((?:    [^\n]*\n|\n)*)/m)?.[1];
  if(!desktop || !/^      electron:\n        specifier: [^\n]+\n        version: 44\.11\.5(?:\(|\n)/m.test(desktop))
    throw Error('Review Chromium error catalogue for the locked Electron version');
  const [header,license]=inputs.map(([name,expected])=>{
    const bytes=readFileSync(join(root,folder,name));
    if(createHash('sha256').update(bytes).digest('hex')!==expected) throw Error('Changed Chromium source '+name);
    return bytes.toString('utf8');
  });
  const entries=[];
  for(const line of header.split('\n').filter(line=>line.startsWith('NET_ERROR('))) {
    const entry=/^NET_ERROR\(([A-Z0-9_]+), (-\d+)\)$/.exec(line);
    if(!entry) throw Error('Unsupported Chromium error declaration');
    entries.push(['ERR_'+entry[1],Number(entry[2])]);
  }
  const ignored=ignoredError(frame);
  if(!entries.some(([,code])=>code===ignored)) throw Error('Unknown ignored network error '+ignored);
  return ['// Generated from Chromium '+chromium+' net/base/net_error_list.h and the pinned browser frame.',
    header.split('\n')[0],license.trimEnd(),
    'pub(super) const IGNORED: i32 = '+ignored+';',
    'pub(super) fn lookup(name: &str) -> Option<(i32, &\'static str)> {','    Some(match name {',
    ...entries.map(([name,code])=>'        "'+name+'" => ('+code+', "'+name+'"),'),
    '        _ => return None,','    })','}',''].join('\n');
}
