import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
O="../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/src/client/"
T="../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-open-in-app/tests/"
P="../../../app/src/experimental/ui-open-in-app/"
MODS=['OpenTargetButton.tsx','OpenInAppAction.tsx','OpenPathAction.tsx','OpenPathEmptyAction.tsx','FileRouteAction.tsx','file-applications.ts','open-toast.tsx','context-menus.tsx','index.ts','controller.ts','open-path.ts','session-open-with.ts','outcome.ts','applications.ts','locales.ts']
REGISTERED=['OpenInAppToast.svelte','OpenInAppAction.svelte','OpenPathAction.svelte','OpenPathEmptyAction.svelte','FileRouteAction.svelte','ContextMenuApplicationIcon.svelte']
def gen(name,title,specs,reach,plugin=False):
    L=[f"// Port check of ui-open-in-app {title}: the original package's specs run unchanged, each original module they reach",
       "// replaced by its port (open-in-app-swap.js), the ported CSS module mapped to the original stylesheet.",
       f"// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/{name}",
       f"// Baseline (the original modules): OPEN_IN_APP_ORIGINAL=1 npx vitest run --config ... {name}",
       "import {describe,expect,test,vi} from 'vitest';"]
    for m in MODS: L.append(f"vi.mock('{O}{m}',importOriginal=>import('./open-in-app-swap.js').then(m=>m.swap('{m}',importOriginal)));")
    if plugin:
        L.append("// The entry registers the same bridged components the spec imports and compares with.")
        for f in REGISTERED: L.append(f"vi.mock('{P}{f}',importOriginal=>import('./open-in-app-swap.js').then(m=>m.registered('{f}',importOriginal)));")
    L.append("vi.mock('../../../app/src/ported/packages/client/ui-open-in-app/src/client/OpenTargetButton.module.css',()=>import('./open-in-app-swap.js').then(m=>m.originalCss('OpenTargetButton.module.css')));")
    L.append("vi.mock('../../../app/src/ported/packages/client/ui-primitives/src/client/focus.ts',importOriginal=>import('./open-in-app-swap.js').then(m=>m.focus(importOriginal)));")
    L.append("vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./open-in-app-swap.js').then(m=>m.testing(importOriginal)));")
    L.append("const baseline=process.env.OPEN_IN_APP_ORIGINAL==='1';")
    L.append("test('the specs reach the ports',async()=>{")
    for mod,exp in reach: L.append(f"  expect((await import('{O}{mod}')).{exp}===(await vi.importActual('{O}{mod}')).{exp}).toBe(baseline);")
    L.append("});")
    L.append("const specs=import.meta.glob([")
    for s in specs: L.append(f"  '{T}{s}',")
    L.append("]);")
    L.append("for(const [path,load] of Object.entries(specs)) describe(path.split('/').pop(),async()=>{await load();});")
    open(f"{FACTORY}/dsh-rust-port/tools/ui-test/experimental/{name}","w").write("\n".join(L)+"\n")
gen("client-ui-open-in-app-controls.test.js","opening controls and toast",
 ['file-applications.client.spec.tsx','file-route-action.client.spec.tsx','open-in-app-action.client.spec.tsx','open-path-action.client.spec.tsx','open-toast.client.spec.tsx'],
 [('OpenTargetButton.tsx','OpenTargetButton'),('OpenInAppAction.tsx','OpenInAppAction'),('OpenPathAction.tsx','OpenPathAction'),('FileRouteAction.tsx','FileRouteAction'),('file-applications.ts','useFileApplications'),('open-toast.tsx','OpenInAppToast')])
gen("client-ui-open-in-app-menus.test.js","context menus and controllers",
 ['context-menus.client.spec.ts','context-menu-actions.client.spec.ts','controller.client.spec.ts','open-path.client.spec.ts','session-open-with.client.spec.ts'],
 [('context-menus.tsx','registerContextMenus'),('controller.ts','OpenInAppController')])
gen("client-ui-open-in-app-plugin.test.js","plugin entry",
 ['browser-plugin.client.spec.ts'],
 [('index.ts','apply'),('open-toast.tsx','OpenInAppToast')],plugin=True)
