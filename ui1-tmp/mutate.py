#!/usr/bin/env python3
# Usage: mutate.py <test file> <file> <old> <new> [filter]: apply one mutation, run the test (180 s limit), restore.
import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import subprocess,sys,shutil,re,os
test,path,old,new=sys.argv[1:5]; flt=sys.argv[5] if len(sys.argv)>5 else None
src=open(path).read()
if src.count(old)!=1: print('NOT APPLIED (%d matches): %s'%(src.count(old),old[:60])); sys.exit(1)
open(path,'w').write(src.replace(old,new))
try:
  cmd=['npx','vitest','run','--config','tools/ui-test/experimental/vitest.config.mjs',test]+(['-t',flt] if flt else [])
  try: out=subprocess.run(cmd,cwd=f'{FACTORY}/dsh-rust-port',capture_output=True,text=True,timeout=int(os.environ.get('MUT_TIMEOUT','180'))).stdout
  except subprocess.TimeoutExpired as e: out=(e.stdout or b'').decode() if isinstance(e.stdout,bytes) else (e.stdout or '')
  lines=[l for l in out.splitlines() if re.match(r'\s+Tests ',l)]
  print(path.split('/')[-1]+': '+(lines[-1].strip() if lines else 'NO RESULT'))
finally: open(path,'w').write(src)
