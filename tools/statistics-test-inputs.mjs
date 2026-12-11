// For the existing upstream suite resolver in tools/ui-test/vitest.config.mjs.
// Each test body and expected value is the original blob.
const src = 'packages/experimental/client-ui-stats/';
const client = 'app/src/client-modules/'+src+'src/client/';
const brand = {'@deepseek-ai/dsh-brand':'app/src/connection/brand.js'};
export const statisticsTestImports = new Map([
  [src+'tests/stats-fold.client.spec.ts', {
    ...brand, '@deepseek-ai/dsh-session/types':'app/src/client-modules/packages/core/session/src/types.js',
    '../src/client/stats-fold.ts':'app/src/statistics/stats-fold.js',
    '../src/client/stats-format.ts':'app/src/ported/'+src+'src/client/stats-format.ts',
    '../src/client/stats-usage.ts':client+'stats-usage.js',
  }],
  [src+'tests/stats-metrics.client.spec.ts', {
    ...brand, '../src/client/stats-aggregate.ts':'app/src/statistics/stats-aggregate.js',
    '../src/client/stats-fold.ts':'app/src/statistics/stats-fold.js',
  }],
  [src+'tests/stats-totals.client.spec.ts', {'../src/client/stats-totals.ts':client+'stats-totals.js'}],
]);
