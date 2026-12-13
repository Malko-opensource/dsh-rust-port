// Record expected data from the pinned original (841f76d) for the Rust llm_deepseek tests.
import { writeFileSync } from 'node:fs'
const O = '../../original-841f76d/packages/llm'
const { parseModelListing } = await import(`${O}/llm-deepseek/src/listing.ts`)
const { resolveListedCatalog, refuseListedModel } = await import(`${O}/llm-deepseek/src/listed-catalog.ts`)
const { resolveAdapterOptions } = await import(`${O}/llm-deepseek/src/config.ts`)
const { modelInfo, catalogModelInfo } = await import(`${O}/llm-deepseek/src/model-info.ts`)
const apiKey = await import(`${O}/llm-deepseek-api-key/src/config.ts`)
const account = await import(`${O}/llm-deepseek-account/src/config.ts`)
const { createLaunchEnvironmentSnapshot } = await import('../../original-841f76d/packages/util/launch-environment/src/index.ts')
const { resolveRetryPolicy } = await import(`${O}/llm/src/index.ts`)

const out = process.argv[2]
const err = (e: any) => ({ error: { message: e.message, code: e.code ?? null, name: e.name } })
const attempt = (f: () => any) => { try { return f() } catch (e) { return err(e) } }

// ---------------------------------------------------------------- listing
const MESSAGES = { api_capabilities: { anthropic_messages: {} } }
const LISTING = {
  object: 'list',
  data: [
    { id: 'deepseek-flash', object: 'model', owned_by: 'deepseek', name: 'DeepSeek-V4.1-Flash', context_window: 1_048_576, max_output_tokens: 393_216, input_modalities: ['text', 'image'], output_modalities: ['text'], effort: { supported_levels: ['low', 'high', 'max'], default_level: 'high' }, api_capabilities: { anthropic_messages: { system_prompt_update: 'in-history' } } },
    { id: 'deepseek-v4-pro', object: 'model', owned_by: 'deepseek', name: 'DeepSeek-V4-Pro', context_window: 1_048_576, max_output_tokens: 393_216, input_modalities: ['text'], output_modalities: ['text'], effort: { supported_levels: ['low', 'high', 'max'], default_level: 'high' }, api_capabilities: { anthropic_messages: { system_prompt_update: 'leading-only' } } },
  ],
}
const P = 'deepseek-harness'
const longest = '十'.repeat(12)
const showing = (badge: unknown) => ({ ...MESSAGES, client_metadata: { [P]: { badge } } })
const one = (row: object) => ({ data: [{ id: 'm', ...row }] })
const bodies: unknown[] = [
  LISTING, { data: [null, 1, { id: '' }, { id: 'a', name: '' }, { id: 'a' }] },
  {}, [], null, { data: {} }, { data: [] }, { data: [{ id: '' }] },
  ...[undefined, { other: { min_version: '9.0.0' } }, { [P]: {} }, { [P]: { min_version: '0.2.0-alpha.1' } }, '0.2.0', { [P]: '0.2.0' }, { [P]: { min_version: 2 } }, { [P]: { min_version: '' } }]
    .map(r => one({ ...MESSAGES, ...r === undefined ? {} : { client_requirements: r } })),
  ...[{}, { api_capabilities: { anthropic_messages: 'yes' } }, { ...MESSAGES, output_modalities: ['image'] }, { ...MESSAGES, output_modalities: 'text' }, { ...MESSAGES, input_modalities: ['audio'] }, { ...MESSAGES, input_modalities: 'text' }, { ...MESSAGES, context_window: 0 }, { ...MESSAGES, max_output_tokens: 1.5 }].map(one),
  one({ input_modalities: ['text', 'audio', 'text'], api_capabilities: { anthropic_messages: { system_prompt_update: 'future-mode' } } }),
  one(MESSAGES),
  ...['addition-only', 'in-history', 'leading-only', 'future-mode', false, 1].map(t => one({ api_capabilities: { anthropic_messages: { tool_update: t } } })),
  one({ api_capabilities: { anthropic_messages: { system_prompt_update: null, tool_update: null } } }),
  ...[{ text: '1017', tone: 'info' }, { text: '  1017 ', tone: 'success' }, { text: longest, tone: 'warning' }, { text: '👍🏽'.repeat(12) }, { text: '👨‍👩‍👧'.repeat(12) }, { text: 'Beta' }, { text: 'Beta', tone: null }, { text: 'Beta', tone: 'accent' }, { text: 'Beta', tone: 1 }, { text: { en: 'New', zh: '新', 'zh-hant': ' 新 ' }, tone: 'info' }, { text: { zh: '新', en: 'New' } }].map(b => one(showing(b))),
  ...[undefined, null, {}, { other: { badge: { text: '1017' } } }, { [P]: null }, { [P]: { other_field: 1 } }, { [P]: { badge: null } }].map(m => one({ ...MESSAGES, client_metadata: m })),
  one({ ...MESSAGES, badge: { text: '1017' }, client_requirements: { [P]: { badge: { text: '1017' } } } }),
  ...['1017', ['1017'], { [P]: '1017' }, { [P]: [] }, { [P]: { badge: '1017' } }, { [P]: { badge: ['1017'] } }].map(m => one({ ...MESSAGES, client_metadata: m })),
  ...[{ tone: 'info' }, { text: null }, { text: '   ' }, { text: `${longest}十` }, { text: 'line\nbreak' }, { text: '\nNew' }, { text: 'New Model' }, { text: 'New Model' }, { text: 'New‮' }, { text: '⁦New⁩' }, { text: '​' }, { text: '‍' }, { text: '️' }, { text: ' ­​ ' }, { text: 7 }, { text: { zh: '新' } }, { text: { en: 'New', ZH: '新' } }, { text: { en: 'New', zh: '' } }, { text: { en: 'New', zh: '​' } }, { text: { en: 1 } }].map(b => one(showing(b))),
]
const listing = bodies.map(body => ({ body: body === undefined ? null : body, result: attempt(() => parseModelListing(body)) }))

