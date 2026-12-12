# Mutation checks of the terminal UI port: each mutation is applied alone, its test file run, and the source restored
# byte for byte (verified with filecmp). Usage: python3 -I mutate.py [ids...]
import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import json, os, shutil, subprocess, sys, filecmp, re
ROOT=f'{FACTORY}/dsh-rust-port'; HERE=os.path.dirname(os.path.abspath(__file__))
muts=json.load(open(os.path.join(HERE,'mutations.json')))
only=set(sys.argv[1:])
out=open(os.path.join(HERE,'mutation-results.txt'),'a')
for mid,path,old,new,test in muts:
    if only and mid not in only: continue
    src=os.path.join(ROOT,path); backup=os.path.join(HERE,'mut',mid+'.orig')
    shutil.copy2(src,backup)
    text=open(src,encoding='utf-8').read()
    # A mutation is one [old, new] replacement or, with old a list, several [old, new] pairs.
    pairs=old if isinstance(old,list) else [[old,new]]
    for a,b in pairs:
        assert text.count(a)==1,(mid,'pattern count',text.count(a))
        text=text.replace(a,b)
    open(src,'w',encoding='utf-8').write(text)
    try:
        for attempt in range(3):
            # A forks worker that cannot boot within vitest's start timeout (slow external disk) is retried in a thread.
            pool=[] if attempt==0 else ['--pool=threads']
            r=subprocess.run(['node','node_modules/.bin/vitest','run','--config','tools/ui-test/experimental/vitest.config.mjs',*pool,'tools/ui-test/experimental/%s.test.js'%test],cwd=ROOT,capture_output=True,text=True)
            log=r.stdout+r.stderr
            if 'Failed to start forks worker' not in log: break
        open(os.path.join(HERE,'mut',mid+'.log'),'w').write(log)
    finally:
        shutil.copy2(backup,src)
    same=filecmp.cmp(src,backup,shallow=False)
    m=re.search(r'Tests\s+(.*)',log); summary=m.group(1).strip() if m else 'no summary'
    caught='CAUGHT' if re.search(r'\d+ failed',summary) else 'SURVIVED'
    line='%s %s %s | %s | restored byte-identical: %s'%(mid,caught,test,summary,same)
    print(line,flush=True); out.write(line+'\n'); out.flush()
