#!/usr/bin/env python3
# Usage: mutate.py <test file> <file> <old> <new> [filter]: apply one mutation, run the test (180 s limit), restore.
import subprocess,sys,shutil,re,os
test,path,old,new=sys.argv[1:5]; flt=sys.argv[5] if len(sys.argv)>5 else None
src=open(path).read()
if src.count(old)!=1: print('NOT APPLIED (%d matches): %s'%(src.count(old),old[:60])); sys.exit(1)
open(path,'w').write(src.replace(old,new))
try:
  cmd=['npx','vitest','run','--config','tools/ui-test/experimental/vitest.config.mjs',test]+(['-t',flt] if flt else [])
  try: out=subprocess.run(cmd,cwd='/Volumes/Backup/dsh-rust-port',capture_output=True,text=True,timeout=int(os.environ.get('MUT_TIMEOUT','180'))).stdout
  except subprocess.TimeoutExpired as e: out=(e.stdout or b'').decode() if isinstance(e.stdout,bytes) else (e.stdout or '')
  lines=[l for l in out.splitlines() if re.match(r'\s+Tests ',l)]
  print(path.split('/')[-1]+': '+(lines[-1].strip() if lines else 'NO RESULT'))
finally: open(path,'w').write(src)
