import sys
p='/Volumes/Backup/dsh-rust-port/runtime/src/experimental/mod.rs'
lines=open(p).read().split('\n')
hdr=[l for l in lines if l.strip() and not l.startswith('pub mod ')]
mods=set(l for l in lines if l.startswith('pub mod '))
for m in sys.argv[1:]: mods.add(f'pub mod {m};')
open(p,'w').write('\n'.join(hdr)+'\n\n'+'\n'.join(sorted(mods))+'\n')
