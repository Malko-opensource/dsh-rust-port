import re,sys
t=open(sys.argv[1]).read()
t=re.sub(r'\x1b\[[0-9;]*m','',t)
parts=t.split('⎯⎯⎯⎯⎯⎯⎯ Failed Tests')[-1]
blocks=re.split(r'\n(?= FAIL )',parts)
for b in blocks[1:]:
    lines=b.split('\n')
    names=[l.split(' > ')[-1] for l in lines if l.startswith(' FAIL ')]
    err=next((l for l in lines if re.match(r'^(Error|AssertionError|TypeError|Testing|Reference)',l)),'')
    loc=next((l.strip() for l in lines if 'changes-tab.client.spec.tsx:' in l or 'extension-api' in l and '.tsx:' in l),'')
    print('* '+' | '.join(n[:70] for n in names)); print('   ',err[:200]); print('   ',loc[-60:])
