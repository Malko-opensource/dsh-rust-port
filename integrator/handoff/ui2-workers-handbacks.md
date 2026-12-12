# Final reports of UI2 sub-workers W1, W2, W4 (stopped session f6b43ab9, before 06:41)

## W1 ui-tool (a3778cb32a23a18d1)

W1 report: packages/client/ui-tool. The port is finished and all four kinds of test pass. No git use and no product files outside my own folders were edited.
Files (48): app/src/tool/{plugin.js (entry, for W4), index.js, ToolCallTree.svelte}, tree/ (call-phase.js, ToolCall, ToolCallBranch, ProgramCallBranch, SubCallList, CurrentSubCall), components/ (ToolRow, ToolDetails, DetailItem, ProgramCallRow, QuestionToolRow, AskQuestionCard, ExitCodeBadge), toolviews/ (13 .svelte files plus 12 registrant .js files with the original export names: BashRow/bashToolviewSample, DetailsRow/detailsToolview, FileMutationRow, OfficeRow, ReadRow, ReadImageRow, SearchRow, SourceCodeRow, TodoRow, WebRow, AskQuestionRow, readFamilyRow). Tests: tools/ui-test/experimental/ui-tool/{replay.config.mts, kit.js, RootProbe.svelte} and ui-tool-{rows,toolviews,tree,registration}.test.js. Reused after checking: client-modules ui-tool models, contract and file-menu (transpiled and compared: same); ported locale, plan-summary, ask-question-card-model, recorded-path and the 8 .module.css files (identical).
Registrations: 'conversation.chat.node' key 'tool-call', locale 'conversation', children {'tool.call.toolview': keyed/session}, inject = toolFileInject plus hooks.hostInfo (remote.$host, refreshed on 'connection/reset'). 'tool.call.toolview' entries in apply.ts order: bash, read, read_image (children 'tool.call.images' single/session), document_render/convert/recalculate, office_render/convert/recalculate, apply_patch, edit, write, grep, glob, run_code, cua_run_code, web_search, web_fetch, todo_write (+registerTodoHistory), the 42 details keys in original order, ask_user_question. All use locale 'conversation'.
Spec replay (product/original, the original React over product models): ask-question-row 62/62, assembly-surfaces 2/2, chat-ptc-subcalls 20/20, coverage-tails 4/4, details-models 29/29, details-row 49/49, diff-card 36/36, image-card 24/24, office-card 24/24, preparing-rows 30/30, read-card 31/31, search-card 32/32, source-code-row 3/3, spill-policy-terminal 20/20, terminal-card 66/66, todo-history 4/4, todo-row 18/18, tool-call-tree 15/15, tool-row-styles 10/10, tool-row 76/76, toolview-slot 16/16, toolview-type-chain 1/1, web-card 25/25. Total 597/597.
The React-rendering .tsx cases are covered by parity tests instead (original React vs Svelte, normalized DOM after each interaction), 23 tests:
- rows (10): ToolRow in every variant, state and card (diff, read, search incl. recovery, glob, web, terminal), file and target links, url, inspect, ProgramCallRow, QuestionToolRow, AskQuestionCard, ExitCodeBadge, ToolDetails/DetailItem, GenericToolCard incl. auto-review denial.
- toolviews (7): all 11 keyed views, including running, preparing, stopped, background, wait_agent, todo diff, the ask panel's reveal and review, queued answers, and the read_image gallery slot through a probe.
- tree (6): fallback vs keyed probe, Auto-denied fallback, nested and preparing sub-calls, the program call's current sub-call, the 24/20 omission row (click and Enter), and a live root update.
Registration (4 tests, on a real SlotRegistry with product locale, a UiSession over session-bench, and the composer and transcript-reasoning plugins): checks the keys, order, children and file inject; the outlets nest as chat node, then toolview, then row; the file link and the file context menu are bound to the Session; the GenericToolCard fallback works; hostInfo follows connection/reset; Session-backed data reaches the rows (bash state, todo history via uiConversation, userQuestions projection, userQuestionPanels.reveal). Result: 27/27.
Mutation (24 groups, each broken on purpose and restored byte for byte, sha256 checked): all DETECTED. Two needed extra test cases first: DetailsRow (a wait_agent timedOut case) and BashRow (an interrupted background launch). One BashRow run had to be repeated because of a vite cache race with a concurrent run.
svelte-check on app/src/tool and the ui-tool test folder: 27 files, 0 problems.
Host position you need to add: SessionTranscript.svelte:1084 and :1146 draw tool calls as <details><summary>{block.name}. Tool-call Chat nodes should instead go through renderChatNode → renderSlot('conversation.chat.node', {...nodeOwner, node, useDisclosure, useTurnData}, {entryKey:'tool-call'}), keyed, scope session, with owner props cwd, openFile, inspectCall, loadImage, useDisclosure, useTurnData (original apply.ts:38-46 and ChatNodeSeat). Until then the ui-tool rows show only in the tests.
Catalog row: ["@deepseek-ai/dsh-client-ui-tool", () => import("./tool/plugin.js")]. Inject ['slots','remote','sessions']. Sub-plugins inject ['slots','sessions'] (read family) and ['slots','uiConversation'] (todo). The ask view reads ctx.get('userQuestionPanels') as optional.
Missing product dependencies: none. Primitives, ReadBlock, extractTextContent and PartialArguments all exist.
Known differences:
1. readFamilyRow is a function returning JSX in the original (toolviews/read-family-row.tsx:40). The port's read-family-row.js:6 exports the Svelte component ReadFamilyRow under that name (props {props, card, getTriggerProps}).
2. Leading and trailing spaces such as ' → ' and ' · ' are written as {' → '} in DetailItem.svelte, because Svelte trims whitespace at element edges.
3. The parity translator is built from the original en dictionaries (kit.js). The CSS-module hash is normalized by the parity kit.


