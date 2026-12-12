import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import sys
p=f'{FACTORY}/dsh-rust-port/runtime/src/experimental/mod.rs'
lines=open(p).read().split('\n')
hdr=[l for l in lines if l.strip() and not l.startswith('pub mod ')]
mods=set(l for l in lines if l.startswith('pub mod '))
for m in sys.argv[1:]: mods.add(f'pub mod {m};')
open(p,'w').write('\n'.join(hdr)+'\n\n'+'\n'.join(sorted(mods))+'\n')
