#!/usr/bin/env python3
# Usage: mut.py <test file> <file> <old> <new> [-t filter]: apply one mutation (bytes), run the test, restore byte for byte.
# Env: MUT_CONFIG (vitest config), MUT_TIMEOUT (s).
import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import subprocess,sys,re,os,shutil,filecmp
test,path,old,new=sys.argv[1:5]; flt=sys.argv[6] if len(sys.argv)>6 else None
src=open(path,'rb').read(); o=old.encode(); n=new.encode()
if src.count(o)!=1: print('NOT APPLIED (%d matches): %s'%(src.count(o),old[:60])); sys.exit(1)
bak=path+'.mutbak'; shutil.copyfile(path,bak)
open(path,'wb').write(src.replace(o,n))
try:
  cmd=['npx','vitest','run','--config',os.environ.get('MUT_CONFIG','tools/ui-test/experimental/vitest.config.mjs'),test]+(['-t',flt] if flt else [])
  try: out=subprocess.run(cmd,cwd=f'{FACTORY}/dsh-rust-port',capture_output=True,text=True,timeout=int(os.environ.get('MUT_TIMEOUT','400'))).stdout
  except subprocess.TimeoutExpired as e: out=(e.stdout.decode() if isinstance(e.stdout,bytes) else (e.stdout or ''))
  lines=[l for l in out.splitlines() if re.match(r'\s+Tests ',l)]
  print(os.path.basename(path)+' ['+old[:50]+']: '+(lines[-1].strip() if lines else 'NO RESULT'))
finally:
  shutil.copyfile(bak,path); ok=filecmp.cmp(bak,path,shallow=False); os.remove(bak); print('restored' if ok else 'RESTORE MISMATCH')
