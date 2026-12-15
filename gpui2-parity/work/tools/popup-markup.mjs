import ts from 'typescript';
import {containsJsx,raw,requirePopup,unwrap} from './popup-hooks.mjs';

const native=new Set(['div','span','button','nav','svg','g','circle','path']);
const reactNodes=new Set(['anchor','children','icon','text','backLabel','entry.label','sub.label','entry.text','action.prefix','action.label','disabledReason']);
const portalCallbacks={
  onPointerEnter:'enterPortal',
  onPointerLeave:'leavePortal',
};
export const renderValue='{#snippet renderValue(node)}{#if typeof node === "function"}{@render node()}{:else if node != null && typeof node === "object" && Symbol.iterator in node}{#each Array.from(node) as part}{@render renderValue(part)}{/each}{:else if node != null && typeof node.then === "function"}{#await node then part}{@render renderValue(part)}{/await}{:else if typeof node === "number" || typeof node === "bigint" || typeof node === "string"}{node}{/if}{/snippet}';

export function popupMarkup(owner, renderCalls={}, {snippets=new Set(),callbackRefs=new Set(),expression:lowerExpression,sourceKeys=false,componentSpread=new Set(),componentRefs={},nativeTags=native,attributeSnippet,bubblingFocus=false}={}) {
  // helpers: names from app/src/primitives/control-dom.js the emitted markup calls; each caller imports them.
  const imports=new Set(),helpers=new Set();
  const value=node=>{requirePopup(node&&!containsJsx(node),'expression in '+owner);return raw(node);};
  const prop=a=>!a.initializer?'true':ts.isStringLiteral(a.initializer)?JSON.stringify(a.initializer.text):value(a.initializer.expression);
  function child(n) {
    if(ts.isJsxExpression(n))return n.expression?render(n.expression):'';
    if(ts.isJsxText(n)){if(!n.text.trim())return '';requirePopup(!/[\r\n&]/.test(n.text),'multiline popup text');return '{'+JSON.stringify(n.text)+'}';}
    return render(n);
  }
  function render(expression,opts={}) {
    const n=unwrap(expression);
    const lowered=lowerExpression?.(n,render);
    if(lowered!==undefined)return lowered;
    if(ts.isIdentifier(n)&&snippets.has(n.text))return '{@render '+n.text+'()}';
    if(ts.isJsxFragment(n))return n.children.map(child).join('');
    if(n.kind===ts.SyntaxKind.NullKeyword)return '';
    if(ts.isConditionalExpression(n)){
      if(owner==='Menu'&&raw(n.condition)==='portal'&&raw(n.whenFalse)==='list'){
        requirePopup(raw(n.whenTrue).includes('createPortal(list, document.body)'),'menu portal');
        return '{#key portal}{@render list()}{/key}';
      }
      return '{#if '+value(n.condition)+'}'+render(n.whenTrue,opts)+'{:else}'+render(n.whenFalse,opts)+'{/if}';
    }
    if(ts.isBinaryExpression(n)&&n.operatorToken.kind===ts.SyntaxKind.AmpersandAmpersandToken&&(containsJsx(n.right)||snippets.has(raw(unwrap(n.right)))||(ts.isCallExpression(unwrap(n.right)) && Object.hasOwn(renderCalls,raw(unwrap(n.right).expression))))){
      return '{#if '+value(n.left)+'}'+render(n.right,opts)+'{/if}';
    }
    if(ts.isCallExpression(n)) {
      const callee=raw(n.expression);
      if(Object.hasOwn(renderCalls,callee))return renderCalls[callee](n,render,imports);
      if(callee==='createPortal') {
        requirePopup(n.arguments.length===2&&raw(n.arguments[1])==='document.body','portal document');
        return render(n.arguments[0],{portal:true});
      }
      if(callee==='renderMenuDecoration') {
        imports.add('MenuDecoration');
        return '<MenuDecoration entry={'+value(n.arguments[0])+'}/>';
      }
      if(callee==='renderEntry')return '{@render renderEntry('+n.arguments.map(value).join(', ')+')}';
      if(ts.isPropertyAccessExpression(n.expression)&&n.expression.name.text==='map'){
        const cb=n.arguments[0],list=value(n.expression.expression);
        requirePopup(ts.isArrowFunction(cb)&&(cb.parameters.length===1 || sourceKeys && cb.parameters.length===2)&&!ts.isBlock(cb.body),'list '+list);
        const item=cb.parameters.map(p=>raw(p.name)).join(', ');
        if(sourceKeys){
          const element=unwrap(cb.body);
          const tag=ts.isJsxElement(element)?element.openingElement:element;
          const key=tag.attributes?.properties.find(p=>p.name?.text==='key')?.initializer?.expression;
          requirePopup(key,'keyed list '+list);
          return '{#each '+list+' as '+item+' ('+value(key)+')}'+render(element,{key:value(key)})+'{/each}';
        }
        const key=owner==='Toast'?'label':'id';
        return '{#each '+(n.questionDotToken||n.expression.questionDotToken?'('+list+' ?? [])':list)+' as '+item+' ('+item+'.'+key+')}'+render(cb.body,{key:item+'.'+key})+'{/each}';
      }
    }
    if(!ts.isJsxSelfClosingElement(n)&&!ts.isJsxElement(n)) {
      const expr=value(n);
      if(['rows','list'].includes(expr))return '{@render '+expr+'()}';
      if(reactNodes.has(expr))return '{@render renderValue('+expr+')}';
      return '{'+expr+'}';
    }
    const el=ts.isJsxElement(n)?n.openingElement:n,tag=raw(el.tagName);
    const dom=nativeTags.has(tag),surface=tag==='MenuSurface',transparent=tag==='Fragment';
    if(!dom&&!transparent)imports.add(tag);
    const attrs=[],events=[],propSnippets=[],ownHandlers=new Map();
    let key, spread;
    for(const a of el.attributes.properties) {
      if(ts.isJsxSpreadAttribute(a)) {
        if(!dom && componentSpread.has(tag)){attrs.push('{...'+value(a.expression)+'}');continue;}
        requirePopup(dom,'spread on '+tag);
        spread='nativeControlProps('+value(a.expression)+' ?? {})';
        attrs.push('{...'+spread+'}');
        if(opts.tooltip) events.push('...'+spread);
        continue;
      }
      const id=raw(a.name);
      const snippet=attributeSnippet?.(tag,id,a,render);
      if(snippet!==undefined){propSnippets.push(snippet);continue;}
      if(id==='key'){key=prop(a);continue;}
      if(id==='ref') {
        const ref=prop(a);
        if(Object.hasOwn(componentRefs,tag)) attrs.push(componentRefs[tag]==='instance'?'bind:this={'+ref+'.current}':'ref={'+ref+'}');
        else if(callbackRefs.has(ref)||owner==='StateDot'&&ref==='syncSpinner') attrs.push('{@attach controlRef('+ref+')}');
        else if(surface)attrs.push('bind:element={'+ref+'.current}');
        else {requirePopup(dom,'ref on '+tag);attrs.push('bind:this={'+ref+'.current}');}
        continue;
      }
      if(a.initializer&&ts.isJsxExpression(a.initializer)&&containsJsx(a.initializer.expression)){
        requirePopup(!dom,'JSX native prop');
        propSnippets.push('{#snippet '+id+'()}'+render(a.initializer.expression)+'{/snippet}');continue;
      }
      // React skips onClick/onClickCapture for a secondary click (SimpleEventPlugin: button 2) and on a disabled control
      // (getListener); primaryClick (control-dom.js) applies both checks.
      const click=(dom||surface)&&(id==='onClick'||id==='onClickCapture');
      if(click)helpers.add('primaryClick');
      const v=click?'primaryClick('+prop(a)+')':prop(a);
      if(dom && tag==='iframe' && id==='sandbox'){
        requirePopup(ts.isStringLiteral(a.initializer),'static iframe sandbox');
        attrs.push('sandbox='+JSON.stringify(a.initializer.text));
        continue;
      }
      let dest=dom && tag==='iframe' && id==='srcDoc'?'srcdoc':id;
      if(dom||surface) {
        if(id.startsWith('on'))dest=id==='onFocus'&&surface?'onfocusin':id==='onFocusCapture'?'onfocusincapture':id==='onBlurCapture'?'onfocusoutcapture':id.toLowerCase();
        if(dom&&id==='className')dest='class';
        if(dom && bubblingFocus && id==='onBlur')dest='onfocusout';
        if(dom&&id==='tabIndex')dest='tabindex';
        if(dom&&nativeTags!==native&&['strokeWidth','strokeLinecap','clipPath','fillRule','clipRule'].includes(id))dest=id.replace(/[A-Z]/g,c=>'-'+c.toLowerCase());
      }
      if(id==='style'&&(dom||surface)){
        attrs.push('style={nativeControlProps({style:'+v+'}).style}');
        if(surface)attrs.push('visibility={('+v+')?.visibility}');
      } else if(dom && bubblingFocus && dest==='tabindex' && v==='-1'){
        attrs.push('tabindex="-1"');
      } else if(opts.tooltip&&(dest.startsWith('on')||dest==='aria-describedby')){
        events.push(JSON.stringify(dest)+': '+v);
      } else if(surface&&Object.hasOwn(portalCallbacks,id)){
        ownHandlers.set(id,v);
      } else attrs.push(dest+'={'+v+'}');
    }
    if(transparent) {
      requirePopup(key===opts.key,'fragment key');
      return n.children.map(child).join('');
    }
    if(opts.tooltip)attrs.push('use:attach','{...anchorEvents({'+events.join(', ')+'})}');
    if(opts.portal){
      if(surface)attrs.push('portal={true}');
      else {requirePopup(dom,'portal root');attrs.push('use:bodyPortal');}
    }
    if(surface) {
      if(owner==='Menu')attrs.push('portal={portal}');
      for(const [event,callback] of Object.entries(portalCallbacks)) {
        const own=ownHandlers.get(event);
        if(owner==='Menu')attrs.push(event.toLowerCase()+'={portal ? '+callback+' : undefined}');
        if(owner==='SubmenuPanel')attrs.push(event.toLowerCase()+'={event => { ('+(own??'undefined')+')?.(event); '+callback+'?.(event); }}');
      }
    }
    if(tag==='SubmenuPanel')attrs.push('{enterPortal}','{leavePortal}');
    let inner='';
    if(tag==='Tooltip'){
      const kids=n.children.filter(k=>!ts.isJsxText(k)||k.text.trim());
      requirePopup(kids.length===1,'tooltip anchor');
      inner='{#snippet children(attach,anchorEvents)}'+render(kids[0],{tooltip:true})+'{/snippet}';
    }else if(ts.isJsxElement(n))inner=n.children.map(child).join('');
    const node=tag==='img'&&dom?'<'+[tag,...attrs].join(' ')+' />':'<'+[tag,...attrs].join(' ')+'>'+propSnippets.join('')+inner+'</'+tag+'>';
    return key&&key!==opts.key?'{#key '+key+'}'+node+'{/key}':node;
  }
  return {render,imports,helpers};
}
