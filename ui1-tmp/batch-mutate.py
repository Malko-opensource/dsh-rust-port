#!/usr/bin/env python3
# Usage: batch-mutate.py <list.json>: [[test, file, old, new, filter?], ...]; runs mutate.py for each, in order.
import json,subprocess,sys
for item in json.load(open(sys.argv[1])):
  r=subprocess.run(['python3','/Volumes/Backup/dsh-rust-port-checks/ui1-tmp/mutate.py',*item],capture_output=True,text=True)
  print(item[2][:70].replace('\n',' '),'=>',(r.stdout.strip() or r.stderr.strip()[-200:]),flush=True)
print('DONE',flush=True)
