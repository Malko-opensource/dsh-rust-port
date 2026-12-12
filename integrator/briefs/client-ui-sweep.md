# Client UI sweep: client/ui-* and client/remote-connection packages without an adapter-map row

UI1, 2026-12-12. Source list: integrator/unassigned-sweep-raw.txt (36 client packages). Original: original-841f76d. Product: /Volumes/Backup/dsh-rust-port.

## How each package was judged

- Profile. Desktop = the web-app bundle roster (packages/bundle/web-app/cordis.patch.yml). Desktop and web both compose it; only telemetry, analytics, sidebar-browser and the primary-runtime row are desktop-gated. SDK = packages/bundle/sdk-app/cordis.patch.yml. That roster has only client-connection and client-file-upload, so none of the 36 packages is in the SDK profile.
- None of the 36 packages has a row in tools/adapter-map.json. Only ui-session-status has a packaged-module-catalog.js row.
- Every package has a Rust host face in runtime/src/host_faces.rs (its node half: locale and metadata). That is not the browser UI.
- Generated fragments exist under app/src for almost every package:
  - client-modules/packages/client/<pkg> holds the .ts logic transpiled to .js.
  - ported/packages/client/<pkg> holds the CSS modules and the locale .ts files.
  - projected-ui/packages/client/<pkg> holds static markup snippets and glyph .svelte files.
- These fragments carry no plugin entry and no hand port of the TSX views, and nothing outside the fragment folders imports them. The two exceptions are ModelPicker and approval, noted in the table. Fragments alone count as **not ported**.
- What a package contributes was checked against app/src outside the fragment folders:
  - the slot names it registers or injects;
  - its locale namespace and the services it provides (`reflect.provide` / `locale.register`);
  - "Port of packages/client/<pkg>" headers.
  A slot name hit only on the host (consumer) side does not count.
- "files" counts the non-.d.ts .ts/.tsx files under src. "tsx" counts the view components among them.

## Table

