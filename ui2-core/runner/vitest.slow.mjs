// The slot runner with a 10 s expect.poll timeout: separates a slow shared disk (first module transforms) from a
// real hang in tests that poll for rendered history.
import slot from './vitest.slot.mjs';
export default {...slot, test:{...slot.test, expect:{...slot.test?.expect, poll:{timeout:10000}}}};
