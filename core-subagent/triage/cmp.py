#!/usr/bin/env python3
"""Compare a scenario's recorded parent/child logs with a run's (types and short data)."""
import json, sys, os, glob, difflib
scen = sys.argv[1]
H = os.path.expanduser('~/factory/dsh-rust-port-checks/core-subagent/triage/homes')
O = os.path.expanduser('~/factory/dsh-rust-port-checks/original-841f76d/snapshots/sdk')
home = sorted(glob.glob(f'{H}/sdk-snapshot-{scen}-*.dsh'))[-1]
def rows(path):
    out = []
    for line in open(path):
        e = json.loads(line)
        if 'type' not in e or e.get('type') == 'session':
            out.append('HEADER ' + json.dumps({k: e.get(k) for k in ('parentSession','origin','delegationDepth','isSeeded') if k in e}))
            continue
        d = json.dumps(e.get('data'), sort_keys=True)
        out.append(f"{e['type']} {d[:int(os.environ.get('W', '140'))]}")
    return out
runs = glob.glob(f'{home}/sessions/*/*/session.v4.jsonl')
parent = [r for r in runs if '/fixture-root-session/' in r]
children = [r for r in runs if r not in parent]
pairs = [(f'{O}/{scen}/session.v4.jsonl', parent[0] if parent else None)]
for i, c in enumerate(sorted(children, key=os.path.getmtime)):
    pairs.append((f'{O}/{scen}/session.{i+1}.v4.jsonl', c))
for exp, act in pairs:
    print('=====', os.path.basename(exp), '<->', act and act.split('/')[-2])
    if not act or not os.path.exists(exp):
        print('missing', exp, act); continue
    for l in difflib.unified_diff(rows(exp), rows(act), 'expected', 'actual', n=int(os.environ.get('N', '2')), lineterm=''):
        print(l[:400])
