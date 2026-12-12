import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import os,re
O=f'{FACTORY}/dsh-rust-port-checks/original-841f76d/packages/client'
P=f'{FACTORY}/dsh-rust-port/app/src'
pkgs=open(f'{FACTORY}/dsh-rust-port-checks/ui1-tmp/pkgs.txt').read().split()
skip=('client-modules/','ported/','projected-ui/','client-types/','client-type-fragments/','gateway/declarations/','gateway/remotes/owners/')
texts={}
for root,ds,fs in os.walk(P):
    for f in fs:
        if f.endswith(('.js','.svelte','.ts','.mjs')) and not f.endswith('.d.ts'):
            rel=os.path.relpath(os.path.join(root,f),P)
            if rel.startswith(skip) or '/experimental/' in '/'+rel: continue
            texts[rel]=open(os.path.join(root,f),encoding='utf8',errors='ignore').read()
for p in pkgs:
    src=O+'/'+p+'/src'
    keys=set()
    for root,ds,fs in os.walk(src):
        for f in fs:
            if not f.endswith(('.ts','.tsx')) or f.endswith('.d.ts'): continue
            t=open(os.path.join(root,f)).read()
            for m in re.finditer(r"(?:registerFactory|register|registerFixed|registerSection|registerPage|registerCommand)\(\{\s*(?:name|id):\s*'([^']+)'",t): keys.add(m.group(1))
            for m in re.finditer(r"slots\.inject\('([^']+)'",t): keys.add(m.group(1))
            for m in re.finditer(r"const NS = '([^']+)'",t): keys.add('NS:'+m.group(1))
            for m in re.finditer(r"(?:ctx\.provide|reflect\.provide|locale\.register)\('([^']+)'",t): keys.add('svc:'+m.group(1))
    res=[]
    for k in sorted(keys):
        lit=k.split(':',1)[1] if k.startswith(('NS:','svc:')) else k
        hit=[r for r,t in texts.items() if ("'"+lit+"'") in t or ('"'+lit+'"') in t]
        res.append(f"{k}={len(hit)}{('('+hit[0]+')') if hit else ''}")
    print(p,'::',' '.join(res)[:900])
