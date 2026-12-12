#!/usr/bin/env python3
# Usage: batch-mutate.py <list.json>: [[test, file, old, new, filter?], ...]; runs mutate.py for each, in order.
import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import json,subprocess,sys
for item in json.load(open(sys.argv[1])):
  r=subprocess.run(['python3',f'{FACTORY}/dsh-rust-port-checks/ui1-tmp/mutate.py',*item],capture_output=True,text=True)
  print(item[2][:70].replace('\n',' '),'=>',(r.stdout.strip() or r.stderr.strip()[-200:]),flush=True)
print('DONE',flush=True)
