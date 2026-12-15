import ts from 'typescript';
import {createHash} from 'node:crypto';
import {runInNewContext} from 'node:vm';
import {shortcutInput} from './shortcut-input.mjs';

// Representative keys cover this handler only while its observable predicates
// and data dependencies have the reviewed shape. Press/repeat assignments are
// evaluated from the supplied source and may change without expanding the domain.
function checkSourceShape(sources) {
  const path='apps/desktop/src/keyboard.ts';
  const tree=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  const install=tree.statements.find(n=>ts.isFunctionDeclaration(n) && n.name?.text==='installDesktopShortcuts');
  const attach=install?.body?.statements.find(n=>ts.isFunctionDeclaration(n) && n.name?.text==='attachInput');
  if(!attach) throw Error('Missing native shortcut attachment');
  const transform=ctx=>node=>{
    function visit(n) {
      if(ts.isCallExpression(n) && ts.isPropertyAccessExpression(n.expression) &&
          n.expression.expression.getText(tree)==='consumed' && n.expression.name.text==='set' &&
          n.arguments.length===2 && ts.isStringLiteral(n.arguments[1]) && ['repeat','press'].includes(n.arguments[1].text)) {
        return ts.factory.updateCallExpression(n,n.expression,n.typeArguments,[n.arguments[0],ts.factory.createStringLiteral('role')]);
      }
      return ts.visitEachChild(n,visit,ctx);
    }
    return ts.visitNode(node,visit);
  };
  const result=ts.transform(attach,[transform]);
  let code;
  try {code=ts.createPrinter({removeComments:true}).printNode(ts.EmitHint.Unspecified,result.transformed[0],tree);}
  finally {result.dispose();}
  const scanner=ts.createScanner(ts.ScriptTarget.Latest,true,ts.LanguageVariant.Standard,code);
  const tokens=[];
  while(scanner.scan()!==ts.SyntaxKind.EndOfFileToken) tokens.push(scanner.getTokenText());
  const digest=createHash('sha256').update(JSON.stringify(tokens)).digest('hex');
  if(digest!=='fb7fa616d082f4585f4cecc6f7fce3cf37606abe0acfe097b8762d41abbdb512') throw Error('Unreviewed native shortcut input shape: '+digest);
}

function sourceRouter(sources) {
  checkSourceShape(sources);
  const path='packages/client/shortcuts/src/binding.ts';
  const tree=ts.createSourceFile(path,sources.get(path).toString(),ts.ScriptTarget.Latest,true);
  const key=tree.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name?.text==='bindingKey');
  if (!key) throw Error('Missing bindingKey for guest routing');
  const options={target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.CommonJS};
  const compile=source=>ts.transpileModule(source,{compilerOptions:options}).outputText;
  const bindings={};
  runInNewContext(compile(key.getText(tree)),{exports:bindings});
  const module={exports:{},require(spec){
    if (spec!=='./ported/packages/client/shortcuts/src/binding.js') throw Error(spec);
    return bindings;
  }};
  runInNewContext(compile(shortcutInput(sources,{guestFixture:true})),module);
  return {router:module.exports.createMainKeyRouter(),bindingKey:bindings.bindingKey};
}

// The source uses only equality, membership, and cardinality (exactly two keys).
// Representative key names distinguish the current key, peers and unrelated presses.
export function nativeShortcutPolicy(sources) {
  const {router,bindingKey}=sourceRouter(sources);
  const roles=[undefined,'press','repeat'];
  function evaluate({down=true,repeat=false,modifier=false,already=false,peers=0,role=0,
      single=false,pair=false,recording=false,dead=false,priorDead=false,composing=false,altgr=false}) {
    const key=modifier?'ControlLeft':'KeyD';
    const others=['KeyH','KeyK'].slice(0,peers);
    const own=[['F9','press'],...others.map(name=>[name,'press'])];
    if (role) own.push([key,roles[role]]);
    router.seed(already?key:undefined,others,own,priorDead);
    const keys=new Set();
    if (single) keys.add(bindingKey({code:key,modifiers:['control']}));
    if (pair) keys.add(bindingKey({code:key,secondCode:'KeyH',modifiers:['control']}));
    let handled=false;
    const packet=router.route({preventDefault(){handled=true;}},{
      code:key,type:down?'keyDown':'keyUp',key:dead?'Dead':'',control:true,
      modifiers:altgr?['altgr']:[],isComposing:composing,isAutoRepeat:repeat
    },1,'rev',recording,keys,true);
    const {held,consumed,deadKey}=router.inspect();
    const cleared=!consumed.has('F9');
    if (cleared && (handled || packet || consumed.size || held.size)) throw Error('Unsupported composition decision');
    const dispatched=packet ? packet.secondCode===undefined ? 1 : 2 : 0;
    if (packet && (!handled || packet.kind!=='webview' || !down)) throw Error('Unexpected guest delivery');
    if (others.length===2 && held.has(others[0])!==held.has(others[1])) throw Error('Unexpected partial held set');
    const current=roles.indexOf(consumed.get(key));
    if (current<0) throw Error('Unknown consumed role');
    return {cleared,deadKey,step:[handled,dispatched,held.has(key),!peers || held.has(others[0]),
      current,Boolean(peers && consumed.get(others[0])==='repeat')]};
  }
  const guards=Array.from({length:64},(_,i)=>{
    const [down,dead,priorDead,composing,altgr,recording]=Array.from({length:6},(_,bit)=>!!(i&(1<<bit)));
    const result=evaluate({down,dead,priorDead,composing,altgr,recording,peers:1,already:true,role:1,single:true});
    return Number(result.cleared)+2*Number(result.deadKey);
  });
  const plans=[],index=[];
  for (let mask=0;mask<64;mask++) for(let peers=0;peers<3;peers++) for(let role=0;role<3;role++) {
    const [down,repeat,modifier,already,single,pair]=Array.from({length:6},(_,bit)=>!!(mask&(1<<bit)));
    const {step}=evaluate({down,repeat,modifier,already,single,pair,peers,role});
    const row=step.join(',');
    let id=plans.indexOf(row);
    if (id<0) {id=plans.length;plans.push(row);}
    index.push(id);
  }
  if (plans.length>256) throw Error('Unsupported native key state space');
  const rows=plans.map(row=>{
    const [handled,dispatch,held,keepPeers,role,repeatPeer]=row.split(',');
    return '    Step { handled: '+handled+', dispatch: Dispatch::'+['None','Single','Pair'][dispatch]+
      ', held: '+held+', keep_peers: '+keepPeers+', consumed: '+['None','Some(Role::Press)','Some(Role::Repeat)'][role]+
      ', repeat_peer: '+repeatPeer+' },';
  });
  const chunks=[];
  for(let i=0;i<index.length;i+=18) chunks.push('    '+index.slice(i,i+18).join(', ')+',');
  return '// Generated by evaluating the pinned guest keyboard handler.\n'+
    'const GUARD: [u8; 64] = '+JSON.stringify(guards)+';\nconst STEPS: &[Step] = &[\n'+rows.join('\n')+
    '\n];\nconst DECISION: [u8; 576] = [\n'+chunks.join('\n')+'\n];\n';
}
