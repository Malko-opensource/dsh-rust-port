import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import json
P=f'{FACTORY}/dsh-rust-port/app/src/experimental/ui-open-in-app/'
T='tools/ui-test/experimental/'
c=T+'client-ui-open-in-app-controls.test.js'; m=T+'client-ui-open-in-app-menus.test.js'; p=T+'client-ui-open-in-app-plugin.test.js'; d=T+'client-ui-open-in-app-toast-devices.test.js'
M=[
 [c,P+'file-applications.js','if (retained.users === 0) {','if (retained.users === 1) {'],
 [c,P+'file-applications.js','if (initial) retained.refresh();','retained.refresh();'],
 [c,P+'open-target-gesture.js','if (inFlight) return;','void inFlight;'],
 [c,P+'OpenTargetButton.svelte',"? props.applications.find(app => app.id === props.defaultId) ?? props.applications[0]","? props.applications.find(app => app.id === props.defaultId)"],
 [c,P+'OpenTargetButton.svelte',"if (preferred !== undefined && preferred.id !== props.defaultId) { run({ kind: 'application', id: preferred.id }); return; }",""],
 [c,P+'OpenTargetButton.svelte',"if (!menuOpen) props.refresh?.();",""],
 [c,P+'OpenTargetButton.svelte',"props.applications.length + (props.kind === 'file' ? 1 : 0) > 1","props.applications.length > 1"],
 [c,P+'OpenInAppAction.svelte',"if (outcome.kind === 'opened' && gesture.kind === 'application') props.choose(id);","if (gesture.kind === 'application') props.choose(id);"],
 [c,P+'FileOpenTarget.svelte',"if (desktop === null) void loadDesktop();","void loadDesktop;"],
 [c,P+'FileOpenTarget.svelte',"prominent={props.empty === true}","prominent={false}"],
 [c,P+'file-route.js',"if (!response.ok) return null;",""],
 [c,P+'OpenInAppToast.svelte',"toast.failure === 'revealError' ? 'path.revealError' : 'path.openError'","'path.openError'"],
 [d,P+'open-toast.js',"if (outcome.kind !== 'failed' && !isMobileDevice()) return;","if (outcome.kind !== 'failed' && isMobileDevice()) return;"],
 [m,P+'context-menus.js',"const FIRST_ANSWER_WAIT_MS = 300","const FIRST_ANSWER_WAIT_MS = 0"],
 [m,P+'context-menus.js',"report(outcome.kind === 'failed' ? { kind: 'failed', failure: 'revealError' } : outcome)","report(outcome)"],
 [m,P+'context-menus.js',"disabled: ctx.sidebarRightTabs.get('browser') === undefined,","disabled: false,"],
 [m,P+'context-menus.js',"if (applications === current) return","if (applications !== current) return"],
 [m,P+'context-menus.js',"id: 'open-in-app.image', target: 'image', order: 200,","id: 'open-in-app.image', target: 'image', order: 100,"],
 [p,P+'register.js',"'web:macos': { code: 'KeyO', modifiers: ['primary', 'shift'] },","'web:macos': { code: 'KeyO', modifiers: ['primary', 'alt'] },"],
 [p,P+'register.js',"if (ctx.layout.panelInfo.getSnapshot().activePanelId !== null) return undefined;",""],
 [p,P+'register.js',"name: 'deliverables.review.file.actions', id: 'open-in-app', locale: NS, inject: routeInjected,\n  }, FileRouteAction));","name: 'deliverables.review.file.actions', id: 'open-in-app', locale: NS, inject: routeInjected,\n  }, OpenPathAction));"],
 [p,P+'ContextMenuApplicationIcon.svelte',"onerror={() => { failedSource = icon.src; }}",""],
]
json.dump(M,open(f'{FACTORY}/dsh-rust-port-checks/ui1-tmp/oia-mut.json','w'))
for x in M:
    n=open(x[1]).read().count(x[2])
    if n!=1: print('BAD',x[1].split('/')[-1],x[2][:50],n)
print(len(M))
