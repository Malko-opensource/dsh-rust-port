# Branch-only edits of port-ci.yml for ci/winrest: Windows only, runtime lib + desktop-core; desktop and gpui-spike off.
import sys
p=sys.argv[1]
s=open(p).read()
def rep(old,new):
    global s
    assert s.count(old)==1, old
    s=s.replace(old,new,1)
rep("""          - os: ubuntu-latest
            timeout: 45
""","")
rep("""      - name: desktop check and tests
        if: ${{ !cancelled() }}""","""      - name: desktop check and tests
        if: ${{ false }}""")
rep("""      - name: gpui-spike release build
        if: ${{ !cancelled() && hashFiles('dsh-rust-port-checks/gpui-spike/Cargo.toml') != '' }}""","""      - name: gpui-spike release build
        if: ${{ false }}""")
open(p,'w').write(s)
