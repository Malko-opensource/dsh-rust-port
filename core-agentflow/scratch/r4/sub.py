# Exact block replacement: sub.py FILE SPEC; SPEC holds pairs separated by lines "<<<<", "====", ">>>>".
import sys
path, spec = sys.argv[1], open(sys.argv[2]).read()
text = open(path).read()
for block in spec.split("<<<<\n")[1:]:
    old, new = block.split("====\n")
    new = new.split(">>>>\n")[0]
    n = text.count(old)
    assert n == 1, (n, old[:80])
    text = text.replace(old, new)
open(path + ".new", "w").write(text)
import os; os.replace(path + ".new", path)
print("ok", path)
