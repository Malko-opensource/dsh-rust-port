import json,sys
d=json.load(open('/Volumes/Backup/dsh-rust-port/inventory/all-files.json'))['files']
for prefix in sys.argv[1:]:
    for f in d:
        if f['path'].startswith(prefix) and f['path'].endswith('.ts') and '/tests/' not in f['path'] and '.test.' not in f['path'] and '.spec.' not in f['path']:
            t=[x.replace('runtime/src/','') for x in f.get('targets',[]) if x.startswith('runtime/')]
            print(f['path'], f.get('status'), t)
