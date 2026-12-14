#!/usr/bin/env python3
"""Mutation checks for the spike tests: apply one mutant, run the tests, restore byte for byte."""
import subprocess, shutil, filecmp, os, sys
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
MUTANTS = [
    ("M1 Enter ignored while composing", "src/composer.rs",
     "        self.marked_range = None;\n        let text = self.content.trim().to_owned();",
     "        if self.marked_range.is_some() { return; }\n        let text = self.content.trim().to_owned();"),
    ("M2 runtime-context shown as user", "src/model.rs",
     '"user/message" if event["data"]["source"]["kind"] == "user" =>', '"user/message" =>'),
    ("M3 assistant stream dropped", "src/model.rs",
     '            Some("assistant-stream") => {\n                self.streamed_frames += 1;',
     '            Some("assistant-stream-off") => {\n                self.streamed_frames += 1;'),
    ("M4 no settle re-list", "src/ui.rs",
     "            this.update(cx, |this, cx| this.refresh(cx)).ok();", "            let _ = (this, cx);"),
    ("M5 preedit not marked", "src/composer.rs",
     "            self.marked_range = Some(range.start..range.start + new_text.len());",
     "            self.marked_range = None;"),
    ("M6 selection not exposed", "src/ui.rs", "                    .aria_selected(selected)\n", ""),
    ("M7 second create not held back", "src/ui.rs", "        if self.creating {\n            return;\n        }\n", ""),
    ("M8 replayed events re-added", "src/model.rs", "                    if seq <= self.cursor {", "                    if seq < self.cursor - 1000 {"),
]
if len(sys.argv) > 1:
    MUTANTS = [m for m in MUTANTS if m[0].split()[0] in sys.argv[1:]]
env = dict(os.environ, PATH=os.path.expanduser("~/.cargo/bin") + ":" + os.environ["PATH"])
for name, rel, old, new in MUTANTS:
    path = os.path.join(ROOT, rel); backup = path + ".orig"
    shutil.copy2(path, backup)
    src = open(path, encoding="utf-8").read()
    assert src.count(old) == 1, (name, src.count(old))
    open(path, "w", encoding="utf-8").write(src.replace(old, new))
    try:
        r = subprocess.run(["../integrator/cargo-q.sh", "test", "--offline", "--lib", "--test", "shell_headless"],
                           cwd=ROOT, env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        verdict = "caught" if r.returncode != 0 and "error[" not in out else ("BUILD ERROR" if "error[" in out else "SURVIVED")
        print(f"{name}: {verdict}", flush=True)
    finally:
        shutil.move(backup, path)
    assert filecmp.cmp(path, path) and open(path, encoding="utf-8").read() == src, name
print("restored")
