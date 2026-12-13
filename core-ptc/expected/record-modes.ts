// Records the original's execution modes (format, retention, guidance) per config.
import { createExecution } from '../../original-841f76d/packages/ptc-runtime/ptc-runtime-node/src/execution.ts'
import { resolveReplScoped } from '../../original-841f76d/packages/ptc-runtime/ptc-runtime-node/src/config.ts'
const configs = [
  { executionMode: 'per-call' },
  { executionMode: 'persistent-in-memory' },
  { executionMode: 'persistent-in-memory', replScoped: false },
  { executionMode: 'vm-script', scriptPersistence: false },
  { executionMode: 'vm-script', scriptPersistence: true },
]
const out = configs.map((config) => {
  const resolved = { ...config, scriptPersistence: config.scriptPersistence ?? false, replScoped: resolveReplScoped(config as never) }
  const mode = createExecution({} as never, resolved as never, {} as never).mode
  return { config, format: mode.format, retainsState: mode.retainsState, executionInstructions: mode.executionInstructions }
})
process.stdout.write(JSON.stringify(out, null, 1))
