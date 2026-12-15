import ts from 'typescript';
import {posix} from 'node:path';
import {createHash} from 'node:crypto';

const sha=text=>createHash('sha256').update(text).digest('hex');
export const viewElementHelper='app/src/markdown/elements.svelte.js';
const tree=(path,text,kind)=>ts.createSourceFile(path,text.toString(),ts.ScriptTarget.Latest,true,kind);
const exported=n=>n.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword);
const unwrap=n=>ts.isParenthesizedExpression(n)?unwrap(n.expression):n;

// Only JSX returns already lowered to the same element constructor as the
// Svelte consumer can use this ABI. Preserve unrelated slots and React types.
export function elementReturnDeclarations(declaration,target,implementation,helper){
  const js=tree(target,implementation,ts.ScriptKind.JS);
  const bindings=js.statements.filter(ts.isImportDeclaration).filter(s=>posix.join(posix.dirname(target),s.moduleSpecifier.text)===viewElementHelper)
    .flatMap(s=>s.importClause?.namedBindings?.elements??[]).filter(e=>(e.propertyName??e.name).text==='element');
  if(bindings.length!==1)return;
  const name=bindings[0].name.text;
  const abi=tree(viewElementHelper,helper,ts.ScriptKind.JS).statements.find(n=>ts.isFunctionDeclaration(n)&&exported(n)&&n.name?.text==='element');
  if(!abi?.body || ts.createPrinter({removeComments:true}).printNode(ts.EmitHint.Unspecified,abi,abi.getSourceFile()).replace(/\s+/g,' ')!==
      'export function element(type, attributes, ...children) { const { key, ...props } = attributes ?? {}; if (children.length) props.children = children.length === 1 ? children[0] : children; return { type, key, props }; }')return;
  function binds(n){
    if(!n)return false;
    if(ts.isIdentifier(n))return n.text===name;
    return ts.isBindingPattern(n)&&n.elements.some(e=>ts.isBindingElement(e)&&binds(e.name));
  }
  const functions=new Map(js.statements.filter(s=>ts.isFunctionDeclaration(s)&&exported(s)).map(f=>[f.name?.text,f]));
  const original=tree('view.d.ts',declaration,ts.ScriptKind.TS),edits=[],views=[];
  for(const d of original.statements){
    const ret=d.type;
    if(!ts.isFunctionDeclaration(d)||!ret||!ts.isImportTypeNode(ret)||ret.argument.literal?.text!=='react'||
       !ret.qualifier||!ts.isQualifiedName(ret.qualifier)||ret.qualifier.left.getText(original)!=='JSX'||ret.qualifier.right.text!=='Element')continue;
    const fn=functions.get(d.name.text);
    if(!fn?.body||!ts.isReturnStatement(fn.body.statements.at(-1))||fn.parameters.some(p=>binds(p.name)))continue;
    const types=new Set();let valid=true;
    function inspect(n){
      if(!valid)return;
      if((ts.isVariableDeclaration(n)||ts.isClassDeclaration(n)||ts.isFunctionDeclaration(n))&&binds(n.name)){valid=false;return;}
      if(ts.isFunctionLike(n)||ts.isClassLike(n))return;
      if(ts.isReturnStatement(n)){
        const e=n.expression&&unwrap(n.expression);
        if(!e||!ts.isCallExpression(e)||!ts.isIdentifier(e.expression)||e.expression.text!==name||!e.arguments.length){valid=false;return;}
        const tag=e.arguments[0];types.add(ts.isStringLiteral(tag)?JSON.stringify(tag.text):'unknown');
      }
      ts.forEachChild(n,inspect);
    }
    inspect(fn.body);
    if(!valid||!types.size)continue;
    const tag=types.has('unknown')?'unknown':[...types].join(' | ');
    edits.push([ret.getStart(original),ret.end,'{ type: '+tag+'; key: unknown; props: Record<string, unknown> }']);
    views.push(d.name.text);
  }
  if(!edits.length)return;
  let result=declaration;
  for(const [start,end,text] of edits.reverse())result=result.slice(0,start)+text+result.slice(end);
  return {declaration:result,proof:{target,helper:viewElementHelper,targetHash:sha(implementation),helperHash:sha(helper),functions:views}};
}
