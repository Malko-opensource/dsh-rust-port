import ts from 'typescript';
import {posix} from 'node:path';
import {browserDeclarations,browserModule} from './browser-declarations.mjs';
import {popupTree} from './popup-hooks.mjs';
import {lowerMarkdownView} from './markdown-views.mjs';

const chat='packages/client/ui-chat/src/client/';
const row=chat+'chat/MessageItem.tsx',tail=chat+'conversation-nodes/turn-tail.ts';
const usage='packages/llm/token-meter/src/turn-usage.ts',stream='packages/llm/llm/src/assistant-stream.ts';
const trajectoryDir='packages/client/ui-trajectory/src/client/';
const trajectoryAssistant=trajectoryDir+'trajectory-assistant-definition.ts';
const base='app/src/transcript-feedback/',viewTarget='app/src/markdown/generated/TurnFeedback.js';
export const feedbackSources=[row,tail,usage,stream,trajectoryAssistant];
const owners=new Map([[row,[viewTarget]],[tail,['turn-tail.js','turn-tail.d.ts']],[usage,['turn-usage.js','turn-usage.d.ts']],
  [stream,['stream-usage.js','stream-usage.d.ts']],[trajectoryAssistant,['trajectory-assistant.js','trajectory-assistant.d.ts']]]);
export const feedbackTargets=path=>(owners.get(path)??[]).map(name=>name.startsWith('app/')?name:base+name);

// This selects pure render functions from a mixed module. It makes no claim
// about unrelated original exports or their module initialization.
export function renderClosure(path,raw,names){
  const tree=popupTree(path,raw);
  const options={noLib:true,noResolve:true,jsx:ts.JsxEmit.Preserve};
  const host=ts.createCompilerHost(options);
  host.getSourceFile=file=>file===path?tree:undefined;
  const checker=ts.createProgram([path],options,host).getTypeChecker();
  const imports=new Map(),functions=new Map(),selected=new Set(),used=new Set();
  const fail=node=>{throw Error('Unsupported render closure '+path+': '+node.getText(tree).slice(0,96));};
  for(const st of tree.statements){
    if(ts.isImportDeclaration(st)){
      const clause=st.importClause;
      if(clause?.name)imports.set(checker.getSymbolAtLocation(clause.name),{st,binding:clause.name});
      if(clause?.namedBindings&&ts.isNamedImports(clause.namedBindings))
        for(const b of clause.namedBindings.elements)imports.set(checker.getSymbolAtLocation(b.name),{st,binding:b});
    }else if(ts.isFunctionDeclaration(st)&&st.name)functions.set(checker.getSymbolAtLocation(st.name),{st,fn:st});
    else if(ts.isVariableStatement(st)&&st.declarationList.flags&ts.NodeFlags.Const&&st.declarationList.declarations.length===1){
      const d=st.declarationList.declarations[0],init=d.initializer;
      if(!init||!ts.isCallExpression(init)||!ts.isIdentifier(init.expression))continue;
      const memo=imports.get(checker.getSymbolAtLocation(init.expression));
      if(memo?.st.moduleSpecifier.text==='react'&&(memo.binding.propertyName??memo.binding.name)?.text==='memo'&&
        init.arguments.length===1&&ts.isFunctionExpression(init.arguments[0])&&init.arguments[0].name?.text===d.name.text)
        functions.set(checker.getSymbolAtLocation(d.name),{st,fn:init.arguments[0],memo});
    }
  }
  const allowedBinary=new Set(['===','!==','&&','||','??']);
  const passiveTags=new Set(['div','span','code','p','em','strong','small']);
  const selectedSymbols=new Set();
  function select(entry){
    const {st,fn,memo}=entry;
    if(selected.has(st))return;
    selected.add(st);
    const name=ts.isFunctionDeclaration(st)?st.name:st.declarationList.declarations[0].name;
    selectedSymbols.add(checker.getSymbolAtLocation(name));
    if(memo)used.add(memo);
    if(!fn.body||fn.asteriskToken||fn.modifiers?.some(x=>x.kind===ts.SyntaxKind.AsyncKeyword))fail(fn);
    function read(n){
      if(ts.isIdentifier(n)){
        if(n.text==='undefined'&&!checker.getSymbolAtLocation(n)?.declarations?.length)return;
        const sym=checker.getSymbolAtLocation(n);
        if(functions.has(sym)){select(functions.get(sym));return;}
        const imported=imports.get(sym);
        if(imported){
          const spec=imported.st.moduleSpecifier.text;
          if(!(ts.isIdentifier(imported.binding)&&/^\.\.?\/.+\.module\.css$/.test(spec))&&
            !(spec==='@deepseek-ai/dsh-client-ui-primitives/client'&&ts.isImportSpecifier(imported.binding)&&
              ts.isJsxSelfClosingElement(n.parent)&&n.parent.tagName===n))fail(n);
          used.add(imported);return;
        }
        if(sym?.declarations?.some(d=>fn.parameters.some(p=>d.pos>=p.pos&&d.end<=p.end)))return;
        fail(n);
      }
      if(ts.isPropertyAccessExpression(n)){read(n.expression);return;}
      if(ts.isJsxAttribute(n)){
        if(!ts.isIdentifier(n.name)||/^(?:on[A-Z]|ref$|key$|dangerouslySetInnerHTML$)/.test(n.name.text))fail(n);
        if(n.initializer)read(n.initializer);return;
      }
      if(ts.isJsxOpeningElement(n)||ts.isJsxSelfClosingElement(n)){
        if(!ts.isIdentifier(n.tagName))fail(n.tagName);
        if(/^[a-z]/.test(n.tagName.text)){if(!passiveTags.has(n.tagName.text))fail(n.tagName);}
        else read(n.tagName);
        n.attributes.properties.forEach(read);return;
      }
      if(ts.isJsxClosingElement(n)||ts.isJsxText(n)||ts.isStringLiteralLike(n)||ts.isNumericLiteral(n)||
        [ts.SyntaxKind.TrueKeyword,ts.SyntaxKind.FalseKeyword,ts.SyntaxKind.NullKeyword].includes(n.kind))return;
      if(ts.isConditionalExpression(n)){read(n.condition);read(n.whenTrue);read(n.whenFalse);return;}
      if(ts.isBinaryExpression(n)&&allowedBinary.has(n.operatorToken.getText(tree))){read(n.left);read(n.right);return;}
      if(ts.isCallExpression(n)){
        if(!ts.isIdentifier(n.expression))fail(n);
        read(n.expression);
        n.arguments.forEach(read);return;
      }
      if(ts.isBlock(n)||ts.isReturnStatement(n)||ts.isIfStatement(n)||ts.isParenthesizedExpression(n)||
        ts.isJsxElement(n)||ts.isJsxExpression(n)){
        ts.forEachChild(n,read);return;
      }
      fail(n);
    }
    read(fn.body);
  }
  for(const name of names){
    const entry=[...functions].find(([symbol,r])=>symbol?.name===name&&r.st.modifiers?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword));
    if(!entry)throw Error('Missing render closure export '+name);
    select(entry[1]);
  }
  // A module may replace a hoisted function after its declaration. Reject a
  // selected binding whose value depends on such unprojected initialization.
  function writes(n){
    if(ts.isIdentifier(n)&&selectedSymbols.has(checker.getSymbolAtLocation(n))){
      let operand=n,owner=n.parent;
      while(ts.isParenthesizedExpression(owner)||ts.isArrayLiteralExpression(owner)||ts.isObjectLiteralExpression(owner)||
        ts.isPropertyAssignment(owner)||ts.isShorthandPropertyAssignment(owner)){operand=owner;owner=owner.parent;}
      if(ts.isBinaryExpression(owner)&&owner.left===operand&&owner.operatorToken.kind>=ts.SyntaxKind.FirstAssignment&&
        owner.operatorToken.kind<=ts.SyntaxKind.LastAssignment||
        (ts.isForOfStatement(owner)||ts.isForInStatement(owner))&&owner.initializer===operand||
        (ts.isPostfixUnaryExpression(owner)||ts.isPrefixUnaryExpression(owner))&&
        [ts.SyntaxKind.PlusPlusToken,ts.SyntaxKind.MinusMinusToken].includes(owner.operator))fail(owner);
    }
    ts.forEachChild(n,writes);
  }
  writes(tree);
  const pieces=[];
  for(const st of tree.statements){
    if(selected.has(st))pieces.push(st.getText(tree));
    if(ts.isImportDeclaration(st)){
      const bindings=[...used].filter(r=>r.st===st).map(r=>r.binding);
      const defaultName=bindings.find(ts.isIdentifier)?.text,named=bindings.filter(ts.isImportSpecifier);
      if(bindings.length)pieces.push('import '+[defaultName,named.length&&'{'+named.map(b=>b.getText(tree)).join(',')+'}'].filter(Boolean).join(', ')+' from '+st.moduleSpecifier.getText(tree)+';');
    }
  }
  return lowerMarkdownView(path,pieces.join('\n'),spec=>{throw Error('Unresolved render import '+spec);});
}

