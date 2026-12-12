#!/usr/bin/env python3
"""Local agent radio: an append-only bulletin with threads and @mentions (AgentRadio-style passive awareness).

Board: board.jsonl next to this file, one JSON object per line:
  {"id": int, "ts": iso, "from": name, "thread": name, "mentions": [names], "text": str}
Cursors: cursors/<name> holds the last message id that <name> has seen through `wait`.

Commands:
  radio.py post <from> <thread> <mentions|-> <text...>   mentions: comma list, "all" for everyone, "-" for none
  radio.py read [--thread T] [--last N] [--for NAME]     print messages (default: last 20)
  radio.py wait <name> [timeout_s]                         block until a message mentions <name> or "all"
                                                           (not sent by <name>) newer than its cursor; print it,
                                                           then the last 10 messages of its thread; advance the
                                                           cursor. Exit 0 on a mention, 2 on timeout.
  radio.py threads                                         list threads with message counts and last activity
"""
import fcntl, json, os, sys, time, datetime

HERE = os.path.dirname(os.path.abspath(__file__))
BOARD = os.path.join(HERE, 'board.jsonl')
LOCK = os.path.join(HERE, '.lock')
CURSORS = os.path.join(HERE, 'cursors')


def _locked(fn):
    os.makedirs(CURSORS, exist_ok=True)
    with open(LOCK, 'a+') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        try:
            return fn()
        finally:
            fcntl.flock(lock, fcntl.LOCK_UN)


def _load():
    if not os.path.exists(BOARD):
        return []
    out = []
    with open(BOARD, encoding='utf-8') as f:
        for line in f:
            line = line.strip()
            if line:
                out.append(json.loads(line))
    return out


def _fmt(m):
    to = (' → @' + ',@'.join(m['mentions'])) if m['mentions'] else ''
    return f"#{m['id']} [{m['ts']}] [{m['thread']}] {m['from']}{to}: {m['text']}"


def post(sender, thread, mentions, text):
    names = [] if mentions in ('-', '') else [n.strip().lstrip('@') for n in mentions.split(',') if n.strip()]
    def do():
        msgs = _load()
        m = {'id': (msgs[-1]['id'] + 1) if msgs else 1,
             'ts': datetime.datetime.now().strftime('%Y-%m-%d %H:%M:%S'),
             'from': sender, 'thread': thread, 'mentions': names, 'text': text}
        with open(BOARD, 'a', encoding='utf-8') as f:
            f.write(json.dumps(m, ensure_ascii=False) + '\n')
            f.flush()
            os.fsync(f.fileno())
        return m
    m = _locked(do)
    print(f"posted #{m['id']}")


def read(thread=None, last=20, who=None):
    msgs = _load()
    if thread:
        msgs = [m for m in msgs if m['thread'] == thread]
    if who:
        msgs = [m for m in msgs if who in m['mentions'] or 'all' in m['mentions'] or m['from'] == who]
    for m in msgs[-last:]:
        print(_fmt(m))


def _cursor_path(name):
    return os.path.join(CURSORS, name)


def _get_cursor(name):
    try:
        with open(_cursor_path(name)) as f:
            return int(f.read().strip() or 0)
    except FileNotFoundError:
        # A new listener starts at the current end of the board, so it isn't flooded by history.
        msgs = _load()
        cur = msgs[-1]['id'] if msgs else 0
        _set_cursor(name, cur)
        return cur


def _set_cursor(name, value):
    tmp = _cursor_path(name) + '.tmp'
    with open(tmp, 'w') as f:
        f.write(str(value))
    os.replace(tmp, _cursor_path(name))


def wait(name, timeout):
    os.makedirs(CURSORS, exist_ok=True)
    deadline = time.time() + timeout
    while True:
        def check():
            cur = _get_cursor(name)
            msgs = _load()
            for m in msgs:
                if m['id'] > cur and m['from'] != name and (name in m['mentions'] or 'all' in m['mentions']):
                    _set_cursor(name, m['id'])
                    return m, msgs
            return None, msgs
        hit, msgs = _locked(check)
        if hit:
            print('MENTION ' + _fmt(hit))
            ctx = [m for m in msgs if m['thread'] == hit['thread'] and m['id'] <= hit['id']][-10:]
            print(f"--- thread [{hit['thread']}], last {len(ctx)} ---")
            for m in ctx:
                print(_fmt(m))
            return 0
        if time.time() >= deadline:
            print(f'no mention for @{name} within {timeout}s')
            return 2
        time.sleep(3)


def threads():
    stats = {}
    for m in _load():
        s = stats.setdefault(m['thread'], [0, ''])
        s[0] += 1
        s[1] = m['ts']
    for t, (n, ts) in sorted(stats.items(), key=lambda kv: kv[1][1]):
        print(f'{t}: {n} messages, last {ts}')


def main(argv):
    if len(argv) < 2:
        print(__doc__)
        return 1
    cmd = argv[1]
    if cmd == 'post' and len(argv) >= 6:
        post(argv[2], argv[3], argv[4], ' '.join(argv[5:]))
        return 0
    if cmd == 'read':
        args = argv[2:]
        opt = {'--thread': None, '--last': '20', '--for': None}
        while args:
            k = args.pop(0)
            opt[k] = args.pop(0)
        read(opt['--thread'], int(opt['--last']), opt['--for'])
        return 0
    if cmd == 'wait' and len(argv) >= 3:
        return wait(argv[2], float(argv[3]) if len(argv) > 3 else 1500)
    if cmd == 'threads':
        threads()
        return 0
    print(__doc__)
    return 1


if __name__ == '__main__':
    sys.exit(main(sys.argv))
