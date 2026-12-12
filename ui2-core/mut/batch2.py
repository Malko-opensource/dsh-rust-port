# Mutations for the ui2lex round: (file, old, new, test, filter). Run one at a time through run.py.
import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import subprocess, sys
P=f'{FACTORY}/dsh-rust-port/app/src/composer/'
T='tools/ui-test/experimental/'
M=f'{FACTORY}/dsh-rust-port-checks/ui2-core/mut/'
muts=[
 ('hint', P+'SessionComposer.svelte', "return translated !== key ? translated : claim.hint;", "return null;", T+'ui2-core-claims.test.js', 'ghost text'),
 ('placeholder-seat', P+'SessionComposer.svelte', "placeholderSessionId={editable && !canSteerQueue ? sessionId : undefined}", "placeholderSessionId={sessionId}", T+'ui2-core-registration.test.js', 'placeholder chain'),
 ('paste-router', P+'SessionComposer.svelte', "return registerFileIntake({card, occurrence, accepts:() => canAttach,", "return registerFileIntake({card, occurrence, accepts:() => false,", T+'ui2-core-claims.test.js', 'paste router'),
 ('path-chip', P+'conversation-session.js', "if (path === '' || (!directory && IMAGE_MEDIA_TYPES.includes(file.type))) {", "if (true) {", T+'ui2-core-claims.test.js', 'desktop path drop'),
 ('continuable-images', P+'SessionComposer.svelte', "if (continuable && files.some(", "if (false && files.some(", T+'ui2-core-drafts.test.js', 'continuable subagent'),
 ('image-count', P+'SessionComposer.svelte', "if (imageAttachments.length + images.length > imageLimits.maxImagesPerMessage) {", "if (false) {", T+'ui2-core-drafts.test.js', 'projected limit'),
 ('image-total', P+'SessionComposer.svelte', "if (total > imageLimits.maxMessageImageBytes) return", "if (false) return", T+'ui2-core-drafts.test.js', 'projected limit'),
 ('card-scrollport', P+'SessionComposer.svelte', "    if (scrollElement?.contains(target)) return;\n", "", T+'ui2-core-drafts.test.js', 'empty space'),
 ('card-focus', P+'SessionComposer.svelte', "    event.preventDefault();\n    if (document.activeElement !== editor.getRootElement()) focusDraftEditor(editor, revealSelection);\n  }\n  // InputBar.tsx:320", "  }\n  // InputBar.tsx:320", T+'ui2-core-drafts.test.js', 'empty space'),
 ('rebind', P+'conversation-session.js', "    slot.generation.set(slot.generation.value + 1);\n    return retained;", "    return retained;", T+'ui2-core-claims.test.js', 'replacement shell'),
 ('hold', P+'conversation-session.js', "held = {session:target.session, reference:target.retain()};", "held = {session:target.session, reference:undefined};", T+'ui2-core-claims.test.js', 'draft reference'),
 ('hold-release', P+'conversation-session.js', "    if (!needed) { releaseHold(); return; }", "    if (!needed) { return; }", T+'ui2-core-claims.test.js', 'draft reference'),
 ('late-clear', P+'conversation-session.js', "if (signal.aborted) clearAcceptedDraft(draft, sessionId, sent);", "", T+'ui2-core-claims.test.js', 'accepted after'),
 ('late-pool', P+'draft-pool.js', "        if (disposed) return {accepted:false};\n        if (result === undefined) {", "        if (disposed || controller.signal.aborted) return {accepted:false};\n        if (result === undefined) {", T+'ui2-core-claims.test.js', 'accepted after'),
 ('dispose-unregister', P+'conversation-session.js', "    stopDisposal();\n", "", T+'ui2-core-claims.test.js', 'no longer listens'),
 ('analytics', P+'conversation-session.js', "if (root !== undefined) reportMessageSubmission(root, submission);", "", T+'ui2-core-claims.test.js', 'product analytics'),
 ('meter-breakdown', P+'ContextMeter.svelte', "width:percent * breakdown[row.key] / total}", "width:percent}", T+'ui2-core-context-meter.test.js', ''),
 ('editable-false', P+'input/editor/ComposerContentEditable.svelte', "contenteditable={editor && editable ? 'true' : 'false'}", "contenteditable={editor ? (editable ? 'true' : 'false') : undefined}", T+'ui2-core-drafts.test.js', ''),
]
only=set(sys.argv[1:])
for name,f,old,new,test,flt in muts:
    if only and name not in only: continue
    import os
    ref=M+os.path.basename(f)+'.ref2'
    r=subprocess.run(['python3',M+'run.py',f,old.encode('unicode_escape').decode(),new.encode('unicode_escape').decode(),test,flt,ref],capture_output=True,text=True)
    print(name,'|',' '.join((r.stdout+r.stderr).split())[:220],flush=True)
