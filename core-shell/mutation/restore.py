import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import os, shutil
D=f'{FACTORY}/dsh-rust-port-checks/core-shell/runtime/src/plugins/shell/'
B=f'{FACTORY}/dsh-rust-port-checks/core-shell/mutation/backup/'
for f in os.listdir(B):
    shutil.copy(B+f, D+f); os.remove(B+f)
print('restored')