// ---------------------------------------------------------------- listed catalog
const FLASH = { id: 'deepseek-flash', name: 'DeepSeek-V4.1-Flash', context_window: 1_048_576, max_output_tokens: 393_216, input_modalities: ['text', 'image'], output_modalities: ['text'], api_capabilities: { anthropic_messages: { system_prompt_update: 'in-history' } } }
const PRO = { id: 'deepseek-v4-pro', name: 'DeepSeek-V4-Pro', context_window: 1_048_576, max_output_tokens: 393_216, input_modalities: ['text'], output_modalities: ['text'], api_capabilities: { anthropic_messages: { system_prompt_update: 'leading-only' } } }
const requires = (version: unknown) => ({ client_requirements: { [P]: { min_version: version } } })
const shows = (badge: unknown) => ({ client_metadata: { [P]: { badge } } })
const catalogCases: { rows?: object[]; overrides?: Record<string, object> }[] = [
  {}, { overrides: { 'deepseek-flash': { contextWindow: 524_288 }, 'remote-only': { contextWindow: 1 } } },
  { rows: [PRO, FLASH] },
  { rows: [{ id: 'deepseek-v4-pro', api_capabilities: { anthropic_messages: {} } }] },
  { rows: [{ id: 'deepseek-v5', api_capabilities: { anthropic_messages: {} }, ...requires('0.1.0') }] },
  { rows: [{ ...PRO, max_output_tokens: 100_000 }] },
  { rows: [{ ...FLASH, api_capabilities: { anthropic_messages: { system_prompt_update: 'leading-only' } } }] },
  ...['in-history', 'addition-only', 'leading-only'].map(t => ({ rows: [{ ...FLASH, api_capabilities: { anthropic_messages: { system_prompt_update: 'in-history', tool_update: t } } }] })),
  { rows: [{ ...FLASH, api_capabilities: { anthropic_messages: { system_prompt_update: null, tool_update: null } } }] },
  { rows: [{ ...FLASH, id: 'deepseek-v5', ...requires('0.1.0'), api_capabilities: { anthropic_messages: { tool_update: 'in-history' } } }] },
  { rows: [{ ...FLASH, input_modalities: ['text'] }] },
  ...[{ ...FLASH }, { ...FLASH, ...requires('0.2.0-alpha.1') }, { ...FLASH, ...requires('0.2.0') }, { ...FLASH, id: 'deepseek-v5' }, { ...FLASH, id: 'deepseek-v5', ...requires('0.1.0') }, { ...FLASH, id: 'deepseek-v5', ...requires('0.3.0-alpha.1') }, { ...FLASH, ...requires('soon') }, { ...FLASH, client_requirements: 'x' }, { ...FLASH, ...requires('v0.1.0') }, { ...FLASH, ...requires('0.2.0-rc.1') }, { ...FLASH, ...requires('0.2.0-rc.2') }, { ...FLASH, ...requires('0.2.0-beta') }].map(row => ({ rows: [row] })),
  { rows: [{ ...FLASH, ...requires('soon') }, { id: 'deepseek-v4-pro' }, { ...FLASH, id: 'deepseek-v5' }] },
  { rows: [{ ...FLASH, ...shows({ text: { en: 'New', zh: '新' }, tone: 'info' }) }, { ...PRO, ...shows({ text: '' }) }, { ...FLASH, id: 'deepseek-v5', ...shows({ text: { en: 'New', zh: '新' }, tone: 'info' }) }] },
  { rows: [PRO], overrides: { 'deepseek-flash': { contextWindow: 7 } } },
  { rows: [FLASH, { ...PRO, id: 'deepseek-v5', ...requires('0.1.0') }], overrides: { 'deepseek-flash': { inputModalities: ['text'] }, 'deepseek-v5': { contextWindow: 9 } } },
  { rows: [PRO], overrides: { 'deepseek-v4-pro': { imagePixelBudget: 'low' }, retired: { contextWindow: 1 } } },
  { rows: [PRO], overrides: { 'deepseek-v4-pro': { imageTargetBytes: 1 }, retired: { contextWindow: 1 } } },
]
const catalog = catalogCases.map(({ rows, overrides = {} }) => ({
  rows: rows ?? null, overrides, routeMaxTokens: 256_000, clientVersion: '0.2.0-rc.1',
  result: attempt(() => {
    const c = resolveListedCatalog({ listing: rows === undefined ? undefined : parseModelListing({ data: rows }).entries, supported: resolveAdapterOptions({}).models, overrides, routeMaxTokens: 256_000, clientVersion: '0.2.0-rc.1' })
    return { offered: c.offered, resolution: c.resolution, refusals: [...c.refusals], badges: [...c.badges], problems: c.problems, overrideErrors: c.overrideErrors }
  }),
}))
const refusals = [undefined, { kind: 'upgrade-required', requiredVersion: '9.0.0' }, { kind: 'unsupported' }]
  .map(refusal => ({ refusal: refusal ?? null, result: attempt(() => refuseListedModel('m', refusal) ?? null) }))

