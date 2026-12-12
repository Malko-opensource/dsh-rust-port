import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
import subprocess, shutil, sys, os, hashlib
sha=lambda f:hashlib.sha256(open(f,'rb').read()).hexdigest()
R=f'{FACTORY}/dsh-rust-port/'
E='tools/ui-test/experimental/'
O=f'{FACTORY}/dsh-rust-port-checks/ui-review-fixes/orig/'
CFG=E+'vitest.config.mjs'
M=[
 ('M1 DetailItem keyed by label','app/src/tool/components/DetailItem.svelte',('{#each item.fields as field}','{#each item.fields as field (field.label)}'),CFG,E+'ui-tool-toolviews.test.js','positional'),
 ('M2 DetailsRow locale outside derived','app/src/tool/toolviews/DetailsRow.svelte',None,CFG,E+'ui-tool-toolviews.test.js','reformats'),
 ('M3 gallery gets no images','app/src/tool/components/ToolRow.svelte',("{images:imageBody.images, loadImage, align:'start'}","{images:[], loadImage, align:'start'}"),CFG,E+'ui-tool-toolviews.test.js','ReadImageRow'),
 ('M4 gallery gets another loader','app/src/tool/components/ToolRow.svelte',("{images:imageBody.images, loadImage, align:'start'}","{images:imageBody.images, loadImage:()=>Promise.reject(), align:'start'}"),CFG,E+'ui-tool-toolviews.test.js','ReadImageRow'),
 ('M5 review record without questions','app/src/tool/toolviews/AskQuestionRow.svelte',("record:paired === null || questions === null ? undefined : {questions, answers},","record:paired === null || questions === null ? undefined : {questions:[], answers},"),CFG,E+'ui-tool-toolviews.test.js','AskQuestionRow'),
 ('M6 Bash cwd hardcoded','app/src/tool/toolviews/BashRow.svelte',("const cwd = $derived(useSessions(list => list.byId[sessionId]?.cwd));","const cwd = $derived('/work');"),CFG,E+'ui-tool-registration.test.js','working directory'),
 ('M7 todo history source empty','app/src/tool/toolviews/todo-row.js',("hooks:{todoHistory:ctx.uiConversation.binding(sessionId).target('tool-todo-history')},","hooks:{todoHistory:{getSnapshot:()=>undefined,subscribe:()=>()=>{}}},"),CFG,E+'ui-tool-registration.test.js','working directory'),
 ('M9 ModelSelect without owner-document root','app/src/model-selection/ModelSelect.svelte',None,CFG,E+'model-selection-parity.test.js','another window'),
 ('M10 MenuView without glyph adapter','app/src/input-trigger/MenuView.svelte',None,CFG,E+'input-trigger-parity.test.js','icon'),
 ('M10b glyph adapter without strokeWidth alias','app/src/input-trigger/glyph.js',("['strokeWidth', 'stroke-width'],",""),CFG,E+'input-trigger-parity.test.js','memo'),
 ('M11 product popup highlight does not wrap','app/src/commands/popup.js',("const active = (s.active + dir + rows.length) % rows.length;","const active = Math.max(0, Math.min(rows.length - 1, s.active + dir));"),CFG,E+'commands-parity.test.js',None),
 ('M12 product model zh error text','app/src/model-selection/locales.js',("'error.sessionInUse': '当前会话已被占用","'error.sessionInUse': '当前会话已经被占用"),E+'model-selection/replay.config.mts',None,None),
 ('M13 product command zh label','app/src/commands/locales.js',("'label.goal': '目标',","'label.goal': '目标X',"),E+'commands/replay.config.mts',None,None),
 ('M14 product SkillRow CSS declaration','app/src/ported/packages/client/ui-skill/src/client/SkillRow.module.css',(".card {\n  display: flex;\n  flex-direction: column;",".card {\n  display: flex;\n  flex-direction: row;"),CFG,E+'ui2-package-styles.test.js',None),
 ('M15 product permission controller writes another preset','app/src/client-modules/packages/client/ui-permission-presets/src/client/settings-store.js',("[{ op: 'set', path: ['defaultPreset'], value: preset }]","[{ op: 'set', path: ['defaultPreset'], value: 'danger-full-access' }]"),CFG,E+'permission-presets.test.js','PermissionRow'),
]
M+=[
 ('G1a arity decides React glyphs','app/src/input-trigger/glyph.js',("  return svelteGlyphs.has(icon) ? 'svelte' : 'element';","  return svelteGlyphs.has(icon) || icon.length >= 2 ? 'svelte' : 'element';"),CFG,E+'input-trigger-parity.test.js','arity'),
 ('G1b arity decides Svelte glyphs','app/src/input-trigger/glyph.js',("  if (typeof icon === 'string') return 'token';\n","  if (typeof icon === 'string') return 'token';\n  if (typeof icon === 'function' && icon.length <= 1) return 'element';\n"),CFG,E+'input-trigger-parity.test.js','arity'),
 ('G2 rejection not reported','app/src/input-trigger/glyph.js',("      (seat.ownerDocument.defaultView?.reportError ?? globalThis.reportError)?.(error);\n",""),CFG,E+'input-trigger-parity.test.js','loudly'),
 ('G3 focusable not booleanish','app/src/input-trigger/glyph.js',("'externalResourcesRequired',\n  'focusable', 'preserveAlpha'","'externalResourcesRequired',\n  'preserveAlpha'"),CFG,E+'input-trigger-parity.test.js','react-dom'),
 ('G4 no MathML namespace','app/src/input-trigger/glyph.js',("  if (parent === HTML_NS) return type === 'svg' ? SVG_NS : type === 'math' ? MATH_NS : HTML_NS;","  if (parent === HTML_NS) return type === 'svg' ? SVG_NS : HTML_NS;"),CFG,E+'input-trigger-parity.test.js','react-dom'),
 ('G5 URLs not sanitized','app/src/input-trigger/glyph.js',("const sanitizeURL = url => JAVASCRIPT_PROTOCOL.test('' + url) ? BLOCKED_URL : url;","const sanitizeURL = url => url;"),CFG,E+'input-trigger-parity.test.js','react-dom'),
 ('G6 permission glyph untagged','app/src/commands/presentation.js',("hostFace('permission', svelteGlyph(PermissionIconFullAccessRegular)),","hostFace('permission', PermissionIconFullAccessRegular),"),CFG,E+'input-trigger-parity.test.js','arity'),
 ('L1 product command zh label (registered locale)','app/src/commands/locales.js',("'label.goal': '目标',","'label.goal': '目标X',"),CFG,E+'ui2-package-locales.test.js',None),
 ('L2 product permission confirmation text (replay)','app/src/ported/packages/client/ui-permission-presets/src/client/locales.ts',("'confirm.description': 'Full access reduces confirmation steps","'confirm.description': 'Full access removes confirmation steps"),E+'permission-presets/replay.config.mts',None,None),
]
only=sys.argv[1:]
for name,path,rep,cfg,test,flt in M:
    if only and name.split()[0] not in only: continue
    f=R+path; keep=f+'.mutkeep'
    before=sha(f); shutil.copy2(f,keep)
    if rep is None:
        base=os.path.basename(path)
        shutil.copy2(O+base+'.orig' if os.path.exists(O+base+'.orig') else O+base+'.orig-ui3',f)
    else:
        s=open(f,encoding='utf8').read(); assert s.count(rep[0])==1,(name,'pattern count',s.count(rep[0])); open(f,'w',encoding='utf8').write(s.replace(rep[0],rep[1]))
    cmd=['perl','-e','alarm 900; exec @ARGV','npx','vitest','run','--config',cfg]+([test] if test else [])+(['-t',flt] if flt else [])+(['--maxWorkers=2'] if 'replay' in cfg else [])
    out=subprocess.run(cmd,cwd=R,capture_output=True,text=True).stdout
    tests=[l.strip() for l in out.splitlines() if 'Tests ' in l]
    shutil.copy2(keep,f); os.remove(keep)
    print(name,'|',tests[-1] if tests else 'NO SUMMARY','| restored byte-identical' if sha(f)==before else '| RESTORE MISMATCH',flush=True)
