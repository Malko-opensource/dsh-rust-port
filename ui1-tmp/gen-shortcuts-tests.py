import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
O="../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-shortcuts/src/client/"
T="../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-shortcuts/tests/"
P="../../../app/src/experimental/ui-shortcuts/"
MODS=['Reference.tsx','Editor.tsx','Icons.tsx','index.ts','store.ts','locales.ts','feedback.ts','fixed.ts']
REG=['ShortcutReference.svelte','ShortcutsRow.svelte']
def gen(name,title,specs,reach,plugin=False):
    L=[f"// Port check of ui-shortcuts {title}: the original package's specs run unchanged, each original module they reach",
       "// replaced by its port (shortcuts-swap.js), the ported CSS module mapped to the original stylesheet.",
       f"// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/{name}",
       f"// Baseline (the original modules): SHORTCUTS_ORIGINAL=1 npx vitest run --config ... {name}",
       "import {describe,expect,test,vi} from 'vitest';"]
    for m in MODS: L.append(f"vi.mock('{O}{m}',importOriginal=>import('./shortcuts-swap.js').then(m=>m.swap('{m}',importOriginal)));")
    if plugin:
        L.append("// The entry registers the same bridged components the spec imports.")
        for f in REG: L.append(f"vi.mock('{P}{f}',importOriginal=>import('./shortcuts-swap.js').then(m=>m.registered('{f}',importOriginal)));")
    L.append("vi.mock('../../../app/src/ported/packages/client/ui-shortcuts/src/client/Reference.module.css',()=>import('./shortcuts-swap.js').then(m=>m.originalCss('Reference.module.css')));")
    L.append("vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./shortcuts-swap.js').then(m=>m.testing(importOriginal)));")
    L.append("const baseline=process.env.SHORTCUTS_ORIGINAL==='1';")
    L.append("test('the specs reach the ports',async()=>{")
    for mod,exp in reach: L.append(f"  expect((await import('{O}{mod}')).{exp}===(await vi.importActual('{O}{mod}')).{exp}).toBe(baseline);")
    L.append("});")
    L.append("const specs=import.meta.glob([")
    for s in specs: L.append(f"  '{T}{s}',")
    L.append("]);")
    L.append("for(const [path,load] of Object.entries(specs)) describe(path.split('/').pop(),async()=>{await load();});")
    open(f"{FACTORY}/dsh-rust-port/tools/ui-test/experimental/{name}","w").write("\n".join(L)+"\n")
gen("client-ui-shortcuts-reference.test.js","reference dialog and settings row",['reference.client.spec.tsx'],[('Reference.tsx','ShortcutReference'),('Reference.tsx','ShortcutsRow')])
gen("client-ui-shortcuts-editor.test.js","inline editor",['editor.client.spec.tsx'],[('Editor.tsx','ShortcutEditor')])
gen("client-ui-shortcuts-commands.test.js","plugin entry and commands",['commands.client.spec.ts'],[('index.ts','apply'),('Reference.tsx','ShortcutReference')],plugin=True)
