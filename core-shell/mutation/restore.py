import os, shutil
D='/Volumes/Backup/dsh-rust-port-checks/core-shell/runtime/src/plugins/shell/'
B='/Volumes/Backup/dsh-rust-port-checks/core-shell/mutation/backup/'
for f in os.listdir(B):
    shutil.copy(B+f, D+f); os.remove(B+f)
print('restored')
