# Usage: wrap-click.py <file.svelte>...: wrap onclick={expr} on native <button> start tags as onclick={primaryClick(expr)}
# and add the control-dom import; prints the count per file.
import sys,re
def tags(s):
    i=0
    while True:
        j=s.find('<button',i)
        if j<0: return
        # walk to the end of the start tag, skipping {...} expressions
        k=j+7; depth=0; q=None
        while k<len(s):
            c=s[k]
            if q:
                if c=='\\': k+=2; continue
                if c==q: q=None
            elif c in '\'"`' and depth>0: q=c
            elif c=='{': depth+=1
            elif c=='}': depth-=1
            elif c=='>' and depth==0: break
            k+=1
        yield j,k
        i=k
for path in sys.argv[1:]:
    s=open(path).read(); n=0; out=[]; last=0
    for a,b in list(tags(s)):
        tag=s[a:b]
        m=tag.find(' onclick={')
        if m<0 or tag[m+10:].startswith('primaryClick('): continue
        st=m+10; depth=1; k=st; q=None
        while depth:
            c=tag[k]
            if q:
                if c=='\\': k+=2; continue
                if c==q: q=None
            elif c in '\'"`': q=c
            elif c=='{': depth+=1
            elif c=='}': depth-=1
            k+=1
        expr=tag[st:k-1]
        tag=tag[:st]+'primaryClick('+expr+')'+tag[k-1:]
        out.append(s[last:a]); out.append(tag); last=b; n+=1
    out.append(s[last:]); s=''.join(out)
    if n and 'primaryClick }' not in s and 'primaryClick,' not in s and ' primaryClick ' not in s:
        depth=path.count('/experimental/')
        s=s.replace('<script>\n',"<script>\n  import { primaryClick } from '../../primitives/control-dom.js';\n",1)
    open(path,'w').write(s); print(path.split('/')[-1],n)
