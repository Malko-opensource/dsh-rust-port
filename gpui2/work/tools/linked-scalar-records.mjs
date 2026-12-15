import ts from 'typescript';

const S=ts.SyntaxKind,skip=Symbol('unsupported linked JSON construction');
const need=x=>{if(!x)throw skip;return x;};
const id=n=>ts.isIdentifier(n)&&/^[A-Za-z_][A-Za-z0-9_]*$/.test(n.text);
const safeKey=k=>/^[A-Za-z_$][\w$]*$/.test(k)&&!inherited.has(k);
const inherited=new Set([Object,String,Number,Boolean,Array].flatMap(obj=>Object.getOwnPropertyNames(obj.prototype)));
function strip(n){while(n&&(ts.isParenthesizedExpression(n)||ts.isAsExpression(n)||ts.isNonNullExpression(n)||ts.isTypeAssertionExpression(n)||ts.isSatisfiesExpression(n)))n=n.expression;return n;}
const units=s=>'vec!['+Array.from({length:s.length},(_,i)=>s.charCodeAt(i)).join(', ')+']';

export const linkedProjectionSupport=`
pub enum LinkedProjection<'a> {
    Input(Option<crate::wire_json::JsonRef<'a>>), Value(LinkedValue),
    Array(Vec<Self>), Object(Vec<(&'static str,Self)>),
}
#[derive(Debug, PartialEq, Eq)]
pub struct LinkedReadError { pub receiver: &'static str, pub property: &'static str }
impl std::fmt::Display for LinkedReadError {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result {
        write!(f,"Cannot read properties of {} (reading '{}')",self.receiver,self.property)
    }
}
impl std::error::Error for LinkedReadError {}
fn linked_property<'a>(v:Option<crate::wire_json::JsonRef<'a>>,key:&'static str,optional:bool) ->
    Result<Option<crate::wire_json::JsonRef<'a>>,LinkedReadError> {
    use crate::wire::JsonKind;
    match v {
        None if !optional => Err(LinkedReadError{receiver:"undefined",property:key}),
        Some(r) if r.kind()==JsonKind::Null && !optional => Err(LinkedReadError{receiver:"null",property:key}),
        _ => Ok(v.and_then(|r|r.member(key))),
    }
}`;

export function closedRecordBody(fn){
  if(!fn.parameters?.length||!fn.body)return;
  let root=fn.body;
  if(ts.isBlock(root)) {
    if(root.statements.length!==1||!ts.isReturnStatement(root.statements[0]))return;
    root=root.statements[0].expression;
  }
  root=strip(root);
  return root&&(ts.isObjectLiteralExpression(root)||ts.isArrayLiteralExpression(root));
}