// ---------------------------------------------------------------- configuration
const env = (values: Record<string, string>) => createLaunchEnvironmentSnapshot([{ source: 'process', values }])
const configs: { config: object; env?: Record<string, string> }[] = [
  { config: {} }, { config: {}, env: { DEEPSEEK_BASE_URL: 'https://gateway.example/anthropic' } },
  { config: { baseURL: 'https://custom.example/x' }, env: { DEEPSEEK_BASE_URL: 'https://gateway.example/anthropic' } },
  { config: { protocol: 'openai' } }, { config: { thinking: 'disabled', reasoningEffort: 'low' } }, { config: { thinking: 'disabled' } },
  { config: { reasoningEffort: 'max', maxTokens: 1000, defaultContextWindow: 2000 } },
  { config: { defaultContextWindow: 1.5 } }, { config: { maxTokens: 0 } }, { config: { maxTokens: 9007199254740992 } },
  { config: { streamIdleTimeoutMs: 0 } }, { config: { streamIdleTimeoutMs: 2147483648 } }, { config: { streamIdleTimeoutMs: 0.5 } },
  { config: { maxRequestFilesBytes: 10, imageOffloadByteQuantum: 11 } }, { config: { maxInlineRequestImageBytes: 10, inlineImageOffloadByteQuantum: 11 } },
  { config: { maxImagesPerRequest: 10, imageOffloadCountQuantum: 11 } }, { config: { fileUploadConcurrency: 4 } }, { config: { fileUploadMaxRetries: 3 } },
  { config: { fileUploadRetryDelayMs: 0 } }, { config: { filesApiTimeoutMs: -1 } }, { config: { fileExpiresAfterSeconds: 3599 } },
  { config: { fileRefreshMarginSeconds: 604800 } }, { config: { fileQuotaCleanupBatch: 1001 } },
  { config: { baseURL: 'ftp://x.example' } }, { config: { baseURL: 'https://u:p@x.example' } }, { config: { baseURL: 'https://x.example/?q' } }, { config: { baseURL: 'https://x.example/#f' } }, { config: { baseURL: 'https://x.example/?' } },
  { config: { models: [] } }, { config: { models: [{ id: '' }] } }, { config: { models: [{ id: 'a', name: '' }] } }, { config: { models: [{ id: 'a', contextWindow: 0 }] } },
  { config: { models: [{ id: 'a', maxTokens: 1.5 }] } }, { config: { models: [{ id: 'a', inputModalities: [] }] } }, { config: { models: [{ id: 'a', inputModalities: ['audio'] }] } },
  { config: { models: [{ id: 'a', inputModalities: ['text', 'text'] }] } }, { config: { models: [{ id: 'a', imagePixelBudget: 4 }] } },
  { config: { models: [{ id: 'a', inputModalities: ['image'], imagePixelBudget: 'high' }] } }, { config: { models: [{ id: 'a', inputModalities: ['image'], imageTargetBytes: 33554433 }] } },
  { config: { models: [{ id: 'a', inputModalities: ['text', 'image'], imagePixelBudget: 'low', imageTargetBytes: 1000 }] } },
  { config: { models: [{ id: 'a', systemPromptUpdate: 'leading-only' }] } }, { config: { models: [{ id: 'a', toolUpdate: 'later' }] } },
  { config: { models: [{ id: 'a' }, { id: 'a' }] } }, { config: { models: [{ id: 'a', imageDetail: 'low' }] } }, { config: { models: [{ id: 'a', imageMaxBytes: 1 }] } },
  { config: { models: [{ id: 'v', name: 'V', description: 'd', contextWindow: 5, maxTokens: 3, inputModalities: ['text', 'image'], systemPromptUpdate: 'in-history', toolUpdate: 'in-history' }] } },
  { config: { retryPolicy: { mode: 'always', backoff: { initialDelayMs: 100, maxDelayMs: 200, jitterRatio: 0 } } } },
  { config: { retryPolicy: { mode: 'normal', maxRetries: 2, retryableCodes: ['SERVER', 'RATE_LIMIT'] } } },
  { config: { retryPolicy: { mode: 'normal', retryableCodes: [] } } },
]
const plain = (c: any) => JSON.parse(JSON.stringify(c))
const config = configs.map(({ config, env: e }) => ({ config, env: e ?? {}, result: attempt(() => plain(resolveAdapterOptions(config as never, e === undefined ? undefined : env(e)))) }))
const apiKeyConfigs: { config: object; env?: Record<string, string> }[] = [
  { config: {} }, { config: { apiKeyEnv: 'ROUTE_KEY' } }, { config: { apiKeyEnv: 'bad-ref' } }, { config: { baseURL: 'https://gateway.example/anthropic' } },
  { config: { models: [{ id: 'custom' }] } }, { config: { baseURL: 'https://api.deepseek.com/other' } }, { config: { modelsTimeoutMs: 0 } }, { config: { modelsMaxAgeMs: -1 } },
  { config: { modelsTimeoutMs: 1000, modelsMaxAgeMs: 0 } }, { config: {}, env: { DEEPSEEK_BASE_URL: 'https://gateway.example/anthropic' } },
]
const apiKeyResults = apiKeyConfigs.map(({ config, env: e }) => ({ config, env: e ?? {}, result: attempt(() => plain(apiKey.resolveAdapterOptions(config as never, e === undefined ? undefined : env(e)))) }))
const accountConfigs: { config: object; env?: Record<string, string> }[] = [
  { config: {} }, { config: { models: [] } }, { config: { modelOverrides: { 'deepseek-flash': { contextWindow: 7, inputModalities: [] } } } },
  { config: { modelOverrides: { '': { contextWindow: 7 } } } }, { config: { modelOverrides: { a: { id: 'b' } } } }, { config: { modelOverrides: { a: { contextWindow: 0 } } } },
  { config: { modelOverrides: { a: { imagePixelBudget: 'low', name: 'A' } } } }, { config: {}, env: { DEEPSEEK_BASE_URL: 'https://gateway.example/anthropic' } },
  { config: { modelsMaxAgeMs: 1.5 } },
]
const accountResults = accountConfigs.map(({ config, env: e }) => ({ config, env: e ?? {}, result: attempt(() => plain(account.resolveAccountOptions(config as never, e === undefined ? undefined : env(e)))) }))

