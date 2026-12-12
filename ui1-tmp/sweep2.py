import os,re,sys
P='/Volumes/Backup/dsh-rust-port/app/src'
pkgs=open('/Volumes/Backup/dsh-rust-port-checks/ui1-tmp/pkgs.txt').read().split()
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
