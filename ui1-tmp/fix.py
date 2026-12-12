p='gen-schedule-tests.py'
s=open(p).read()
old='''    L.append("vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react\''''
new='''    L.append("vi.mock('../../../app/src/ported/packages/client/ui-primitives/src/client/focus.ts',importOriginal=>import('./schedule-swap.js').then(m=>m.focus(importOriginal)));")
''' + old
assert old in s
s=s.replace(old,new,1)
open(p,'w').write(s)
