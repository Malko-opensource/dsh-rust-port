// Records tool-ask-user and tool-cordis data from the pinned original (841f76d)
// for the Rust ask-cordis tests: model-facing schemas, output schemas, cards,
// isConcurrencySafe, the Host inspect directory and provider query results.
import { writeFileSync } from 'node:fs'
import { it } from 'vitest'
import { Context } from '../../original-841f76d/vendor/cordis/src/index.ts'
import SessionProjectionRegistry from '../../original-841f76d/packages/session/session-projection/src/index.ts'
import SystemPrompt from '../../original-841f76d/packages/core/system-prompt/src/index.ts'
import ToolRegistry, { projectToolSchema } from '../../original-841f76d/packages/core/tools/src/index.ts'
import { NativeToolRegistry } from '../../original-841f76d/packages/core/tools/src/pipeline.ts'
import UserQuestionService from '../../original-841f76d/packages/interaction/user-questions/src/index.ts'
import { CordisInspectRegistryService } from '../../original-841f76d/packages/extensions/cordis-host-runner/src/inspect-registry.ts'
import { hostInspectProviders } from '../../original-841f76d/packages/extensions/cordis-host-runner/src/inspect-providers.ts'
import { SERVICE_API, EVENT_API } from '../../original-841f76d/packages/extensions/cordis-host-runner/src/api-catalog.ts'
import * as ToolAskUser from '../../original-841f76d/packages/interaction/tool-ask-user/src/index.ts'
import * as ToolCordis from '../../original-841f76d/packages/extensions/tool-cordis/src/index.ts'

const out: Record<string, unknown> = {}

async function base() {
  const ctx = new Context()
  await ctx.plugin(SessionProjectionRegistry)
  await ctx.plugin(SystemPrompt)
  await ctx.plugin(ToolRegistry)
  ctx.tools.setRoot(new NativeToolRegistry())
  return ctx
}

function describeTool(ctx: Context, name: string, probes: unknown[]) {
  const tool = ctx.tools.get(name)!
  return {
    schema: projectToolSchema(tool, true),
    output: tool.output.schema,
    cards: probes.map(args => ({ args, card: tool.presentCall?.(args as never) ?? null })),
    concurrencySafe: probes.map(args => ({ args, safe: tool.isConcurrencySafe === undefined ? null : tool.isConcurrencySafe(args as never) })),
  }
}

async function settle(run: () => Promise<unknown>) {
  try {
    return { ok: await run() }
  } catch (error) {
    const e = error as { name?: string; code?: string; message?: string }
    return { error: { name: e.name, code: e.code ?? null, message: e.message } }
  }
}

it('records', async () => {
  const askProbes = [{}, { questions: [{ id: 'a', question: 'q' }] }]
  for (const [key, config] of [
    ['legacy', undefined], ['legacyRow', { mode: 'legacy' }], ['timed', { mode: 'timed' }],
    ['timed45', { mode: 'timed', timeout: 45 }], ['timedForever', { mode: 'timed', timeout: -1 }],
  ] as const) {
    const ctx = await base()
    await ctx.plugin(UserQuestionService)
    ToolAskUser.apply(ctx, config as never)
    out[`ask_${key}`] = describeTool(ctx, 'ask_user_question', askProbes)
    await ctx.fiber.dispose()
  }
  const configErrors: unknown[] = []
  for (const config of [{ mode: 'timed', timeout: 0 }, { mode: 'timed', timeout: 1.5 }, { mode: 'other' }, { timeout: 2_147_484 }, { timeout: 2_147_483 }]) {
    try {
      ToolAskUser.Config(config as never)
      configErrors.push({ config, ok: true })
    } catch (error) {
      configErrors.push({ config, ok: false, message: (error as Error).message })
    }
  }
  out.ask_config = configErrors

  const ctx = await base()
  await ctx.plugin(CordisInspectRegistryService, 10_000)
  for (const provider of hostInspectProviders(ctx)) ctx.effect(() => ctx.cordisInspect.register(provider))
  await ctx.plugin(ToolCordis)
  out.cordis = describeTool(ctx, 'cordis_inspect', [
    {}, { query: { platform: 'host', provider: 'Service', method: 'listService' } },
    { query: { platform: 'client', provider: 'Tool', method: 'listTools', input: { a: 1 } } },
    { query: {} }, { query: null }, { query: { platform: 'other', provider: 'S', method: 'm' } },
  ])
  out.directory = ctx.cordisInspect.list()
  const agent = { id: 'session-1', ctx } as never
  const signal = new AbortController().signal
  const q = (platform: string, provider: string, method: string, input?: unknown) =>
    settle(() => ctx.cordisInspect.query(platform as never, provider, method, input as never, agent, signal))
  out.queries = {
    serviceExact: await q('host', 'Service', 'listService', { service: 'tools' }),
    serviceUnknown: await q('host', 'Service', 'listService', { service: 'nope' }),
    serviceBadInput: await q('host', 'Service', 'listService', { service: 1, extra: true }),
    eventExact: await q('host', 'Event', 'listEvents', { event: 'agent/status' }),
    eventCordis: await q('host', 'Event', 'listEvents', { event: 'cordis/inspect-query' }),
    runtime: await q('host', 'Runtime', 'getVersion'),
    runtimeInput: await q('host', 'Runtime', 'getVersion', { a: 1 }),
    tools: await q('host', 'Tool', 'listTools'),
    noProvider: await q('host', 'Nope', 'x'),
    noMethod: await q('host', 'Service', 'listEvents'),
    clientNone: await q('client', 'Tool', 'listTools'),
    config: await q('host', 'Config', 'listConfigs'),
  }
  const catalog = await q('host', 'Service', 'listService') as { ok: unknown }
  const events = await q('host', 'Event', 'listEvents') as { ok: unknown }
  out.serviceCatalogText = JSON.stringify(catalog.ok)
  out.eventCatalogText = JSON.stringify(events.ok)
  out.serviceCount = SERVICE_API.length
  out.eventCount = EVENT_API.length
  const tool = ctx.tools.get('cordis_inspect')!
  out.renderDirectory = tool.output.render({}, { providers: out.directory } as never)
  out.executeDirectory = await tool.execute({}, { signal } as never)
  out.executeNoAgent = await settle(() => tool.execute({ query: { platform: 'host', provider: 'Runtime', method: 'getVersion' } }, { signal } as never))
  out.executeRuntime = await tool.execute({ query: { platform: 'host', provider: 'Runtime', method: 'getVersion' } }, { signal, agent } as never)
  await ctx.fiber.dispose()
  writeFileSync(new URL('./expected.json', import.meta.url), JSON.stringify(out, null, 2) + '\n')
})
