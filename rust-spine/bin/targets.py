import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import json,sys
d=json.load(open(f'{FACTORY}/dsh-rust-port/inventory/all-files.json'))['files']
for prefix in sys.argv[1:]:
    for f in d:
        if f['path'].startswith(prefix) and f['path'].endswith('.ts') and '/tests/' not in f['path'] and '.test.' not in f['path'] and '.spec.' not in f['path']:
            t=[x.replace('runtime/src/','') for x in f.get('targets',[]) if x.startswith('runtime/')]
            print(f['path'], f.get('status'), t)
