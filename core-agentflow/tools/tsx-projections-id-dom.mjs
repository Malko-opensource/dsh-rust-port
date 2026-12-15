// Differential comparisons retain the author's prefix/suffix and the relation
// between every declaration and reference. Only verified opaque hook tokens
// from the two pinned renderers are assigned comparable names.
export function projectionIdNormalizer(framework,patterns=[]){
  const tokens=new Map();
  const generated=framework==='React'?/^_[rR]_[\da-v]+(?:H[\da-v]+)?_$/:/^[cs]\d+$/;
  return root=>{
    if(!patterns.length)return root;
    const copy=root.cloneNode(true),nodes=[copy,...copy.querySelectorAll('*')],declared=new Map();
    for(const node of nodes){
      const id=node.getAttribute('id');
      if(!id)continue;
      for(const [before,after] of patterns){
        if(!id.startsWith(before)||!id.endsWith(after))continue;
        const token=id.slice(before.length,id.length-after.length);
        if(!generated.test(token))continue;
        if(!tokens.has(token))tokens.set(token,'@instance'+tokens.size+'@');
        declared.set(id,before+tokens.get(token)+after);
      }
    }
    for(const node of nodes)for(const attr of [...node.attributes]){
      const {name,value}=attr;
      if(name==='id'&&declared.has(value))node.setAttribute(name,declared.get(value));
      if(['aria-labelledby','aria-describedby','for'].includes(name))node.setAttribute(name,value.replace(/\S+/g,v=>declared.get(v)??v));
      if(name==='href'&&value.startsWith('#')&&declared.has(value.slice(1)))node.setAttribute(name,'#'+declared.get(value.slice(1)));
      if(['fill','stroke','clip-path','mask','filter'].includes(name)){
        const match=/^url\(#([^)]*)\)$/.exec(value);
        if(match&&declared.has(match[1]))node.setAttribute(name,'url(#'+declared.get(match[1])+')');
      }
    }
    return copy;
  };
}