export function transcriptFeedbackFiles(sources){
  const out=new Map();
  function input(path){return ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);}
  out.set(viewTarget,renderClosure(row,sources.get(row),['TurnErrorNodeView','TurnMaxTokensNodeView'])
    +'\nexport { failureMessage };\n');
  const definitions='../client-modules/'+chat+'conversation-nodes/';
  for(const [path,imports] of [[tail,{'@deepseek-ai/dsh-token-meter/client':'./turn-usage.js','./common.ts':definitions+'common.js'}],
    [usage,{'@deepseek-ai/dsh-llm/assistant-stream':'./stream-usage.js'}],
    [trajectoryAssistant,{
      '@deepseek-ai/dsh-llm/assistant-stream':'./stream-usage.js',
      './trajectory-definition-common.ts':'../client-modules/'+trajectoryDir+'trajectory-definition-common.js',
      './trajectory-event-projection.ts':'../client-modules/'+trajectoryDir+'trajectory-event-projection.js',
    }]]){
    const [target,declaration]=feedbackTargets(path);
    out.set(target,browserModule(input(path),{target,imports}));
    if(path===trajectoryAssistant){
      const {outputText,diagnostics}=ts.transpileDeclaration(input(path).text,{fileName:path,reportDiagnostics:true});
      if(diagnostics.length)throw Error('Unable to emit Trajectory Assistant declaration: '+ts.flattenDiagnosticMessageText(diagnostics[0].messageText,'\n'));
      out.set(declaration,outputText.replace('@deepseek-ai/cordis','../gateway/declarations/vendor/cordis/src/index.js'));
    }else{
      out.set(declaration,'export * from "../client-types/'+path.replace(/\.ts$/,'.js')+'";\n');
    }
  }
  const [js,dts]=feedbackTargets(stream);
  const streamExports=['lastAssistantStreamChunk','assistantStreamFirstTokenTime'];
  out.set(js,browserDeclarations(input(stream),{
    declarations:[...streamExports,'isTokenDelta','runFirstTokenTime','firstRunMemberTime'],exports:streamExports,
  }));
  out.set(dts,'export { '+streamExports.join(', ')+' } from "../gateway/declarations/'+posix.dirname(stream)+'/assistant-stream.js";\n');
  return out;
}