## W2 input-trigger/commands/model-selection (a76c64ca8fe694707)

W2 report. All three packages are ported and their entries written, with the original export names. svelte-check over the 3 folders reports 0 problems. Every replay count matches the original. The 6 parity and registration files pass 116/116. Every mutation failed at least one test and was restored byte-for-byte (cmp). No product file outside my folders was edited. My temporary debug test is deleted; tools/ui-test/experimental/zz-sp-debug.test.js belongs to another agent.

## ui-input-trigger
Files: app/src/input-trigger/{index,service,controller}.js, core/{detect,menu}.js, MenuView.svelte. Tests: tools/ui-test/experimental/input-trigger/{replay.config.mts,Glyph.svelte,registration-bench.js} (the bench is shared by all three packages), input-trigger-parity.test.js, input-trigger-registration.test.js.
Registration: service ctx.inputTriggers. Slot conversation.input.overlay, id 'slash-menu', order 0, locale 'slash.menu'. The test shows the item inside [data-composer-card]; driving controller.track opens the '/' menu and a pick closes it.
Replay (product/original): apply 5/5, core-detect 17/17, core-menu 30/30, service 76/76. menu-view.tsx (24 cases) is covered by parity: 19 tests, 19/19 pass.
Mutations: removing the MenuView row preventDefault failed 3 parity tests; removing rememberDismissed in the controller failed 1 service test; removing detect `prev==='/'` failed 1 core-detect test; changing the index id failed 1 apply test.
Catalog row: ["@deepseek-ai/dsh-client-ui-input-trigger", () => import("./input-trigger/index.js")]. Inject: ['sessions','locale'].

## ui-commands
Files: app/src/commands/{index,service,directory,popup,option-groups,resolution,locales,presentation}.js, PopupSelectView.svelte. Tests: commands/replay.config.mts, commands-parity.test.js, commands-registration.test.js.
Registration: service ctx.commandUi, plus the '/' source 'command' on inputTriggers. Slot conversation.input.overlay, id 'command-popup', order 1, locale 'command', placed after 'slash-menu'. The test shows the '/' menu listing the Host catalog (the built-in goal face and a third-party command); picking a contribution opens its popupSelect card in the composer card.
Replay: browser-plugin 4/4, directory 22/22, popup 27/27, service 71/71. popup-view.tsx (27 cases) is covered by parity: 25 tests, 25/25 pass.
Mutations: removing the Tab guard in the view failed 1 parity test; removing the token's trailing space in service failed 12 service tests; changing the index id failed 1 browser-plugin test; reordering the presentation 'add' list failed 1 service test.
Catalog row: ["@deepseek-ai/dsh-client-ui-commands", () => import("./commands/index.js")]. Inject: ['inputTriggers','sessions','remote','remote.commands','locale'].

