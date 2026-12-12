import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import os, re, json, subprocess, sys
O=f'{FACTORY}/dsh-rust-port-checks/original-841f76d'
P=f'{FACTORY}/dsh-rust-port'
pkgs="""ui-schedule ui-plugin-manager ui-tool remote-connection ui-deliverables ui-agent-preset ui-plugin-market ui-commands ui-input-trigger ui-model-selection ui-open-in-app ui-settings-web-search ui-session-panel ui-permission-presets ui-message-feedback ui-jobs ui-connector-account ui-workflow-run ui-secret-mask ui-agent-team ui-shortcuts ui-reference ui-goal ui-plan ui-session-status ui-session ui-approval ui-skill ui-creation-recommendations ui-plugin-recommendations ui-action-cards ui-brand-official ui-file-actions ui-settings-shell ui-settings-agent-loop ui-settings-session-log""".split()
web=open(O+'/packages/bundle/web-app/cordis.patch.yml').read()
sdk=open(O+'/packages/bundle/sdk-app/cordis.patch.yml').read()
amap=open(P+'/tools/adapter-map.json').read()
cat=open(P+'/app/src/packaged-module-catalog.js').read()
# all app/src files
allf=[]
for root,ds,fs in os.walk(P+'/app/src'):
    for f in fs: allf.append(os.path.join(root,f)[len(P)+1:])
def stem(f):
    b=os.path.basename(f)
    for ext in ['.module.css.d.ts','.module.css','.svelte.d.ts','.svelte.js','.svelte','.d.ts','.tsx','.ts','.js','.mjs','.css']:
        if b.endswith(ext): return b[:-len(ext)]
    return b
for p in pkgs:
    name='@deepseek-ai/dsh-client-'+p
    src=O+'/packages/client/'+p+'/src'
    files=[]
    for root,ds,fs in os.walk(src):
        for f in fs:
            if f.endswith(('.ts','.tsx')) and not f.endswith('.d.ts'):
                files.append(os.path.relpath(os.path.join(root,f),src))
    lines=sum(sum(1 for _ in open(os.path.join(src,f))) for f in files)
    tsx=[f for f in files if f.endswith('.tsx')]
    # where in app/src
    mine=[f for f in allf if '/packages/client/'+p+'/' in f]
    loc={}
    for f in mine:
        k=f.split('/packages/client/')[0]
        loc.setdefault(k,[]).append(f)
    gen_stems={stem(f) for f in mine if not f.endswith(('.css','.css.d.ts'))}
    covered=[f for f in files if stem(f) in gen_stems]
    tsxcov=[f for f in tsx if stem(f) in gen_stems]
    # svelte with same stem anywhere
    svel={stem(f) for f in allf if f.endswith('.svelte')}
    tsxsv=[f for f in tsx if stem(f) in svel]
    inweb = ("'"+name+"'") in web
    insdk = name in sdk
    print(json.dumps(dict(pkg=p,lines=lines,files=len(files),tsx=len(tsx),web=inweb,sdk=insdk,
      amap=amap.count('packages/client/'+p+'/'),catalog=name in cat,
      where={k:len(v) for k,v in loc.items()},
      stemcov=f"{len(covered)}/{len(files)}",tsx_generated=f"{len(tsxcov)}/{len(tsx)}",tsx_svelte_samename=tsxsv[:6])))
