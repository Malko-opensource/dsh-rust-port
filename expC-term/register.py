"""Insert `pub mod <name>;` lines into the sorted run of `pub mod` lines of a mod.rs, if missing."""
import re, sys
path, names = sys.argv[1], sys.argv[2:]
lines = open(path).read().split('\n')
idx = [i for i, l in enumerate(lines) if re.fullmatch(r'pub mod \w+;', l)]
for name in names:
    line = f'pub mod {name};'
    if line in lines:
        continue
    idx = [i for i, l in enumerate(lines) if re.fullmatch(r'pub mod \w+;', l)]
    at = next((i for i in idx if lines[i] > line), idx[-1] + 1)
    lines.insert(at, line)
open(path, 'w').write('\n'.join(lines))