## ui-model-selection
Files: app/src/model-selection/{index,service,catalog,directory,locales,provider-order}.js, ModelSelect.svelte. Tests: model-selection/{replay.config.mts,probes.js,InlinePortal,OptionsProbe,PaneProbe,LabelProbe}.svelte, model-selection-parity.test.js, model-selection-registration.test.js.
Registration: service ctx.modelDirectories, and a /model popupSelect contribution on commandUi. Slot conversation.input.model, locale 'model', with session child slots .label (single, inline), .options (list) and .pane (keyed). The registration test covers the seat:
- Without the plugin, ComposerBar's ModelPicker `<select>` fills the seat.
- With the plugin, ModelSelect fills it and the `<select>` is gone.
- The menu opens in the document portal with the catalog, and a pick calls remote.session.selectModel.
Replay: browser-plugin 32/32, catalog 4/4. model-select.tsx (61 cases) and model-menu-pane.tsx (7 cases) are covered by parity: 68/68 pass.
Mutations: removing the mousedown preventDefault failed 8 parity tests; flipping the mobile focus branch failed 14; removing the detail-pane blur guard failed 2; changing the seat locale failed 1 replay test; making modelSelectable always true failed 2; removing the catalog generation check failed 1; renaming the seat failed 1 registration test.
Catalog row: ["@deepseek-ai/dsh-client-ui-model-selection", () => import("./model-selection/index.js")]. Inject: ['commandUi','locale','sessions','slots','remote','remote.session','remote.subagents','uiResponsive'].

## For the lead
- **Composer does not drive the input trigger.** The product composer never calls InputTriggerController (track, keys, launcher). The original does this in ui-conversation input/hub.ts:178,229,351-409 and apply.ts:505-579, through the commandUi file registry at apply.ts:305. So typing '/' in the real composer opens nothing; my tests call controller.track directly. ComposerBar's useMenuLauncher also needs inputTriggers.launcher.
- **MenuSurface teardown bug.** app/src/primitives/MenuSurface.svelte:57 moves its last node (the backing) to body. A block that ends on a MenuSurface then removes every following sibling on teardown, including its own anchor, so the menu can never reopen. I put a `{''}` guard after MenuSurface in MenuView.svelte:162, PopupSelectView.svelte:185 and ModelSelect.svelte:502. The primitive should be fixed.
- **Missing product dependencies:** none. I reused grammar.js, util values, TextSearchIndex.ts, builtin.js, and the ported locales and CSS. The sessions, remote.* and uiResponsive services all exist in the product.
- **Shared bench.** registration-bench.js adds sessions.subagentAddress and using, and the renderer's useDocumentPortal root prop.

## Known differences (original vs port)
- presentation.ts:5-6 uses React icons; presentation.js:3-4 uses the Svelte icons. The commands replay swaps the IconGoal import for the service spec only.
- ModelSelect.tsx:537 opens createPortal synchronously. The product DocumentPortal mounts its children one update later, so the focus and scroll effects wait for the menu (ModelSelect.svelte:173). Portal events reach the root handlers through fromPortal (ModelSelect.svelte:420).
- The model-select iframe case ("page of another window") is replayed in the same document with a document portal, not in an iframe.
- Parity normalizes only the generated ids in the --dsh-menu- and --dsh-model- style values. In the model-save-lock case, one step does not compare focus, because jsdom's focus fixup varies between runs on both sides.

## W4 permission-presets/message-feedback/reference/skill (a67b6bf10bdacc6ff)

W4 report. All four packages are ported, tested and wired. Nothing was still waiting at the end, because the W1 and W2 entries existed. No product file outside app/src/{permission-presets,message-feedback,reference,skill} and tools/ui-test/experimental/{<pkg>/,<pkg>*.test.js} was edited. svelte-check: 10 files, 0 problems. The replay table gives product/original counts per spec file, and every replayed file matches.

**ui-permission-presets**
- Files: permission-presets/{index.js, PermissionRow.svelte, PermissionSelect.svelte}.
- Registrations: 'settings.general.group.display.item' id 'permission' order 0 locale 'settings.permission'; 'conversation.input.permission' locale 'permission.access'; commandUi.decorate 'permission' popupSelect; locale 'permission.access' and 'settings.permission'.
- Replay: browser-plugin 9/9, catalog 8/8, settings-store 7/7.
- Parity: permission-presets.test.js 13/13. The 9 permission-select cases and the 4 row cases (.tsx) run here.
- Mutations (all failed as expected, restored byte for byte): Select 1 fail, Row 3, index (order) 1.
- Registration test: 2/2. The chip in ComposerBar picks and writes `/permission workspace-write` through the Session, and the decoration options work. The row sits in the product DisplayGroup host before an order-15 sibling and saves through settings.mutate.
- Catalog row: ["@deepseek-ai/dsh-client-ui-permission-presets", () => import("./permission-presets/index.js")]. Inject: commandUi, connection, sessions, slots, locale, remote, remote.permissionPresets, remote.settings, configForms, settingsSchema.
- Missing dependency: the product `configForms` must offer describe() returning a SettingsDescribeMirror face. The test bench added it, so please confirm the real service has it.