// ---------------------------------------------------------------- model info
const infoCases = [
  { config: {}, model: 'deepseek-flash' }, { config: {}, model: 'deepseek-v4-pro' }, { config: {}, model: 'unknown' },
  { config: { thinking: 'disabled' }, model: 'deepseek-flash' }, { config: { reasoningEffort: 'low', maxTokens: 99, defaultContextWindow: 77 }, model: 'x' },
  { config: { models: [{ id: 'm', maxTokens: 5, contextWindow: 9, toolUpdate: 'in-history' }] }, model: 'm' },
]
const info = infoCases.map(({ config, model }) => ({ config, model, result: plain(modelInfo(resolveAdapterOptions(config as never), 'p', model)), listed: plain(resolveAdapterOptions(config as never).models.map((m: any) => catalogModelInfo('p', m))) }))

// ---------------------------------------------------------------- retry policy key and delay (llm-retry index.ts, copied verbatim: not exported)
function localDelay(config: any, retry: number, random: number): number {
  const exponent = Math.min(retry - 1, 1024)
  const exponential = Math.min(config.initialDelayMs * 2 ** exponent, config.maxDelayMs)
  const jitter = 1 - config.jitterRatio + 2 * config.jitterRatio * random
  return Math.min(exponential * jitter, config.maxDelayMs)
}
function retryPolicyKey(policy: any): string {
  return policy.mode === 'always'
    ? JSON.stringify([policy.mode, policy.initialDelayMs, policy.maxDelayMs, policy.jitterRatio])
    : JSON.stringify([policy.mode, policy.maxRetries, [...policy.retryableCodes].sort(), policy.initialDelayMs, policy.maxDelayMs, policy.jitterRatio])
}
const policies = [
  undefined, { mode: 'normal', maxRetries: 2, backoff: { initialDelayMs: 500, maxDelayMs: 10_000, jitterRatio: 0.2 } },
  { mode: 'normal', retryableCodes: ['b', 'A', 'a', 'Z'], backoff: { initialDelayMs: 0.5, maxDelayMs: 7.25, jitterRatio: 1 } },
  { mode: 'always', backoff: { initialDelayMs: 100, maxDelayMs: 1000, jitterRatio: 0.5 } },
]
const retry = policies.map((config) => {
  const policy = resolveRetryPolicy(config as never, 'retry')
  return { config: config ?? null, policy, policyKey: retryPolicyKey(policy), delays: [1, 2, 3, 6, 30, 2000].flatMap(r => [0, 0.25, 0.999].map(x => [r, x, localDelay(policy, r, x)])) }
})

writeFileSync(`${out}/listing.json`, JSON.stringify(listing, null, 1))
writeFileSync(`${out}/catalog.json`, JSON.stringify({ catalog, refusals }, null, 1))
writeFileSync(`${out}/config.json`, JSON.stringify({ protocol: config, apiKey: apiKeyResults, account: accountResults, info }, null, 1))
writeFileSync(`${out}/retry.json`, JSON.stringify(retry, null, 1))
console.log('recorded', listing.length, catalog.length, config.length, apiKeyResults.length, accountResults.length, info.length, retry.length)