| package | lines | files / tsx | desktop | SDK | status | evidence | area / blocker |
|---|---:|---|---|---|---|---|---|
| ui-schedule | 8,407 | 47 / 25 | yes | no | not ported | fragments only (15 logic js, CSS+locales, glyphs) | **next: UI1 ports it** (see below) |
| ui-plugin-manager | 8,154 | 23 / 10 | yes | no | not ported | fragments + generated remote owner only | deferred (integrator) |
| ui-tool | 5,522 | 46 / 20 | yes | no | not ported | 37 logic js fragments; `tool.call.toolview` registered nowhere | UI2 (transcript tool-call tree) |
| remote-connection | 3,366 | 29 / 4 | yes | no | not ported | 17 logic js fragments + remote owner; `remoteConnection` service and `settings.remoteConnection.content` absent | settings section; not UI2 |
| ui-deliverables | 2,643 | 20 / 6 | yes | no | not ported | fragments; `chatFileMentions` and `deliverables` NS absent | transcript turnTail + right pane; UI2-adjacent |
| ui-agent-preset | 2,505 | 13 / 5 | yes | no | not ported | fragments; `settings.agentPreset` absent | hero/session header (UI2 host slots) + settings + `plugins.add.actions` (plugin-manager page) |
| ui-plugin-market | 2,203 | 7 / 2 | **no** (only experimental/plugin-market-bundle) | no | not ported | fragments | plugin-manager family, deferred |
| ui-commands | 1,849 | 11 / 1 | yes | no | not ported | 12 logic js fragments; ComposerBar only names the 'command' launcher | UI2 (composer) |
| ui-input-trigger | 1,847 | 12 / 1 | yes | no | not ported | 16 logic js fragments (all stems generated), no entry | UI2 (composer) |
| ui-model-selection | 1,702 | 9 / 1 | yes | no | **partly** | composer/ModelPicker.svelte (UI2) imports its locales; the `conversation.input.model[.label]` registration is not ported | UI2 (composer) |
| ui-open-in-app | 1,583 | 16 / 7 | yes | no | not ported | fragments; `open-in-app` NS, `workspace.openLocal` and the `open-in-app.*` menus absent | sidebar/document/files actions; not UI2 |
| ui-settings-web-search | 1,462 | 5 / 1 | yes | no | not ported | fragments | registers `plugins.item`: needs plugin-manager page |
| ui-session-panel | 1,304 | 13 / 6 | yes | no | not ported | fragments; the `conversation.session.panel.*` seats exist nowhere | session header / chat aside: UI2-adjacent; host of ui-jobs and ui-agent-team sections |
| ui-permission-presets | 1,271 | 8 / 2 | yes | no | not ported | fragments; `settings.permission` absent | UI2 (composer `conversation.input.permission`) + General settings row |
| ui-message-feedback | 1,179 | 9 / 2 | yes | no | not ported | fragments; `feedbackUi` and `feedback` NS absent | UI2 (transcript assistant actions, composer overlay) |
| ui-jobs | 1,031 | 5 / 1 | yes | no | not ported | CSS+locales only | needs ui-session-panel seats |
| ui-connector-account | 954 | 7 / 1 | yes | no | not ported | fragments + remote owner | `plugins.*` slots: needs plugin-manager page |
| ui-workflow-run | 915 | 5 / 1 | yes | no | not ported | fragments | UI2 (transcript `conversation.chat.node`) |
| ui-secret-mask | 908 | 9 / 1 | yes | no | not ported | fragments | UI2 (transcript `conversation.user.text.node`) |
| ui-agent-team | 889 | 9 / 4 | yes | no | not ported | CSS+locales+glyphs | UI2 (chat commandview, model pane) + session-panel section |
| ui-shortcuts | 880 | 9 / 3 | yes | no | not ported | fragments; `shortcuts.open` overlay absent (the `shortcuts` service in desktop-services.js is client/shortcuts, not this) | settings interaction row + shell overlay; not UI2 |
| ui-reference | 871 | 7 / 1 | yes | no | not ported | fragments; `reference.file` and `reference` NS absent | UI2 (user text node, '@' source) |
| ui-goal | 868 | 10 / 3 | yes | no | not ported | fragments | UI2 (composer `conversation.input.dock`, chat node) |
| ui-plan | 779 | 12 / 3 | yes | no | not ported | fragments; ComposerBar only seats `conversation.input.plan` | UI2 (composer, turnTail) + right pane preview |
| ui-session-status | 739 | 9 / 0 | yes | no | **ported** | catalog row → client-modules generated entry (no TSX in package) | none |
| ui-session | 674 | 3 / 1 | yes | no | **ported (UI2)** | app/src/session-scope (faithful port, spec 26/26); no catalog row (product has no `sessions` service yet) | UI2 |
| ui-approval | 649 | 7 / 3 | yes | no | **ported, not registered** | app/src/approval/{plugin.js,index.js,4 .svelte}; only experimental/cua imports index.js; no catalog row | composer takeover: UI2-adjacent; needs catalog row `["@deepseek-ai/dsh-client-ui-approval", () => import("./approval/plugin.js")]` once `uiSession`/`sessions` exist |
| ui-skill | 610 | 6 / 2 | yes | no | not ported | fragments (ReferenceChip's 'skill' appearance is a primitive, not this) | UI2 (user text node, tool view) |
| ui-creation-recommendations | 599 | 6 / 1 | yes | no | not ported | CSS+locales | needs ui-action-cards (`actionCards`) |
| ui-plugin-recommendations | 531 | 5 / 1 | yes | no | not ported | CSS+locales | needs ui-action-cards |
| ui-action-cards | 497 | 7 / 2 | yes | no | not ported | CSS+locales; `actionCards` service absent | transcript turnTail + markdown fence: UI2-adjacent |
| ui-brand-official | 458 | 7 / 2 | yes | no | not ported | CSS+locales+glyphs; `sidebar.brand.*` and `conversation.hero.frame` are seated by hosts but nothing registers them | sidebar brand + hero frame; small, not UI2 |
| ui-file-actions | 424 | 6 / 1 | yes | no | not ported (bridge only) | desktop-file-actions.js is the Desktop preload `fileActions` bridge; the client plugin (`fileActions` service, `file-actions.file/.image` menus) is absent | context menu; not UI2 |
| ui-settings-shell | 348 | 5 / 1 | yes | no | not ported | fragments | `plugins.item`: needs plugin-manager page |
| ui-settings-agent-loop | 310 | 5 / 1 | yes | no | not ported | fragments | `plugins.item`: needs plugin-manager page |
| ui-settings-session-log | 208 | 5 / 1 | yes | no | not ported | fragments | General settings data row; not UI2 |

## Summary

- **Ported:** ui-session-status, ui-session (UI2).
- **Ported but not registered:** ui-approval.
- **Partly ported:** ui-model-selection (the ModelPicker locales only).
- **Not ported:** the other 32.
- **UI2 area** (composer/transcript/conversation), left alone: ui-tool, ui-commands, ui-input-trigger, ui-model-selection, ui-permission-presets, ui-message-feedback, ui-workflow-run, ui-secret-mask, ui-reference, ui-goal, ui-plan, ui-skill, ui-agent-team, ui-session, ui-approval.
- **UI2-adjacent** (mostly turnTail/session-header seats): ui-deliverables, ui-action-cards, ui-session-panel.
- **Blocked on the deferred plugin-manager page:** ui-plugin-market, ui-settings-web-search, ui-settings-shell, ui-settings-agent-loop, ui-connector-account, and part of ui-agent-preset.
- **Free for UI1, non-UI2, desktop profile:**

  | package | lines |
  |---|---:|
  | ui-schedule | 8,407 |
  | remote-connection | 3,366 |
  | ui-open-in-app | 1,583 |
  | ui-shortcuts | 880 |
  | ui-brand-official | 458 |
  | ui-file-actions | 424 |
  | ui-settings-session-log | 208 |

  ui-jobs (1,031) and the two recommendation cards can follow once ui-session-panel and ui-action-cards have owners.

## ui-schedule: dependencies found before porting

- **tool-schedule.** schedule/tool-schedule is host-only (model tools over `ctx.schedule`). The UI never imports it and only reads `schedule_create` call/result data. Not needed for the UI.
- **Schedule vocabulary.** `@deepseek-ai/dsh-schedule/client` is types only (types.ts).
- **Remote calls.** The UI calls these over `remote.schedule`:
  - catalog, edit, run, create, deleteInactive, history, deliveryLimits;
  - the `schedule/changed` event.
- **Desktop backend.** desktop/src/schedule_history.rs routes catalog, list, view, create, run, edit, deleteInactive and history, and emits schedule/changed. **deliveryLimits was not found.** It will be reported as "needs backend schedule.deliveryLimits".
- **Imports from other UI packages.**
  - Type-only: ui-tool, ui-conversation, ui-workspace, ui-sidebar, ui-session.
  - Real values: ui-sidebar-right (tab definitions), ui-layout (MainPanelId), ui-slots, ui-primitives.
- **Slots it contributes:**
  - sidebar.right.pane.tab and .title;
  - sidebar.panellist;
  - conversation.session.header.utilities;
  - conversation.chat.turnTail;
  - sidebar.session.row.leading and .hover. **These two are seated nowhere in the product yet.**
  - main;
  - shell.overlay.
- **Needs at run time.** ui-schedule needs the `sessions` service at run time, and the product doesn't have it yet (UI2's session-controller work). The parity tests run against the original specs through the swap harness, as for forge.
