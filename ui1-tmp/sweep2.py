import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import os,re,sys
P=f'{FACTORY}/dsh-rust-port/app/src'
pkgs=open(f'{FACTORY}/dsh-rust-port-checks/ui1-tmp/pkgs.txt').read().split()
skip=('client-modules/','ported/','projected-ui/','client-types/','client-type-fragments/','gateway/declarations/')
texts={}
for root,ds,fs in os.walk(P):
    for f in fs:
        if f.endswith(('.js','.svelte','.ts','.mjs')) and not f.endswith('.d.ts'):
            rel=os.path.relpath(os.path.join(root,f),P)
            if rel.startswith(skip): continue
            try: texts[rel]=open(os.path.join(root,f),encoding='utf8').read()
            except: pass
for p in pkgs:
    pat=re.compile(r"packages/client/"+re.escape(p)+r"/|dsh-client-"+re.escape(p)+r"['\"]")
    hits=sorted(r for r,t in texts.items() if pat.search(t))
    # importers of fragment dirs
    pat2=re.compile(r"(client-modules|ported|projected-ui)/packages/client/"+re.escape(p)+r"/")
    imp=sorted(r for r,t in texts.items() if pat2.search(t))
    print(p,'| refs:',' '.join(hits)[:600],'| fragment-importers:',' '.join(imp)[:400])
