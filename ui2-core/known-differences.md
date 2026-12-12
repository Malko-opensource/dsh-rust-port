# ui2-core known differences and host decisions

## Host answers (integrator, relayed from the host worker, 2026-12-12)
1. Session -> workspace: the original has NO endpoint for it. It takes the FIRST workspace whose `sessionIds`
   contain the id (original packages/client/ui-workspace/src/client/tree.ts:545). Product rule: carry the workspace
   from the creating parent, or derive it the same way from workspace/follow data. Do not ask for an endpoint.
2. Side and subagent children open through session/page + session/follow with the original address shapes,
   NOT through the desktop lease API open_session_history (which stays unchanged for the main path):
   - side child: {kind:'session'};
   - subagent child: {kind:'subagent', parentSessionId, childSessionId, mode};
   - a subagent child addressed as {kind:'session'} gets session/agent-busy, as in the original.
   The live assistant stream for children is being scoped on the host side.
   Status: to be wired AFTER the Codex ui2f result; until then children keep the current path (known difference).
3. Live assistant stream for children: no extra endpoint. It is session/follow with `assistantStream: true`; the
   opening snapshot carries an `assistantStream` baseline, then `{type:'assistant-stream', frame}` increments follow
   (original packages/api/session-controller/src/types.ts:486-565, src/web/controller.ts:38-57).
   When children are wired through session/follow (after ui2f), pass that flag and drive the live assistant row from
   it. This may also replace the fabricated live-row node listed as a known difference in the ui2e round.