**ui-message-feedback**
- Files: message-feedback/{index.js, MessageFeedbackActions.svelte, FeedbackRatingButtons.svelte, FeedbackDialog.svelte}.
- Registrations: 'conversation.chat.assistant-actions' id 'feedback' order 10 locale 'feedback'; 'conversation.input.overlay' id 'feedback-dialog' order 2; provides 'feedbackUi'; commandUi 'feedback' action.
- Replay: browser-plugin 15/15, controller 28/28, dialog 13/13, styles 10/10.
- Parity: message-feedback.test.js 31/31, covering feedback-dialog 10 and message-feedback-actions 21.
- Mutations (all failed as expected, restored): RatingButtons 1, Dialog 1, Actions 18, index 1.
- Registration test: 2/2. The tail item sits inside TurnTail and retracts 'msg-1'. The overlay order is slash-menu 0, command-popup 1, feedback-dialog 2, and /feedback opens the dialog in the composer card.
- Catalog row: ["@deepseek-ai/dsh-client-ui-message-feedback", () => import("./message-feedback/index.js")]. Inject: slots, remote, remote.messageFeedback, remote.sessionFeedback, locale.
- Known difference: React Modal passes the click event to onClose (FeedbackDialog.tsx:90 vs FeedbackDialog.svelte:61). This comes from the primitive, so parity does not compare dismiss arguments.

**ui-reference**
- Files: reference/{index.js, context-menu.js, FileReference.svelte, FolderReference.svelte}.
- Registrations: '@' source 'reference'; userText rules file and folder; 'conversation.user.text.node' key 'file' priority 100 locale 'reference', and 'folder' priority 100; 'contextMenu.icon' key 'reference.addToChat'; contextMenus id 'reference.file' order 300.
- Replay: browser-plugin 32/32, context-menu 17/17, path-presence 5/5, user-text-rules 4/4.
- Parity: reference.test.js 4/4, the file-reference .tsx cases.
- Mutations (all failed as expected, restored): FileReference, FolderReference, index ×2, context-menu.
- Registration test: 2 pass and 1 expected fail. The source, rules and nodes register, and a click opens the file in sidebarRight. The menu provider registers.
- Catalog row: ["@deepseek-ai/dsh-client-ui-reference", () => import("./reference/index.js")]. Inject: inputTriggers, locale, sessions, remote, remote.fileReferences, remote.sessionReferenceResolver, remote.workspaceFiles, sidebarRight, slots, uiConversation; it also injects contextMenus and conversation.
- Missing dependency 1: no product entry declares or renders 'conversation.user.text.node' or the 'conversation.user.text' Factory. Needed host position: slot 'conversation.user.text.node', kind keyed, scope session. Owner props are {node, raw, interactive}, with entryKey set to the rule id. The original is the ui-conversation UserText renderer and contract/slots.ts.
- Missing dependency 2: the composer input facade (conversation-session.js, reached through conversation.input.for) has no canInsertReferences() or addReferences(). As a result the 'Add to chat' row is dropped. The it.fails case in reference-registration.test.js flips once these are added.

**ui-skill**
- Files: skill/{index.js, SkillRow.svelte, StartedSkillRow.svelte, skill-row-model.js, SkillReference.svelte}.
- Registrations: 'tool.call.toolview' key 'skill' locale 'skill'; 'conversation.user.text.node' key 'skill' priority 100; '/' source 'skill' order 2; userText rule 'skill'.
- Replay: browser-plugin 34/34, skill-row-styles 2/2, user-text-rules 4/4.
- Parity: skill.test.js 8/8, the 7 skill-row cases plus SkillReference.
- Mutations (all failed as expected, restored): StartedSkillRow, SkillReference, model, and index ×3. The order mutation was caught only by the registration test.
- Registration test: 2/2. The row renders inside W1's tool-call node. The source order is command (none) then skill (2), with one list fetch per Session, and the text chip opens SKILL.md.
- Catalog row: ["@deepseek-ai/dsh-client-ui-skill", () => import("./skill/index.js")]. Inject: inputTriggers, sessions, slots, locale, remote, remote.skills, sidebarRight, uiConversation.
- Missing dependency: the same text-node host as ui-reference.
- Known difference: the module-private StartedSkillRow and model helpers from SkillRow.tsx:59 and :114 now live in their own files.

**Shared test files**
- Kit: permission-presets-kit.js.
- Bench: message-feedback/registration-bench.js (built on W2's registration-bench).
- Test roots: permission-presets/{DisplayGroupRoot,Sibling}.svelte and reference/TextNodeRoot.svelte.
- The test vite cache is shared, and concurrent runs once hit ENOTEMPTY. A retry passed.