export function linkedRecordConsumer({info,refs,fn,node,whole,name,exported,owner,closed=false}){
  try {
    let root=whole?fn.body:node;
    if(ts.isBlock(root)){need(root.statements.length===1&&ts.isReturnStatement(root.statements[0])&&root.statements[0].expression);root=root.statements[0].expression;}
    root=strip(root);
    need(ts.isObjectLiteralExpression(root)||ts.isArrayLiteralExpression(root));
    const slots=new Map(), deps=new Map(),reads=new Set(),checker=refs.checker;
    if(whole){
      need(!ts.getDecorators(fn)?.length);
      need(!fn.asteriskToken&&!fn.typeParameters&&!fn.modifiers?.some(v=>![S.ExportKeyword,S.DefaultKeyword,S.PublicKeyword,S.PrivateKeyword,S.ProtectedKeyword,S.StaticKeyword].includes(v.kind)));
      for(const p of fn.parameters){need(id(p.name)&&p.name.text!=='this'&&!p.modifiers&&!p.dotDotDotToken&&!p.initializer&&!p.questionToken&&!slots.has(p.name.text));slots.set(p.name.text,p);}
    }
    function borrow(n){
      n=strip(n);
      if(ts.isPropertyAccessExpression(n)||ts.isElementAccessExpression(n)){
        need(!(n.flags&ts.NodeFlags.OptionalChain)||n.questionDotToken);
        const k=ts.isPropertyAccessExpression(n)?n.name.text:ts.isStringLiteralLike(n.argumentExpression)?n.argumentExpression.text:'';
        need(safeKey(k));
        return 'super::linked_property('+borrow(n.expression)+',"'+k+'",'+!!n.questionDotToken+')?';
      }
      need(id(n));
      const sym=ts.isShorthandPropertyAssignment(n.parent)&&n.parent.name===n?checker.getShorthandAssignmentValueSymbol(n.parent):checker.getSymbolAtLocation(n);
      const d=sym?.valueDeclaration;
      need(d&&(ts.isParameter(d)||ts.isVariableDeclaration(d)||ts.isBindingElement(d))&&ts.isIdentifier(d.name));
      if(!slots.has(n.text)){
        need(!whole&&d.pos<n.pos&&!info.writes.has(n.text)&&!info.writes.has('*')&&(!ts.isVariableDeclaration(d)||d.initializer));
        for(let a=n;a;a=a.parent)need(a!==d);
        slots.set(n.text,d);
      }
      need(slots.get(n.text)===d);reads.add(d);return 'p_'+n.text;
    }
    const scalar=(variant,code)=>'super::LinkedProjection::Value(super::LinkedValue::'+variant+'('+code+'))';
    function project(n){
      n=strip(n);
      const link=refs.found.get(n);
      if(link){
        const o=link.owner;need(o.kind==='constant');
        const prior=deps.get(link.name)??{...link,buildSpecifiers:new Set()};
        for(const s of link.buildSpecifiers)prior.buildSpecifiers.add(s);deps.set(link.name,prior);
        const val=o.code??o.rust;
        return scalar({number:'Number',boolean:'Boolean',string:'Text'}[o.type],
          o.type==='string'&&!o.owned?'('+val+').to_vec()':val);
      }
      if(ts.isObjectLiteralExpression(n)){
        const keys=new Set(),rows=[];
        for(const p of n.properties){
          need((ts.isPropertyAssignment(p)||ts.isShorthandPropertyAssignment(p)) && !p.objectAssignmentInitializer &&
            (ts.isIdentifier(p.name)||ts.isStringLiteral(p.name))&&safeKey(p.name.text)&&!keys.has(p.name.text));
          keys.add(p.name.text);
          rows.push('("'+p.name.text+'", '+project(ts.isPropertyAssignment(p)?p.initializer:p.name)+')');
        }
        return 'super::LinkedProjection::Object(vec!['+rows.join(', ')+'])';
      }
      if(ts.isArrayLiteralExpression(n))return 'super::LinkedProjection::Array(vec!['+n.elements.map(project).join(', ')+'])';
      if(ts.isStringLiteralLike(n))return scalar('Text',units(n.text));
      if(ts.isNumericLiteral(n)){const v=Number(n.text);need(Number.isFinite(v));return scalar('Number',v+'f64');}
      if(n.kind===S.TrueKeyword||n.kind===S.FalseKeyword)return scalar('Boolean',String(n.kind===S.TrueKeyword));
      if(n.kind===S.NullKeyword)return 'super::LinkedProjection::Value(super::LinkedValue::Null)';
      if(ts.isIdentifier(n)&&n.text==='undefined'&&refs.undefinedReads.has(n))return 'super::LinkedProjection::Input(None)';
      return 'super::LinkedProjection::Input('+borrow(n)+')';
    }
    const code=project(root);
    // An entire callable whose only inputs are its own parameters needs no
    // module owner. Keep standalone fragments on their existing owner rule.
    need(deps.size || closed && whole && reads.size);
    const args=[...slots].map(([name,d])=>({name,type:'json|undefined',start:d.getStart(info.file)}));
    const captures=args.slice(whole?fn.parameters.length:0);
    return {result:{lowered:{name,exported,type:'linked-json',params:args.map(({name,type})=>({name,type})),constants:[],calls:[],patterns:[],
      domain:'original modules initialized; ordinary JSON values or undefined slots, unchanged intrinsic prototypes; preserves new object and array identity, UTF-16 and JS read errors',
      code:(exported?'pub':'pub(crate)')+" fn f_"+name+"<'a>("+args.map(p=>"p_"+p.name+": Option<crate::wire_json::JsonRef<'a>>").join(', ')+
        ") -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {\n    Ok("+code+")\n}"},
      linked:[...deps.values()].map(l=>({...l,buildSpecifiers:[...l.buildSpecifiers]})),patterns:new Map()},
      start:node.getStart(info.file),end:node.end,owner,captures};
  }catch(e){if(e!==skip)throw e;}
}
